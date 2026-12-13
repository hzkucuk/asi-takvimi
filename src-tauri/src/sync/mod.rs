//! Aile eşitlemesi (sunucusuz): her yerel yazma `ops` tablosuna alan düzeyinde işlem (op) olarak
//! yazılır; işlemler şifreli `.asitakvimi` dosyasıyla elden taşınır ve alan başına
//! "son yazan kazanır" (HLC + cihaz kimliği) kuralıyla birleştirilir. Birleştirme, op GEÇMİŞİNİN
//! bir fonksiyonudur (teslim sırası/tekrarı sonucu değiştirmez) => yakınsama.
//!
//! * `mod.rs`  : durum, HLC, op kaydı (store.rs yazma noktalarının kancaları), aile, dosya biçimi.
//! * `apply.rs`: gelen dosyayı doğrular ve satırları yerel veritabanında günceller.
//! * `qr.rs`   : davet bağlantısı için küçük QR üreticisi.

pub mod apply;
pub mod qr;

use crate::error::{AppError, AppResult};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::{engine::general_purpose::STANDARD, Engine};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Tablo sırası: ebeveynler önce (dosya içinde ve uygulamada).
pub const TABLES: [&str; 6] = ["contacts", "children", "doses", "growth", "reactions", "photos"];
pub const MAX_OPS: usize = 50_000;
/// Fotoğraflı tek dosya sınırı; aşılırsa birden çok dosyaya bölünür.
pub const MAX_FILE_BYTES: usize = 50 * 1024 * 1024;
const PART_TARGET_BYTES: usize = 30 * 1024 * 1024;
/// Gelen eşitleme kopyası (≤ 1200 px JPEG) için üst sınır (ana kopya sınırından biraz geniş).
pub const MAX_BLOB_BYTES: usize = 700 * 1024;

pub fn tbl_rank(t: &str) -> usize {
    TABLES.iter().position(|x| *x == t).unwrap_or(TABLES.len())
}

// ---------- Test için saat kayması ----------

thread_local! {
    static SUPPRESS: Cell<u32> = const { Cell::new(0) };
    #[cfg(test)]
    static CLOCK_OFFSET_MS: Cell<i64> = const { Cell::new(0) };
}

#[cfg(test)]
pub fn set_clock_offset_ms(ms: i64) {
    CLOCK_OFFSET_MS.with(|c| c.set(ms));
}

fn now_ms() -> i64 {
    let base = Utc::now().timestamp_millis();
    #[cfg(test)]
    {
        base + CLOCK_OFFSET_MS.with(|c| c.get())
    }
    #[cfg(not(test))]
    {
        base
    }
}

/// Bu kapsamda yapılan yazmalar op üretmez (gelen dosyanın uygulanması, yedek geri yükleme).
pub fn suppressed<T>(f: impl FnOnce() -> T) -> T {
    /// Panik ya da erken dönüşte bile bastırmayı geri alır.
    struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            SUPPRESS.with(|s| s.set(s.get().saturating_sub(1)));
        }
    }
    SUPPRESS.with(|s| s.set(s.get() + 1));
    let _g = Guard;
    f()
}

// ---------- Yerel durum (eşitlenmez) ----------

pub fn get_state(conn: &Connection, key: &str) -> AppResult<Option<String>> {
    Ok(conn.query_row("SELECT value FROM sync_state WHERE key=?1", [key], |r| r.get(0)).optional()?)
}

pub fn set_state(conn: &Connection, key: &str, value: &str) -> AppResult<()> {
    conn.execute(
        "INSERT INTO sync_state(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
        params![key, value],
    )?;
    Ok(())
}

fn del_state(conn: &Connection, key: &str) -> AppResult<()> {
    conn.execute("DELETE FROM sync_state WHERE key=?1", [key])?;
    Ok(())
}

fn state_i64(conn: &Connection, key: &str) -> AppResult<i64> {
    Ok(get_state(conn, key)?.and_then(|s| s.parse().ok()).unwrap_or(0))
}

/// Cihaz bir aileye bağlı mı (kancalardan bağımsız).
pub fn in_family(conn: &Connection) -> bool {
    matches!(get_state(conn, "family_id"), Ok(Some(_)))
}

/// Yazma kancaları yalnızca aileye bağlıyken ve bastırılmamışken op üretir.
pub fn active(conn: &Connection) -> bool {
    SUPPRESS.with(|s| s.get()) == 0 && in_family(conn)
}

pub fn device_id(conn: &Connection) -> AppResult<String> {
    get_state(conn, "device_id")?.ok_or_else(|| AppError::internal("cihaz kimliği yok"))
}

/// Hibrit mantıksal saat: `ms * 65536 + sayaç`; yerelde hep artar.
fn next_hlc(conn: &Connection) -> AppResult<i64> {
    let last = state_i64(conn, "hlc")?;
    let cand = now_ms().saturating_mul(65536);
    let h = if cand > last { cand } else { last.saturating_add(1) };
    set_state(conn, "hlc", &h.to_string())?;
    Ok(h)
}

/// Gelen hlc ile yerel saati ilerletir (saati geri kalmış telefon sıralamayı bozmasın).
fn observe_hlc(conn: &Connection, h: i64) -> AppResult<()> {
    if h > state_i64(conn, "hlc")? {
        set_state(conn, "hlc", &h.to_string())?;
    }
    Ok(())
}

// ---------- Op'lar ----------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Op {
    /// device_id (32 onaltılık)
    pub d: String,
    pub s: i64,
    pub h: i64,
    pub t: String,
    pub r: String,
    pub f: String,
    pub v: Value,
}

/// Op'u yerel op günlüğüne ekler; yeni mi (true) yoksa zaten görülmüş mü (false).
pub(crate) fn insert_op(conn: &Connection, o: &Op) -> AppResult<bool> {
    let n = conn.execute(
        "INSERT OR IGNORE INTO ops(device_id,seq,hlc,tbl,row_uid,field,value) VALUES(?1,?2,?3,?4,?5,?6,?7)",
        params![o.d, o.s, o.h, o.t, o.r, o.f, o.v.to_string()],
    )?;
    Ok(n > 0)
}

pub(crate) fn bump_clock(conn: &Connection, tbl: &str, row: &str, field: &str, hlc: i64, dev: &str) -> AppResult<()> {
    conn.execute(
        "INSERT INTO field_clock(tbl,row_uid,field,hlc,device_id) VALUES(?1,?2,?3,?4,?5)
         ON CONFLICT(tbl,row_uid,field) DO UPDATE SET hlc=excluded.hlc, device_id=excluded.device_id
         WHERE excluded.hlc > field_clock.hlc OR (excluded.hlc = field_clock.hlc AND excluded.device_id > field_clock.device_id)",
        params![tbl, row, field, hlc, dev],
    )?;
    Ok(())
}

fn push_local(conn: &Connection, tbl: &str, row: &str, field: &str, value: Value, hlc: i64) -> AppResult<()> {
    let dev = device_id(conn)?;
    let seq = state_i64(conn, "seq")? + 1;
    set_state(conn, "seq", &seq.to_string())?;
    insert_op(conn, &Op { d: dev.clone(), s: seq, h: hlc, t: tbl.into(), r: row.into(), f: field.into(), v: value })?;
    if !field.starts_with('_') {
        bump_clock(conn, tbl, row, field, hlc, &dev)?;
    }
    Ok(())
}

// ---------- Satır alanları (eşitlenen sütunlar; yabancı anahtarlar uid ile) ----------

pub type Fields = BTreeMap<String, Value>;

fn opt<T: Into<Value>>(v: Option<T>) -> Value {
    v.map(Into::into).unwrap_or(Value::Null)
}

/// Satırın uid'si ve eşitlenen alanları; satır yoksa `None`.
/// `doses.due_date` türetilmiş değerdir; yalnızca özel dozlar ve ertelenen dozlar için taşınır.
pub fn row_fields(conn: &Connection, tbl: &str, id: i64) -> AppResult<Option<(String, Fields)>> {
    let mut f = Fields::new();
    let uid: Option<String> = match tbl {
        "children" => conn
            .query_row(
                "SELECT c.uid,c.name,c.birth_date,c.gender,c.color,(SELECT uid FROM contacts WHERE id=c.doctor_id),c.country
                 FROM children c WHERE c.id=?1",
                [id],
                |r| {
                    f.insert("name".into(), json!(r.get::<_, String>(1)?));
                    f.insert("birth_date".into(), json!(r.get::<_, String>(2)?));
                    f.insert("gender".into(), opt(r.get::<_, Option<String>>(3)?));
                    f.insert("color".into(), json!(r.get::<_, i64>(4)?));
                    f.insert("doctor_uid".into(), opt(r.get::<_, Option<String>>(5)?));
                    // Türkiye yazılmaz: eski sürümdeki eş bilinmeyen alanı reddederdi; alan yok = Türkiye.
                    let country: String = r.get(6)?;
                    if country != crate::calendar::DEFAULT_COUNTRY {
                        f.insert("country".into(), json!(country));
                    }
                    r.get(0)
                },
            )
            .optional()?,
        "contacts" => conn
            .query_row("SELECT uid,name,role,phone,email,note FROM contacts WHERE id=?1", [id], |r| {
                f.insert("name".into(), json!(r.get::<_, String>(1)?));
                f.insert("role".into(), json!(r.get::<_, String>(2)?));
                for (i, k) in [(3, "phone"), (4, "email"), (5, "note")] {
                    f.insert(k.into(), opt(r.get::<_, Option<String>>(i)?));
                }
                r.get(0)
            })
            .optional()?,
        "doses" => conn
            .query_row(
                "SELECT d.uid,(SELECT uid FROM children WHERE id=d.child_id),d.vaccine_code,d.custom_name,d.dose_label,
                        d.due_date,d.status,d.done_date,d.place,d.lot_no,d.note,d.is_custom FROM doses d WHERE d.id=?1",
                [id],
                |r| {
                    f.insert("child_uid".into(), opt(r.get::<_, Option<String>>(1)?));
                    f.insert("vaccine_code".into(), json!(r.get::<_, String>(2)?));
                    f.insert("custom_name".into(), opt(r.get::<_, Option<String>>(3)?));
                    f.insert("dose_label".into(), json!(r.get::<_, String>(4)?));
                    let status: String = r.get(6)?;
                    let custom = r.get::<_, i64>(11)? != 0;
                    if custom || status == "postponed" {
                        f.insert("due_date".into(), json!(r.get::<_, String>(5)?));
                    }
                    f.insert("status".into(), json!(status));
                    f.insert("done_date".into(), opt(r.get::<_, Option<String>>(7)?));
                    f.insert("place".into(), opt(r.get::<_, Option<String>>(8)?));
                    f.insert("lot_no".into(), opt(r.get::<_, Option<String>>(9)?));
                    f.insert("note".into(), opt(r.get::<_, Option<String>>(10)?));
                    f.insert("is_custom".into(), json!(custom as i64));
                    r.get(0)
                },
            )
            .optional()?,
        "growth" => conn
            .query_row(
                "SELECT g.uid,(SELECT uid FROM children WHERE id=g.child_id),g.measured_on,g.weight_g,g.length_mm,g.head_mm,g.note
                 FROM growth g WHERE g.id=?1",
                [id],
                |r| {
                    f.insert("child_uid".into(), opt(r.get::<_, Option<String>>(1)?));
                    f.insert("measured_on".into(), json!(r.get::<_, String>(2)?));
                    for (i, k) in [(3, "weight_g"), (4, "length_mm"), (5, "head_mm")] {
                        f.insert(k.into(), opt(r.get::<_, Option<i64>>(i)?));
                    }
                    f.insert("note".into(), opt(r.get::<_, Option<String>>(6)?));
                    r.get(0)
                },
            )
            .optional()?,
        "reactions" => conn
            .query_row(
                "SELECT x.uid,(SELECT uid FROM children WHERE id=x.child_id),(SELECT uid FROM doses WHERE id=x.dose_id),
                        x.observed_on,x.fever_c10,x.symptoms,x.note FROM reactions x WHERE x.id=?1",
                [id],
                |r| {
                    f.insert("child_uid".into(), opt(r.get::<_, Option<String>>(1)?));
                    f.insert("dose_uid".into(), opt(r.get::<_, Option<String>>(2)?));
                    f.insert("observed_on".into(), json!(r.get::<_, String>(3)?));
                    f.insert("fever_c10".into(), opt(r.get::<_, Option<i64>>(4)?));
                    f.insert("symptoms".into(), json!(crate::validate::split_symptoms(&r.get::<_, String>(5)?)));
                    f.insert("note".into(), opt(r.get::<_, Option<String>>(6)?));
                    r.get(0)
                },
            )
            .optional()?,
        "photos" => conn
            .query_row(
                "SELECT p.uid,(SELECT uid FROM children WHERE id=p.child_id),(SELECT uid FROM doses WHERE id=p.dose_id),
                        p.kind,p.taken_on,p.sort_order,p.note,p.sha256 FROM photos p WHERE p.id=?1",
                [id],
                |r| {
                    f.insert("child_uid".into(), opt(r.get::<_, Option<String>>(1)?));
                    f.insert("dose_uid".into(), opt(r.get::<_, Option<String>>(2)?));
                    f.insert("kind".into(), json!(r.get::<_, String>(3)?));
                    f.insert("taken_on".into(), json!(r.get::<_, String>(4)?));
                    f.insert("sort_order".into(), json!(r.get::<_, i64>(5)?));
                    f.insert("note".into(), opt(r.get::<_, Option<String>>(6)?));
                    f.insert("sha256".into(), json!(r.get::<_, String>(7)?));
                    r.get(0)
                },
            )
            .optional()?,
        _ => return Err(AppError::internal("bilinmeyen tablo")),
    };
    Ok(uid.map(|u| (u, f)))
}

/// Yazmadan önceki görünüm (kanca için).
pub struct Snap {
    pub fields: Fields,
}

/// KANCA (yazmadan önce): aileye bağlı değilse `None`.
pub fn snap(conn: &Connection, tbl: &str, id: i64) -> AppResult<Option<Snap>> {
    if !active(conn) {
        return Ok(None);
    }
    Ok(row_fields(conn, tbl, id)?.map(|(_, fields)| Snap { fields }))
}

/// KANCA (yazmadan sonra): `before=None` oluşturma sayılır (`_created` + tüm alanlar);
/// aksi halde yalnızca değişen alanlar için op yazar. Aynı transaction içinde çalışır.
pub fn after_write(conn: &Connection, tbl: &str, id: i64, before: Option<Snap>) -> AppResult<()> {
    if !active(conn) {
        return Ok(());
    }
    let Some((uid, after)) = row_fields(conn, tbl, id)? else { return Ok(()) };
    match before {
        None => {
            push_local(conn, tbl, &uid, "_created", Value::Bool(true), next_hlc(conn)?)?;
            for (k, v) in after {
                // Varsayılan/boş değerler HLC 0 alır: eşin aynı kayda girdiği gerçek değeri ezmez.
                let h = if is_default_value(tbl, &k, &v) { 0 } else { next_hlc(conn)? };
                push_local(conn, tbl, &uid, &k, v, h)?;
            }
        }
        Some(b) => {
            for (k, v) in after {
                if b.fields.get(&k) != Some(&v) {
                    push_local(conn, tbl, &uid, &k, v, next_hlc(conn)?)?;
                }
            }
        }
    }
    Ok(())
}

/// KANCA (silmeden önce): silinecek satırın ve (çocuk için) tüm alt satırların `(tbl, uid)` listesi.
pub fn tree_uids(conn: &Connection, tbl: &str, id: i64) -> AppResult<Vec<(String, String)>> {
    if !active(conn) {
        return Ok(vec![]);
    }
    let mut out = vec![];
    let uid_of = |t: &str, id: i64| -> AppResult<Option<String>> {
        Ok(conn.query_row(&format!("SELECT uid FROM {t} WHERE id=?1"), [id], |r| r.get::<_, Option<String>>(0)).optional()?.flatten())
    };
    if let Some(u) = uid_of(tbl, id)? {
        out.push((tbl.to_string(), u));
    }
    if tbl == "children" {
        for t in ["doses", "growth", "reactions", "photos"] {
            let mut st = conn.prepare(&format!("SELECT uid FROM {t} WHERE child_id=?1"))?;
            let rows = st.query_map([id], |r| r.get::<_, Option<String>>(0))?.collect::<Result<Vec<_>, _>>()?;
            out.extend(rows.into_iter().flatten().map(|u| (t.to_string(), u)));
        }
    }
    Ok(out)
}

/// KANCA (sildikten sonra): mezar taşı + `_deleted` op'u.
pub fn emit_deleted(conn: &Connection, list: &[(String, String)]) -> AppResult<()> {
    if !active(conn) {
        return Ok(());
    }
    for (t, u) in list {
        let h = next_hlc(conn)?;
        conn.execute("INSERT OR REPLACE INTO tombstones(tbl,row_uid,hlc) VALUES(?1,?2,?3)", params![t, u, h])?;
        push_local(conn, t, u, "_deleted", Value::Bool(true), h)?;
    }
    Ok(())
}

/// Kullanıcının girmediği varsayılan/boş değer mi: boş (null/[]) alanlar ve "planlı" durum.
/// Bu değerler HLC 0 ile yazılır; eşin gerçek bir değeri her zaman kazanır.
/// Kullanıcı sonradan bilinçli olarak geri alırsa (done -> planned) bu yerel bir op'tur ve güncel HLC alır.
fn is_default_value(tbl: &str, field: &str, v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Array(a) => a.is_empty(),
        Value::String(s) => tbl == "doses" && field == "status" && s == "planned",
        _ => false,
    }
}

fn iso_to_ms(s: &str) -> Option<i64> {
    DateTime::parse_from_rfc3339(s).ok().map(|d| d.timestamp_millis())
}

/// Var olan tüm satırlar için op üretir (aileye ilk katılırken, yedek geri yüklemesi, cihaz kimliği
/// değişimi). Gerçek değerlerin zaman damgası satırın `updated_at` değeridir (geriye dönük);
/// varsayılan/boş değerler HLC 0 alır: dokunulmamış varsayılanlar eşin gerçek kaydını ezmesin.
pub fn snapshot_local(conn: &Connection) -> AppResult<()> {
    for tbl in TABLES {
        let rows: Vec<(i64, Option<String>)> = {
            let mut st = conn.prepare(&format!("SELECT id,updated_at FROM {tbl} ORDER BY id"))?;
            let r = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<Vec<_>, _>>()?;
            r
        };
        for (id, upd) in rows {
            let Some((uid, fields)) = row_fields(conn, tbl, id)? else { continue };
            // Zaman damgası okunamazsa "çok eski" say: yeni veriyi ezmesin.
            let base = upd.as_deref().and_then(iso_to_ms).unwrap_or(0).max(0).saturating_mul(65536);
            let mut n = 0;
            push_local(conn, tbl, &uid, "_created", Value::Bool(true), base)?;
            for (k, v) in fields {
                n += 1;
                let h = if is_default_value(tbl, &k, &v) { 0 } else { base + n };
                push_local(conn, tbl, &uid, &k, v, h)?;
            }
        }
    }
    Ok(())
}

// ---------- Sürüm vektörü ----------

pub type Vv = BTreeMap<String, i64>;

/// Cihaz başına, 1'den kesintisiz görülen en yüksek seq.
pub fn vv(conn: &Connection) -> AppResult<Vv> {
    let mut out = Vv::new();
    let mut st = conn.prepare("SELECT device_id,seq FROM ops ORDER BY device_id,seq")?;
    let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
    let mut cur: Option<(String, i64, bool)> = None; // (cihaz, beklenen sıradaki, boşluk görüldü)
    for row in rows {
        let (d, s) = row?;
        match &mut cur {
            Some((cd, next, gap)) if *cd == d => {
                if !*gap && s == *next {
                    *next += 1;
                    out.insert(d, s);
                } else if s > *next {
                    *gap = true;
                }
            }
            _ => {
                if s == 1 {
                    out.insert(d.clone(), 1);
                    cur = Some((d, 2, false));
                } else {
                    cur = Some((d, 1, true));
                }
            }
        }
    }
    Ok(out)
}

/// `since` vektörüne göre karşı tarafın görmediği op'lar (tablo sırası, hlc).
pub fn ops_since(conn: &Connection, since: &Vv) -> AppResult<Vec<Op>> {
    let mut st = conn.prepare("SELECT device_id,seq,hlc,tbl,row_uid,field,value FROM ops")?;
    let rows = st.query_map([], |r| {
        Ok(Op {
            d: r.get(0)?,
            s: r.get(1)?,
            h: r.get(2)?,
            t: r.get(3)?,
            r: r.get(4)?,
            f: r.get(5)?,
            v: serde_json::from_str(&r.get::<_, String>(6)?).unwrap_or(Value::Null),
        })
    })?;
    let mut out = vec![];
    for o in rows {
        let o = o?;
        if o.s > since.get(&o.d).copied().unwrap_or(0) {
            out.push(o);
        }
    }
    out.sort_by(|a, b| (tbl_rank(&a.t), a.h, &a.d, a.s).cmp(&(tbl_rank(&b.t), b.h, &b.d, b.s)));
    Ok(out)
}

// ---------- Aile, kod, anahtar ----------

const B32: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// 15 bayt -> 24 karakter (Crockford base32).
fn secret_symbols(secret: &[u8; 15]) -> Vec<u8> {
    let mut out = Vec::with_capacity(24);
    let (mut acc, mut bits) = (0u32, 0u32);
    for b in secret {
        acc = (acc << 8) | *b as u32;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(((acc >> bits) & 31) as u8);
        }
    }
    out
}

/// Denetim harfi (Luhn mod 32): tek harf yanlış yazımını her zaman, yan yana iki harfin yer
/// değiştirmesini hemen her zaman yakalar.
fn check_symbol(vals: &[u8]) -> u8 {
    let (mut sum, mut factor) = (0u32, 2u32);
    for v in vals.iter().rev() {
        let add = factor * *v as u32;
        factor = if factor == 2 { 1 } else { 2 };
        sum += add / 32 + add % 32;
    }
    ((32 - sum % 32) % 32) as u8
}

/// Elle yazılacak kod: 24 karakter + 1 denetim harfi, 5'erli gruplar: `XXXXX-XXXXX-XXXXX-XXXXX-XXXXX`.
pub fn encode_code(secret: &[u8; 15]) -> String {
    let mut v = secret_symbols(secret);
    v.push(check_symbol(&v));
    let s: String = v.iter().map(|x| B32[*x as usize] as char).collect();
    s.as_bytes().chunks(5).map(|c| std::str::from_utf8(c).unwrap_or("")).collect::<Vec<_>>().join("-")
}

/// Davet bağlantısındaki (QR) kod: denetim harfi YOK. QR kendi hata düzeltmesini taşır ve eski
/// sürümler (yalnız 24 karakter okuyan) bağlantıyı açabilsin diye biçim değişmedi.
fn link_code(secret: &[u8; 15]) -> String {
    secret_symbols(secret).iter().map(|x| B32[*x as usize] as char).collect()
}

/// Kod ya da `asitakvimi://aile#KOD` bağlantısı -> 15 bayt. Büyük/küçük harf, tire, boşluk ve
/// O/I/L karışıklıkları hoşgörülür. 25 karakter: son harf denetim harfidir, tutmazsa yazım hatası.
/// 24 karakter: eski sürümlerin gösterdiği kod ve davet bağlantısı (denetimsiz) kabul edilir.
pub fn parse_code(input: &str) -> AppResult<[u8; 15]> {
    let bad = || AppError::validation("Aile kodu geçersiz. 25 karakterlik kodu ya da davet bağlantısını girin.");
    let t = input.trim();
    let t = match t.split_once('#') {
        Some((_, frag)) => frag,
        None => t,
    };
    let mut bits: Vec<u8> = vec![];
    for c in t.chars().filter(|c| !c.is_whitespace() && *c != '-') {
        let c = match c.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            x => x,
        };
        let v = B32.iter().position(|b| *b as char == c).ok_or_else(bad)? as u8;
        bits.push(v);
    }
    match bits.len() {
        24 => {}
        25 => {
            let c = bits.pop().unwrap_or(0);
            if check_symbol(&bits) != c {
                return Err(AppError::validation("Aile kodunda yazım hatası var. Harfleri eşinizin ekranıyla karşılaştırıp yeniden yazın."));
            }
        }
        _ => return Err(bad()),
    }
    let mut out = [0u8; 15];
    let (mut acc, mut nb, mut i) = (0u32, 0u32, 0usize);
    for v in bits {
        acc = (acc << 5) | v as u32;
        nb += 5;
        if nb >= 8 {
            nb -= 8;
            out[i] = ((acc >> nb) & 0xFF) as u8;
            i += 1;
        }
    }
    Ok(out)
}

/// Davet sırrından (120 bit) aile kimliği (16) + anahtar (32) türetir (Argon2id).
pub fn derive_family(secret: &[u8; 15]) -> AppResult<([u8; 16], [u8; 32])> {
    let params = Params::new(4 * 1024, 2, 1, Some(48)).map_err(AppError::internal)?;
    let mut out = [0u8; 48];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(secret, b"asitakvimi-aile-v1", &mut out)
        .map_err(AppError::internal)?;
    let (mut id, mut key) = ([0u8; 16], [0u8; 32]);
    id.copy_from_slice(&out[..16]);
    key.copy_from_slice(&out[16..]);
    Ok((id, key))
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 || !s.is_ascii() {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

fn family_keys(conn: &Connection) -> AppResult<([u8; 16], [u8; 32])> {
    let bad = || AppError::validation("Önce bir aile kurun ya da bir aileye katılın.");
    let id = get_state(conn, "family_id")?.and_then(|s| unhex(&s)).ok_or_else(bad)?;
    let key = get_state(conn, "family_key")?.and_then(|s| unhex(&s)).ok_or_else(bad)?;
    Ok((id.try_into().map_err(|_| bad())?, key.try_into().map_err(|_| bad())?))
}

fn check_device_name(name: &str) -> AppResult<String> {
    crate::validate::required_text(name, "Telefon adı", 40)
}

fn enter_family(conn: &Connection, secret: &[u8; 15], device_name: &str) -> AppResult<()> {
    if in_family(conn) {
        return Err(AppError::validation("Bu telefon zaten bir aileye bağlı. Önce aileden ayrılın."));
    }
    let name = check_device_name(device_name)?;
    let (id, key) = derive_family(secret)?;
    // Yeni aile = yeni cihaz kimliği: (device_id, seq) çiftleri hiç yeniden kullanılmaz.
    let mut dev = [0u8; 16];
    getrandom::fill(&mut dev).map_err(AppError::internal)?;
    set_state(conn, "device_id", &hex(&dev))?;
    set_state(conn, "seq", "0")?;
    set_state(conn, "device_name", &name)?;
    set_state(conn, "family_id", &hex(&id))?;
    set_state(conn, "family_key", &hex(&key))?;
    set_state(conn, "family_secret", &hex(secret))?;
    clear_sync_tables(conn)?;
    snapshot_local(conn)
}

fn clear_sync_tables(conn: &Connection) -> AppResult<()> {
    for t in ["ops", "field_clock", "tombstones", "peer_vv", "peer_blobs", "uid_alias", "pending_ops"] {
        conn.execute(&format!("DELETE FROM {t}"), [])?;
    }
    conn.execute("DELETE FROM sync_state WHERE key LIKE 'match:%'", [])?;
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
pub struct FamilyInvite {
    pub code: String,
    pub deep_link_url: String,
    /// QR kodu (SVG yol verisi + modül sayısı); üretilemezse `None`.
    pub qr: Option<qr::QrCode>,
}

fn invite_from_secret(secret: &[u8; 15]) -> FamilyInvite {
    let code = encode_code(secret);
    let url = format!("asitakvimi://aile#{}", link_code(secret));
    let qr = qr::encode(&url).ok();
    FamilyInvite { code, deep_link_url: url, qr }
}

/// Yeni aile kurar (bu telefon ilk üye). Mevcut veri op'lara dökülür.
pub fn family_create(conn: &mut Connection, device_name: &str) -> AppResult<FamilyInvite> {
    let mut secret = [0u8; 15];
    getrandom::fill(&mut secret).map_err(AppError::internal)?;
    let tx = conn.transaction()?;
    enter_family(&tx, &secret, device_name)?;
    tx.commit()?;
    Ok(invite_from_secret(&secret))
}

pub fn family_invite(conn: &Connection) -> AppResult<FamilyInvite> {
    family_keys(conn)?;
    let s = get_state(conn, "family_secret")?.and_then(|s| unhex(&s)).ok_or_else(|| AppError::validation("Davet kodu yok."))?;
    let secret: [u8; 15] = s.try_into().map_err(|_| AppError::validation("Davet kodu bozuk."))?;
    Ok(invite_from_secret(&secret))
}

#[derive(Debug, Clone, Serialize)]
pub struct JoinPreview {
    /// Ekranda "bu aile mi?" doğrulaması için kısa parmak izi (aile kimliğinin ilk 8 karakteri).
    pub fingerprint: String,
    pub already_in_family: bool,
    pub same_family: bool,
}

pub fn family_join_preview(conn: &Connection, code_or_url: &str) -> AppResult<JoinPreview> {
    let secret = parse_code(code_or_url)?;
    let (id, _) = derive_family(&secret)?;
    let mine = get_state(conn, "family_id")?;
    Ok(JoinPreview {
        fingerprint: hex(&id)[..8].to_uppercase(),
        already_in_family: mine.is_some(),
        same_family: mine.as_deref() == Some(hex(&id).as_str()),
    })
}

pub fn family_join(conn: &mut Connection, code_or_url: &str, device_name: &str) -> AppResult<()> {
    let secret = parse_code(code_or_url)?;
    let tx = conn.transaction()?;
    enter_family(&tx, &secret, device_name)?;
    tx.commit()?;
    Ok(())
}

/// Aileden ayrılır: anahtar ve eşitleme günlüğü silinir, veri kalır.
pub fn family_leave(conn: &mut Connection) -> AppResult<()> {
    let tx = conn.transaction()?;
    clear_sync_tables(&tx)?;
    for k in ["family_id", "family_key", "family_secret", "device_id", "device_name", "seq"] {
        del_state(&tx, k)?;
    }
    tx.commit()?;
    Ok(())
}

pub fn remove_peer(conn: &Connection, device_id: &str) -> AppResult<()> {
    conn.execute("DELETE FROM peer_vv WHERE device_id=?1", [device_id])?;
    conn.execute("DELETE FROM peer_blobs WHERE device_id=?1", [device_id])?;
    Ok(())
}

/// Yedek geri yüklemesinden sonra: veri değişti, eşitleme günlüğünü sıfırdan kur.
pub fn after_restore(conn: &Connection) -> AppResult<()> {
    if !in_family(conn) {
        return Ok(());
    }
    clear_sync_tables(conn)?;
    set_state(conn, "seq", "0")?;
    // eski cihaz kimliğiyle seq yeniden başlayamaz: yeni kimlik
    let mut dev = [0u8; 16];
    getrandom::fill(&mut dev).map_err(AppError::internal)?;
    set_state(conn, "device_id", &hex(&dev))?;
    snapshot_local(conn)
}

#[derive(Debug, Clone, Serialize)]
pub struct PeerInfo {
    pub device_id: String,
    pub name: String,
    pub last_sync: Option<String>,
    /// Bu eşin henüz görmediği değişiklik (op) sayısı.
    pub pending_ops: usize,
    /// Aynı sayı, kayıt bazında (ekranda gösterilen).
    pub pending_changes: usize,
}

/// Op'ların dokunduğu farklı kayıt sayısı. Ekranlar "değişiklik" olarak bunu gösterir; op (alan) sayısı
/// kullanıcıya anlamsız ve sayılar birbirini tutmuyordu (bkz. FamilyStatus::pending_changes).
pub fn distinct_rows<'a>(ops: impl IntoIterator<Item = &'a Op>) -> usize {
    ops.into_iter().map(|o| (o.t.as_str(), o.r.as_str())).collect::<BTreeSet<_>>().len()
}

#[derive(Debug, Clone, Serialize)]
pub struct FamilyStatus {
    pub in_family: bool,
    pub device_name: Option<String>,
    pub device_id: Option<String>,
    pub fingerprint: Option<String>,
    pub peers: Vec<PeerInfo>,
    /// Eşlerden herhangi birinin görmediği op sayısı (eş yoksa tüm op'lar).
    pub pending_ops: usize,
    /// Aynı sayı, satır (kayıt) bazında: "Eşinizin görmediği N değişiklik".
    pub pending_changes: usize,
    pub pending_matches: Vec<apply::ChildProposal>,
}

pub fn family_status(conn: &Connection) -> AppResult<FamilyStatus> {
    if !in_family(conn) {
        return Ok(FamilyStatus {
            in_family: false, device_name: None, device_id: None, fingerprint: None,
            peers: vec![], pending_ops: 0, pending_changes: 0, pending_matches: vec![],
        });
    }
    let mut peers = vec![];
    let mut union: BTreeSet<(String, i64)> = BTreeSet::new();
    let mut rows_union: BTreeSet<(String, String)> = BTreeSet::new();
    {
        let mut st = conn.prepare("SELECT device_id,name,vv,last_sync FROM peer_vv ORDER BY name")?;
        let list = st
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, Option<String>>(3)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        for (device_id, name, vvj, last_sync) in list {
            let since: Vv = serde_json::from_str(&vvj).unwrap_or_default();
            let pend = ops_since(conn, &since)?;
            for o in &pend {
                union.insert((o.d.clone(), o.s));
                rows_union.insert((o.t.clone(), o.r.clone()));
            }
            peers.push(PeerInfo { device_id, name, last_sync, pending_ops: pend.len(), pending_changes: distinct_rows(&pend) });
        }
    }
    if peers.is_empty() {
        for o in ops_since(conn, &Vv::new())? {
            union.insert((o.d.clone(), o.s));
            rows_union.insert((o.t, o.r));
        }
    }
    let fp = get_state(conn, "family_id")?.map(|s| s[..8.min(s.len())].to_uppercase());
    Ok(FamilyStatus {
        in_family: true,
        device_name: get_state(conn, "device_name")?,
        device_id: get_state(conn, "device_id")?,
        fingerprint: fp,
        peers,
        pending_ops: union.len(),
        pending_changes: rows_union.len(),
        pending_matches: apply::pending_matches(conn)?,
    })
}

// ---------- Dosya biçimi ----------

const MAGIC: &[u8; 8] = b"ASISYNC1";
const FILE_VER: u8 = 1;
const HEADER_LEN: usize = 8 + 1 + 16 + 24;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SyncFile {
    pub from: String,
    pub from_name: String,
    pub created: String,
    pub vv_sender: Vv,
    pub ops: Vec<Op>,
    /// sha256 (asıl fotoğrafın kimliği) -> base64(eşitleme kopyası JPEG)
    #[serde(default)]
    pub blobs: BTreeMap<String, String>,
    /// Birleştirilmiş kayıtlar (eski uid, kazanan uid): eşin yaptığı onaylı eşleştirme karşıya da yayılır.
    #[serde(default)]
    pub aliases: Vec<(String, String)>,
    pub app: String,
    pub schema: i64,
    /// Gönderenin elinde görüntüsü bulunan fotoğraflar (sha256): alıcı bunları "teslim edildi" sayar.
    /// Görüntüler yalnızca eş bunu bildirince bir daha gönderilmez.
    #[serde(default)]
    pub have_blobs: Vec<String>,
    /// Gönderenin ELİNDEKİ her cihaz günlüğü için (kesintisiz son seq, son op'ların özeti). Alıcı kendi
    /// günlüğüyle karşılaştırır: uyuşmazlık = veritabanı geri alınmış (seq yeniden kullanılmış) demektir.
    #[serde(default)]
    pub echo: BTreeMap<String, (i64, String)>,
    /// Bu telefonun bıraktığı eski cihaz kimlikleri: eşler bu kimlikler için bildirdiğim sürümü yeniden kurar.
    #[serde(default)]
    pub rotated: Vec<String>,
}

const ECHO_WINDOW: i64 = 16;

/// `dev` günlüğünün `n`'e kadarki son `ECHO_WINDOW` op'unun özeti.
fn ops_window_digest(conn: &Connection, dev: &str, n: i64) -> AppResult<String> {
    let mut st = conn.prepare("SELECT seq,hlc,tbl,row_uid,field,value FROM ops WHERE device_id=?1 AND seq>?2 AND seq<=?3 ORDER BY seq")?;
    let rows = st.query_map(params![dev, n - ECHO_WINDOW, n], |r| {
        let v: Value = serde_json::from_str(&r.get::<_, String>(5)?).unwrap_or(Value::Null);
        Ok(format!("{}|{}|{}|{}|{}|{}\n", r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, String>(4)?, v))
    })?;
    let mut buf = String::new();
    for r in rows {
        buf.push_str(&r?);
    }
    Ok(crate::photos::sha256_hex(buf.as_bytes()))
}

/// Veritabanı geri alınmış (aynı (cihaz, seq) çiftleri farklı içerikle yeniden kullanılmış): yeni cihaz
/// kimliği, seq 0, eski kimlikle yazılmış op'lar atılır ve mevcut veri yeniden op'lara dökülür
/// (varsayılanlar HLC 0). Eşler eski kimliğin op'larını bize yeniden gönderir.
pub(crate) fn rotate_device(conn: &Connection) -> AppResult<()> {
    let old = device_id(conn)?;
    let mut dev = [0u8; 16];
    getrandom::fill(&mut dev).map_err(AppError::internal)?;
    set_state(conn, "device_id", &hex(&dev))?;
    set_state(conn, "seq", "0")?;
    conn.execute("DELETE FROM ops WHERE device_id=?1", [&old])?;
    let mut rotated: Vec<String> = get_state(conn, "rotated")?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
    rotated.push(old);
    let skip = rotated.len().saturating_sub(8);
    let rotated: Vec<String> = rotated.into_iter().skip(skip).collect();
    set_state(conn, "rotated", &serde_json::to_string(&rotated).unwrap_or_default())?;
    snapshot_local(conn)
}

fn seal(id: &[u8; 16], key: &[u8; 32], plain: &[u8]) -> AppResult<Vec<u8>> {
    let mut nonce = [0u8; 24];
    getrandom::fill(&mut nonce).map_err(AppError::internal)?;
    let mut header = Vec::with_capacity(HEADER_LEN);
    header.extend_from_slice(MAGIC);
    header.push(FILE_VER);
    header.extend_from_slice(id);
    header.extend_from_slice(&nonce);
    let ct = XChaCha20Poly1305::new(Key::from_slice(key))
        .encrypt(XNonce::from_slice(&nonce), Payload { msg: plain, aad: &header[..9 + 16] })
        .map_err(|_| AppError::internal("şifreleme başarısız"))?;
    header.extend_from_slice(&ct);
    Ok(header)
}

/// Dosyayı açar ve doğrular. Hata mesajları kullanıcıya gösterilebilir; hiçbir şey yazılmaz.
pub fn open_file(conn: &Connection, bytes: &[u8]) -> AppResult<SyncFile> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(AppError::validation("Eşitleme dosyası çok büyük."));
    }
    if bytes.len() < HEADER_LEN + 16 || &bytes[..8] != MAGIC {
        return Err(AppError::validation("Bu, geçerli bir Aşı Takvimi eşitleme dosyası değil."));
    }
    if bytes[8] != FILE_VER {
        return Err(AppError::validation("Bu dosya daha yeni bir uygulama sürümüyle oluşturulmuş. Uygulamayı güncelleyin."));
    }
    let (id, key) = family_keys(conn)?;
    if bytes[9..25] != id {
        return Err(AppError::validation("Bu dosya başka bir aileye ait. Aynı aile kodunu kullandığınızdan emin olun."));
    }
    let nonce = &bytes[25..HEADER_LEN];
    let plain = XChaCha20Poly1305::new(Key::from_slice(&key))
        .decrypt(XNonce::from_slice(nonce), Payload { msg: &bytes[HEADER_LEN..], aad: &bytes[..25] })
        .map_err(|_| AppError::validation("Eşitleme dosyası bozuk ya da değiştirilmiş."))?;
    let file: SyncFile = serde_json::from_slice(&plain)
        .map_err(|_| AppError::validation("Eşitleme dosyasının içeriği okunamadı."))?;
    if file.schema > crate::db::LATEST_VERSION {
        return Err(AppError::validation("Bu dosya daha yeni bir uygulama sürümüyle oluşturulmuş. Uygulamayı güncelleyin."));
    }
    if file.ops.len() > MAX_OPS {
        return Err(AppError::validation("Eşitleme dosyasında çok fazla değişiklik var."));
    }
    if file.from == device_id(conn)? {
        return Err(AppError::validation("Bu dosya bu telefondan gönderilmiş."));
    }
    Ok(file)
}

pub struct ExportOut {
    pub files: Vec<Vec<u8>>,
    pub ops: usize,
    pub photos: usize,
}

fn peer_since(conn: &Connection, peer: Option<&str>) -> AppResult<(Vv, Vec<String>)> {
    let mut all: Vec<(String, Vv)> = vec![];
    let mut st = conn.prepare("SELECT device_id,vv FROM peer_vv")?;
    for r in st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
        let (d, j) = r?;
        all.push((d, serde_json::from_str(&j).unwrap_or_default()));
    }
    if let Some(p) = peer {
        let v = all.iter().find(|(d, _)| d == p).map(|(_, v)| v.clone());
        return Ok((v.unwrap_or_default(), vec![p.to_string()]));
    }
    // Tüm eşler: her cihaz için en küçük seq (hiçbir eş eksik kalmasın)
    let ids: Vec<String> = all.iter().map(|(d, _)| d.clone()).collect();
    let mut min: Vv = Vv::new();
    if let Some((_, first)) = all.first() {
        for dev in first.keys() {
            let m = all.iter().map(|(_, v)| v.get(dev).copied().unwrap_or(0)).min().unwrap_or(0);
            min.insert(dev.clone(), m);
        }
    }
    Ok((min, ids))
}

/// Eşe gönderilecek dosya(lar)ı üretir. `photos_dir`: eşitleme kopyaları buradan okunur.
pub fn build_files(conn: &Connection, photos_dir: &Path, peer: Option<&str>) -> AppResult<ExportOut> {
    let (since, targets) = peer_since(conn, peer)?;
    let ops = ops_since(conn, &since)?;
    if ops.len() > MAX_OPS {
        return Err(AppError::validation("Gönderilecek değişiklik sayısı çok fazla."));
    }
    // Eşin henüz görüntüsünü almadığı fotoğraflar (sha256 kimliği) ve eşitleme kopyaları
    let mut blobs: Vec<(String, Vec<u8>)> = vec![];
    {
        let mut st = conn.prepare("SELECT sha256,sync_file_name FROM photos ORDER BY id")?;
        let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?.collect::<Result<Vec<_>, _>>()?;
        for (sha, name) in rows {
            let missing = targets.is_empty()
                || targets.iter().any(|t| {
                    conn.query_row("SELECT 1 FROM peer_blobs WHERE device_id=?1 AND sha256=?2", params![t, sha], |_| Ok(())).optional().ok().flatten().is_none()
                });
            if missing && !blobs.iter().any(|(s, _)| *s == sha) {
                if let Ok(b) = crate::photos::read_file(photos_dir, &name) {
                    blobs.push((sha, b));
                }
            }
        }
    }
    let (id, key) = family_keys(conn)?;
    let mut parts: Vec<SyncFile> = vec![];
    let aliases: Vec<(String, String)> = {
        let mut st = conn.prepare("SELECT old_uid,new_uid FROM uid_alias ORDER BY old_uid LIMIT 20000")?;
        let rows = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<Vec<_>, _>>()?;
        rows
    };
    let have_blobs: Vec<String> = {
        let mut st = conn.prepare("SELECT DISTINCT sha256 FROM photos ORDER BY sha256 LIMIT 20000")?;
        let rows = st.query_map([], |r| r.get(0))?.collect::<Result<Vec<_>, _>>()?;
        rows
    };
    let me = device_id(conn)?;
    let mut echo: BTreeMap<String, (i64, String)> = BTreeMap::new();
    for (d, n) in vv(conn)? {
        if d != me && n > 0 {
            echo.insert(d.clone(), (n, ops_window_digest(conn, &d, n)?));
        }
    }
    let rotated: Vec<String> = get_state(conn, "rotated")?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
    let new_part = |ops: Vec<Op>| -> AppResult<SyncFile> {
        Ok(SyncFile {
            from: device_id(conn)?,
            from_name: get_state(conn, "device_name")?.unwrap_or_default(),
            created: Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true),
            vv_sender: vv(conn)?,
            ops,
            blobs: BTreeMap::new(),
            aliases: aliases.clone(),
            app: env!("CARGO_PKG_VERSION").to_string(),
            schema: crate::db::LATEST_VERSION,
            have_blobs: have_blobs.clone(),
            echo: echo.clone(),
            rotated: rotated.clone(),
        })
    };
    let op_count = ops.len();
    let mut cur = new_part(ops)?;
    let mut cur_bytes = 0usize;
    let photo_count = blobs.len();
    for (sha, b) in blobs {
        let enc = STANDARD.encode(&b);
        if cur_bytes > 0 && cur_bytes + enc.len() > PART_TARGET_BYTES {
            parts.push(std::mem::replace(&mut cur, new_part(vec![])?));
            cur_bytes = 0;
        }
        cur_bytes += enc.len();
        cur.blobs.insert(sha, enc);
    }
    parts.push(cur);
    let mut files = vec![];
    for p in &parts {
        let plain = serde_json::to_vec(p).map_err(AppError::internal)?;
        files.push(seal(&id, &key, &plain)?);
    }
    // Görüntüler burada "teslim edildi" sayılmaz: eş, sonraki dosyasındaki `have_blobs` ile bildirene
    // (ya da kendi fotoğraf op'unu gönderene) kadar her dışa aktarmada yeniden gönderilir.
    Ok(ExportOut { files, ops: op_count, photos: photo_count })
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_senaryo;
