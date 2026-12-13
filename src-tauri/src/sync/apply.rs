//! Gelen eşitleme dosyasını uygular. Her satırın (tbl, uid) son hali, op GEÇMİŞİNDEN (`ops`)
//! alan başına en büyük `(hlc, device_id)` kazanır kuralıyla yeniden hesaplanır; böylece teslim
//! sırası/tekrarı sonucu etkilemez. Tek transaction; hata olursa hiçbir şey yazılmaz.

use super::*;
use crate::calendar;
use crate::photos;
use crate::store::{self, GrowthInput, NewDose, PhotoFiles, ReactionInput};
use crate::validate as v;
use chrono::NaiveDate;
use std::collections::{BTreeMap, BTreeSet, HashMap};

type W = BTreeMap<String, (i64, String, Value)>;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ChildProposal {
    pub incoming_uid: String,
    pub incoming_name: String,
    pub birth_date: String,
    pub local_child_id: i64,
    pub local_name: String,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct ApplyResult {
    pub from_name: String,
    pub applied_ops: usize,
    /// Uygulanan op'ların dokunduğu kayıt sayısı (ekranda gösterilen).
    pub applied_changes: usize,
    pub duplicate_ops: usize,
    /// Zaten var olan op'ların dokunduğu kayıt sayısı (ekranda gösterilen).
    pub duplicate_changes: usize,
    pub rejected_ops: usize,
    pub rejected_rows: usize,
    /// Ebeveyn kaydı, fotoğraf görüntüsü ya da kullanıcı onayı bekleyen satır sayısı.
    pub pending_rows: usize,
    /// Silinmiş bir kaydı düzenleyen eş değişiklikleri (silme kazandı).
    pub delete_wins: usize,
    pub new_photos: usize,
    /// Bu uygulamada cihaz kimliği yenilendi (veritabanı geri alınmıştı; eşlerden eski op'lar yeniden gelir).
    pub device_rotated: bool,
    /// Gönderenin görmediği yerel op sayısı ("Geri gönder").
    pub send_back_count: usize,
    /// Aynı sayı, kayıt bazında.
    pub send_back_changes: usize,
    pub proposals: Vec<ChildProposal>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SyncPreview {
    pub from_name: String,
    pub created: String,
    pub op_count: usize,
    pub new_op_count: usize,
    /// Yeni op'ların dokunduğu kayıt sayısı (ekranda gösterilen).
    pub new_change_count: usize,
    pub already_applied: bool,
    pub lines: Vec<String>,
    pub new_photos: usize,
    pub invalid_ops: usize,
    pub delete_wins: usize,
    pub proposals: Vec<ChildProposal>,
    /// Şu an bekleyen (ebeveyn/katalog/doğrulama/onay) satır sayısı; dosya uygulanınca yeniden denenir.
    pub pending_rows: usize,
}

// ---------- uid takma adları ----------

const ALIAS_DEPTH: usize = 16;

/// Takma ad zincirini (en çok `ALIAS_DEPTH` adım) kanonik uid'ye kadar izler.
pub(crate) fn canon(conn: &Connection, uid: &str) -> AppResult<String> {
    let mut cur = uid.to_string();
    for _ in 0..ALIAS_DEPTH {
        let next: Option<String> = conn.query_row("SELECT new_uid FROM uid_alias WHERE old_uid=?1", [&cur], |r| r.get(0)).optional()?;
        match next {
            Some(n) if n != cur => cur = n,
            _ => break,
        }
    }
    Ok(cur)
}

/// `c` ve ona doğrudan ya da zincirle bağlı tüm eski uid'ler.
fn group(conn: &Connection, c: &str) -> AppResult<Vec<String>> {
    let mut out = vec![c.to_string()];
    let mut st = conn.prepare("SELECT old_uid FROM uid_alias WHERE new_uid=?1")?;
    let mut i = 0;
    while i < out.len() && out.len() < 1024 {
        let kids = st.query_map([&out[i]], |r| r.get::<_, String>(0))?.collect::<Result<Vec<_>, _>>()?;
        for k in kids {
            if !out.contains(&k) {
                out.push(k);
            }
        }
        i += 1;
    }
    Ok(out)
}

/// `old` ve `new` aynı kayıttır. İkisi de önce kanonik uid'ye çözülür; kendine ya da döngüye yol açan
/// çift reddedilir (`false`). Küçük uid kazanır; kaybedenin tüm takma adları doğrudan kazananı gösterir.
/// Dönüş: yeni ilişki eklendiyse `Some(kazanan)`.
pub(crate) fn add_alias(conn: &Connection, old: &str, new: &str) -> AppResult<Option<String>> {
    let (a, b) = (canon(conn, old)?, canon(conn, new)?);
    if a == b {
        return Ok(None);
    }
    let (win, lose) = if a < b { (a, b) } else { (b, a) };
    conn.execute("INSERT OR REPLACE INTO uid_alias(old_uid,new_uid) VALUES(?1,?2)", params![lose, win])?;
    conn.execute("UPDATE uid_alias SET new_uid=?2 WHERE new_uid=?1", params![lose, win])?;
    Ok(Some(win))
}

fn tomb(conn: &Connection, tbl: &str, c: &str) -> AppResult<Option<i64>> {
    let mut best: Option<i64> = None;
    for u in group(conn, c)? {
        let h: Option<i64> = conn.query_row("SELECT hlc FROM tombstones WHERE tbl=?1 AND row_uid=?2", params![tbl, u], |r| r.get(0)).optional()?;
        best = best.max(h);
    }
    Ok(best)
}

fn local_id(conn: &Connection, tbl: &str, uid: &str) -> AppResult<Option<i64>> {
    Ok(conn.query_row(&format!("SELECT id FROM {tbl} WHERE uid=?1"), [uid], |r| r.get(0)).optional()?)
}

fn winners(conn: &Connection, tbl: &str, c: &str) -> AppResult<W> {
    let mut w = W::new();
    for u in group(conn, c)? {
        let mut st = conn.prepare("SELECT field,value,hlc,device_id FROM ops WHERE tbl=?1 AND row_uid=?2 AND field NOT LIKE '\\_%' ESCAPE '\\'")?;
        let rows = st
            .query_map(params![tbl, u], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get::<_, String>(3)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        for (f, val, h, d) in rows {
            let val: Value = serde_json::from_str(&val).unwrap_or(Value::Null);
            let better = match w.get(&f) {
                Some((bh, bd, _)) => (h, d.as_str()) > (*bh, bd.as_str()),
                None => true,
            };
            if better {
                w.insert(f, (h, d, val));
            }
        }
    }
    Ok(w)
}

fn fv<'a>(w: &'a W, k: &str) -> Option<&'a Value> {
    w.get(k).map(|(_, _, v)| v).filter(|v| !v.is_null())
}
fn fs(w: &W, k: &str) -> Option<String> {
    fv(w, k).and_then(|v| v.as_str()).map(String::from)
}
fn fi(w: &W, k: &str) -> Option<i64> {
    fv(w, k).and_then(|v| v.as_i64())
}
fn fo(w: &W, k: &str) -> Option<String> {
    fs(w, k)
}

// ---------- doğrulama (op düzeyi) ----------

fn allowed_fields(tbl: &str) -> &'static [&'static str] {
    match tbl {
        "children" => &["name", "birth_date", "gender", "color", "doctor_uid", "country"],
        "contacts" => &["name", "role", "phone", "email", "note"],
        "doses" => &["child_uid", "vaccine_code", "custom_name", "dose_label", "due_date", "status", "done_date", "place", "lot_no", "note", "is_custom"],
        "growth" => &["child_uid", "measured_on", "weight_g", "length_mm", "head_mm", "note"],
        "reactions" => &["child_uid", "dose_uid", "observed_on", "fever_c10", "symptoms", "note"],
        "photos" => &["child_uid", "dose_uid", "kind", "taken_on", "sort_order", "note", "sha256"],
        _ => &[],
    }
}

/// Gelen op'ta kabul edilen en büyük HLC: yerel saat + 2 gün (saat kayması payı; yanlış kurulu
/// saatli bir telefon ile geride kalan bir telefon arasındaki fark bir günü aşabilir). Daha büyüğü, yerel
/// saati sonsuza taşıyıp sonraki yazmaları bozacağı için geçersizdir.
fn max_hlc() -> i64 {
    now_ms().saturating_add(2 * 86_400_000).saturating_mul(65536)
}

fn valid_op(o: &Op, max_h: i64) -> bool {
    if !crate::db::is_valid_uid(&o.d) || !crate::db::is_valid_uid(&o.r) || o.s < 1 || o.h < 0 || o.h > max_h || !TABLES.contains(&o.t.as_str()) {
        return false;
    }
    if o.f == "_created" || o.f == "_deleted" {
        return o.v == Value::Bool(true);
    }
    if !allowed_fields(&o.t).contains(&o.f.as_str()) {
        return false;
    }
    match &o.v {
        Value::Null | Value::Bool(_) | Value::Number(_) => true,
        Value::String(s) => s.chars().count() <= 1000,
        Value::Array(a) => a.len() <= 16 && a.iter().all(|x| x.as_str().is_some_and(|s| s.len() <= 32)),
        Value::Object(_) => false,
    }
}

fn norm_name(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'ı' | 'İ' => 'i',
            'ç' => 'c',
            'ğ' => 'g',
            'ö' => 'o',
            'ş' => 's',
            'ü' => 'u',
            x => x,
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

// ---------- bağlam ----------

struct Cx<'a> {
    conn: &'a Connection,
    blobs: &'a BTreeMap<String, Vec<u8>>,
    dir: &'a Path,
    today: NaiveDate,
    written: Vec<String>,
    remove: Vec<String>,
    affected: BTreeSet<i64>,
    new_photos: usize,
}

#[derive(Debug, PartialEq)]
enum Outcome {
    Applied,
    Dead,
    /// Doğrulamadan geçmedi (neden: "katalog" ya da "dogrulama"); satır `pending_ops`'ta bekler ve
    /// katalog/uygulama güncellenince yeniden denenir.
    Rejected(&'static str),
    Pending(&'static str),
}

thread_local! {
    #[cfg(test)]
    pub(crate) static CATALOG_OVERRIDE: std::cell::Cell<Option<&'static calendar::Catalog>> = const { std::cell::Cell::new(None) };
}

/// Eşitleme doğrulamasının kullandığı katalog (testlerde değiştirilebilir).
fn catalog() -> &'static calendar::Catalog {
    #[cfg(test)]
    if let Some(c) = CATALOG_OVERRIDE.with(|c| c.get()) {
        return c;
    }
    calendar::catalog()
}

fn set_pending(conn: &Connection, tbl: &str, uid: &str, reason: &str) -> AppResult<()> {
    conn.execute("INSERT OR REPLACE INTO pending_ops(tbl,row_uid,reason) VALUES(?1,?2,?3)", params![tbl, uid, reason])?;
    Ok(())
}
fn clear_pending(conn: &Connection, tbl: &str, uid: &str) -> AppResult<()> {
    conn.execute("DELETE FROM pending_ops WHERE tbl=?1 AND row_uid=?2", params![tbl, uid])?;
    Ok(())
}

fn child_match_candidate(conn: &Connection, name: &str, birth: &str, skip: &[String]) -> AppResult<Option<(i64, String, String)>> {
    let key = norm_name(name);
    for c in store::list_children(conn)? {
        if c.birth_date == birth && norm_name(&c.name) == key && !skip.contains(&c.uid) {
            return Ok(Some((c.id, c.uid, c.name)));
        }
    }
    Ok(None)
}

/// İki kaydı birleştirir: küçük uid kazanır, diğeri takma ad olur.
fn merge_uids(cx: &mut Cx, tbl: &str, local_id_: i64, local_uid: &str, incoming: &str) -> AppResult<String> {
    let conn = cx.conn;
    add_alias(conn, local_uid, incoming)?;
    let win = canon(conn, local_uid)?;
    let lose = if local_uid == win { incoming.to_string() } else { local_uid.to_string() };
    if local_uid != win {
        store::rewrite_uid(conn, tbl, local_id_, &win)?;
    }
    // Yalnızca önbellek: yerel varsayılanlar yeniden yayılmaz (op'lar HLC 0 ile yazılmıştı; kazananı
    // her zaman `ops` geçmişi belirler), satır uygulanınca saatler `winners` ile yeniden kurulur.
    conn.execute("DELETE FROM field_clock WHERE tbl=?1 AND (row_uid=?2 OR row_uid=?3)", params![tbl, local_uid, incoming])?;
    clear_pending(conn, tbl, &lose)?;
    Ok(win)
}

// ---------- satır uygulama ----------

fn process_row(cx: &mut Cx, tbl: &str, uid_in: &str) -> AppResult<Outcome> {
    let conn = cx.conn;
    let mut c = canon(conn, uid_in)?;
    if let Some(_h) = tomb(conn, tbl, &c)? {
        remove_local(cx, tbl, &c)?;
        clear_pending(conn, tbl, &c)?;
        return Ok(Outcome::Dead);
    }
    let w0 = winners(conn, tbl, &c)?;
    // Eşleştirme/birleştirme adımı (satır yerelde yoksa)
    if local_id(conn, tbl, &c)?.is_none() {
        match tbl {
            "children" => {
                if let (Some(name), Some(birth)) = (fs(&w0, "name"), fs(&w0, "birth_date")) {
                    let decision = get_state(conn, &format!("match:{c}"))?;
                    let g = group(conn, &c)?;
                    if let Some((lid, luid, _)) = child_match_candidate(conn, &name, &birth, &g)? {
                        match decision.as_deref() {
                            Some("separate") => {}
                            Some(d) if d.starts_with("merge:") => {
                                c = merge_uids(cx, tbl, lid, &luid, &c)?;
                            }
                            _ => {
                                set_pending(conn, tbl, &c, "match")?;
                                return Ok(Outcome::Pending("match"));
                            }
                        }
                    }
                }
            }
            "doses" if fi(&w0, "is_custom") != Some(1) => {
                {
                    if let (Some(cu), Some(code), Some(label)) = (fs(&w0, "child_uid"), fs(&w0, "vaccine_code"), fs(&w0, "dose_label")) {
                        if let Some(cid) = local_id(conn, "children", &canon(conn, &cu)?)? {
                            let found: Option<(i64, String)> = conn
                                .query_row(
                                    "SELECT id,uid FROM doses WHERE child_id=?1 AND vaccine_code=?2 AND dose_label=?3 AND is_custom=0",
                                    params![cid, code, label],
                                    |r| Ok((r.get(0)?, r.get(1)?)),
                                )
                                .optional()?;
                            if let Some((lid, luid)) = found {
                                if luid != c {
                                    c = merge_uids(cx, tbl, lid, &luid, &c)?;
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let w = winners(conn, tbl, &c)?;
    let out = match tbl {
        "contacts" => do_contact(cx, &c, &w)?,
        "children" => do_child(cx, &c, &w)?,
        "doses" => do_dose(cx, &c, &w)?,
        "growth" => do_growth(cx, &c, &w)?,
        "reactions" => do_reaction(cx, &c, &w)?,
        "photos" => do_photo(cx, &c, &w)?,
        _ => Outcome::Rejected("dogrulama"),
    };
    match &out {
        Outcome::Pending(r) | Outcome::Rejected(r) => set_pending(conn, tbl, &c, r)?,
        _ => clear_pending(conn, tbl, &c)?,
    }
    if out == Outcome::Applied {
        for (f, (h, d, _)) in &w {
            bump_clock(conn, tbl, &c, f, *h, d)?;
        }
        // Uygulanan satırın `updated_at` değeri uygulama anı değil, kazanan değerlerin zamanıdır:
        // sonradan op'lara dökülürse (cihaz kimliği değişimi) eşin daha yeni değişikliğini ezmesin.
        let newest = w.values().map(|(h, _, _)| *h).max().unwrap_or(0).max(0) >> 16;
        let ms = newest.min(now_ms());
        if let Some(t) = DateTime::<Utc>::from_timestamp_millis(ms) {
            conn.execute(&format!("UPDATE {tbl} SET updated_at=?1 WHERE uid=?2"), params![t.to_rfc3339_opts(SecondsFormat::Secs, true), c])?;
        }
    }
    Ok(out)
}

fn remove_local(cx: &mut Cx, tbl: &str, c: &str) -> AppResult<()> {
    let conn = cx.conn;
    for u in group(conn, c)? {
        let Some(id) = local_id(conn, tbl, &u)? else { continue };
        match tbl {
            "children" => {
                cx.remove.extend(store::photo_files_of_child(conn, id)?);
                store::delete_child(conn, id)?;
            }
            "contacts" => store::delete_contact(conn, id)?,
            "doses" => {
                let child: i64 = conn.query_row("SELECT child_id FROM doses WHERE id=?1", [id], |r| r.get(0))?;
                cx.affected.insert(child);
                store::remove_dose_row(conn, id)?
            }
            "growth" => store::delete_growth(conn, id)?,
            "reactions" => store::delete_reaction(conn, id)?,
            "photos" => {
                let p = store::get_photo(conn, id)?;
                cx.remove.extend([p.file_name, p.sync_file_name]);
                store::remove_photo_row(conn, id)?
            }
            _ => {}
        }
    }
    Ok(())
}

fn parent_child(cx: &Cx, w: &W) -> AppResult<Result<(i64, NaiveDate), Outcome>> {
    let conn = cx.conn;
    let Some(cu) = fs(w, "child_uid") else { return Ok(Err(Outcome::Pending("ebeveyn"))) };
    let cc = canon(conn, &cu)?;
    match local_id(conn, "children", &cc)? {
        Some(id) => {
            let birth = v::parse_date(&store::get_child(conn, id)?.birth_date, "Doğum tarihi")?;
            Ok(Ok((id, birth)))
        }
        None if tomb(conn, "children", &cc)?.is_some() => Ok(Err(Outcome::Dead)),
        None => Ok(Err(Outcome::Pending("ebeveyn"))),
    }
}

fn do_contact(cx: &mut Cx, c: &str, w: &W) -> AppResult<Outcome> {
    let conn = cx.conn;
    let Some(name) = fs(w, "name") else { return Ok(Outcome::Pending("eksik")) };
    let input = store::ContactInput { name, role: fs(w, "role").unwrap_or_else(|| "diger".into()), phone: fo(w, "phone"), email: fo(w, "email"), note: fo(w, "note") };
    let Ok(clean) = store::clean_contact(&input) else { return Ok(Outcome::Rejected("dogrulama")) };
    match local_id(conn, "contacts", c)? {
        Some(id) => {
            store::write_contact_fields(conn, id, &clean)?;
        }
        None => {
            store::insert_contact_row(conn, &clean, &Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true), Some(c))?;
        }
    }
    Ok(Outcome::Applied)
}

fn do_child(cx: &mut Cx, c: &str, w: &W) -> AppResult<Outcome> {
    let conn = cx.conn;
    let (Some(name), Some(birth)) = (fs(w, "name"), fs(w, "birth_date")) else { return Ok(Outcome::Pending("eksik")) };
    let clean = (|| -> AppResult<store::CleanChild> {
        Ok(store::CleanChild {
            name: v::required_text(&name, "İsim", v::NAME_MAX)?,
            birth: v::parse_date(&birth, "Doğum tarihi")?,
            gender: v::gender(&fo(w, "gender"))?,
            color: v::color(fi(w, "color").unwrap_or(0))?,
            photo: None,
            // Eski sürümden gelen çocukta alan yok: Türkiye.
            country: v::country(fo(w, "country").as_deref())?,
        })
    })();
    let Ok(clean) = clean else { return Ok(Outcome::Rejected("dogrulama")) };
    let doctor = match fs(w, "doctor_uid") {
        Some(u) => local_id(conn, "contacts", &canon(conn, &u)?)?,
        None => None,
    };
    let id = match local_id(conn, "children", c)? {
        Some(id) => {
            let old = store::get_child(conn, id)?;
            let country_changed = old.country != clean.country;
            store::write_child_fields(conn, id, &store::CleanChild { photo: old.photo_path, ..clean })?;
            if old.doctor_id != doctor {
                store::set_child_doctor(conn, id, doctor)?;
            }
            if country_changed {
                // Eş de aynısını yaptı: yeni ülkenin eksik dozları eklenir, eski ülkenin boş planlıları
                // yerelde kalkar (aileyken mezar taşı yazılmaz).
                store::sync_eligibility(conn, id, calendar::catalog(), calendar::SCHEDULE_VERSION)?;
            }
            id
        }
        None => {
            let id = store::insert_child_row(conn, &clean, &Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true), doctor, Some(c))?;
            // Katalog dozları yoksa (yeni çocuk): eşin op'ları dozları getirir; eksik olanlar sonra
            // yerel takvimden tamamlanmaz (aynı kayıtlar eşten gelir).
            id
        }
    };
    cx.affected.insert(id);
    Ok(Outcome::Applied)
}

fn do_dose(cx: &mut Cx, c: &str, w: &W) -> AppResult<Outcome> {
    let conn = cx.conn;
    let (child_id, birth) = match parent_child(cx, w)? {
        Ok(x) => x,
        Err(o) => return Ok(o),
    };
    let (Some(code), Some(label)) = (fs(w, "vaccine_code"), fs(w, "dose_label")) else { return Ok(Outcome::Pending("eksik")) };
    let custom = fi(w, "is_custom") == Some(1);
    let status = fs(w, "status").unwrap_or_else(|| "planned".into());
    let Ok(status) = v::status(&status) else { return Ok(Outcome::Rejected("dogrulama")) };
    let parsed = (|| -> AppResult<_> {
        let place = v::optional_text(&fo(w, "place"), "Yer", v::PLACE_MAX, false)?;
        let lot = v::optional_text(&fo(w, "lot_no"), "Lot", v::LOT_MAX, false)?;
        let note = v::optional_text(&fo(w, "note"), "Not", v::NOTE_MAX, true)?;
        let due_in = fs(w, "due_date").map(|s| v::parse_date(&s, "Vade")).transpose()?;
        let done = fs(w, "done_date").map(|s| v::parse_date(&s, "Yapılma")).transpose()?;
        let cname = if custom { Some(v::required_text(&fo(w, "custom_name").unwrap_or_default(), "Aşı adı", v::NAME_MAX)?) } else { None };
        Ok((place, lot, note, due_in, done, cname))
    })();
    let Ok((place, lot, note, due_in, done, cname)) = parsed else { return Ok(Outcome::Rejected("dogrulama")) };
    let baseline = if custom {
        match due_in {
            Some(d) => d,
            None => return Ok(Outcome::Pending("eksik")),
        }
    } else {
        // Eş daha yeni bir katalogla dozu eklemiş olabilir: kayıt bekler, katalog gelince uygulanır.
        let Some(def) = catalog().asilar.iter().find(|a| a.kod == code).and_then(|a| a.dozlar.iter().find(|d| d.etiket == label)) else {
            return Ok(Outcome::Rejected("katalog"));
        };
        calendar::baseline_due(def, birth)
    };
    let done_date = if status == "done" { Some(done.unwrap_or(baseline)) } else { None };
    let (place, lot, note) = (place.as_deref(), lot.as_deref(), note.as_deref());
    match local_id(conn, "doses", c)? {
        Some(id) => {
            let cur = store::get_dose(conn, id)?;
            let due = if custom || status == "postponed" { due_in.map(v::iso).unwrap_or(cur.due_date.clone()) } else { cur.due_date.clone() };
            store::write_dose_fields(conn, id, status, done_date.map(v::iso).as_deref(), &due, place, lot, note)?;
        }
        None => {
            let due = if status == "postponed" { due_in.unwrap_or(baseline) } else { baseline };
            let due = v::iso(due);
            let dd = done_date.map(v::iso);
            store::insert_dose_row(conn, child_id, &NewDose {
                code: &code, custom_name: cname.as_deref(), label: &label, due: &due, status,
                done_date: dd.as_deref(), place, lot_no: lot, note, schedule_version: calendar::SCHEDULE_VERSION, uid: Some(c),
            })?;
        }
    }
    cx.affected.insert(child_id);
    Ok(Outcome::Applied)
}

fn do_growth(cx: &mut Cx, c: &str, w: &W) -> AppResult<Outcome> {
    let conn = cx.conn;
    let (child_id, birth) = match parent_child(cx, w)? {
        Ok(x) => x,
        Err(o) => return Ok(o),
    };
    let Some(on) = fs(w, "measured_on") else { return Ok(Outcome::Pending("eksik")) };
    let input = GrowthInput { measured_on: on, weight_g: fi(w, "weight_g"), length_mm: fi(w, "length_mm"), head_mm: fi(w, "head_mm"), note: fo(w, "note") };
    let Ok(clean) = store::clean_growth(&input, birth, cx.today) else { return Ok(Outcome::Rejected("dogrulama")) };
    match local_id(conn, "growth", c)? {
        Some(id) => {
            store::write_growth_fields(conn, id, &clean)?;
        }
        None => {
            store::insert_growth_row(conn, child_id, &clean, &Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true), Some(c))?;
        }
    }
    Ok(Outcome::Applied)
}

fn dose_ref(cx: &Cx, w: &W) -> AppResult<Result<Option<i64>, Outcome>> {
    let conn = cx.conn;
    let Some(du) = fs(w, "dose_uid") else { return Ok(Ok(None)) };
    let dc = canon(conn, &du)?;
    match local_id(conn, "doses", &dc)? {
        Some(id) => Ok(Ok(Some(id))),
        None if tomb(conn, "doses", &dc)?.is_some() => Ok(Ok(None)),
        None => Ok(Err(Outcome::Pending("doz"))),
    }
}

fn do_reaction(cx: &mut Cx, c: &str, w: &W) -> AppResult<Outcome> {
    let conn = cx.conn;
    let (child_id, birth) = match parent_child(cx, w)? {
        Ok(x) => x,
        Err(o) => return Ok(o),
    };
    let dose_id = match dose_ref(cx, w)? {
        Ok(x) => x,
        Err(o) => return Ok(o),
    };
    let Some(on) = fs(w, "observed_on") else { return Ok(Outcome::Pending("eksik")) };
    let symptoms: Vec<String> = fv(w, "symptoms").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    let input = ReactionInput { dose_id, observed_on: on, fever_c10: fi(w, "fever_c10"), symptoms, note: fo(w, "note") };
    let Ok(mut clean) = store::clean_reaction(&input, birth, cx.today) else { return Ok(Outcome::Rejected("dogrulama")) };
    clean.dose_id = dose_id;
    match local_id(conn, "reactions", c)? {
        Some(id) => {
            store::write_reaction_fields(conn, id, &clean)?;
        }
        None => {
            store::insert_reaction_row(conn, child_id, &clean, &Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true), Some(c))?;
        }
    }
    Ok(Outcome::Applied)
}

fn do_photo(cx: &mut Cx, c: &str, w: &W) -> AppResult<Outcome> {
    let conn = cx.conn;
    let (child_id, birth) = match parent_child(cx, w)? {
        Ok(x) => x,
        Err(o) => return Ok(o),
    };
    let (Some(kind), Some(taken), Some(sha)) = (fs(w, "kind"), fs(w, "taken_on"), fs(w, "sha256")) else { return Ok(Outcome::Pending("eksik")) };
    let dose_id = match dose_ref(cx, w)? {
        Ok(x) => x,
        Err(o) => return Ok(o),
    };
    let parsed = (|| -> AppResult<_> {
        let kind = v::photo_kind(&kind)?;
        let on = v::date_in_life(&taken, "Çekim tarihi", birth, cx.today)?;
        let note = v::optional_text(&fo(w, "note"), "Not", v::NOTE_MAX, true)?;
        let sort = fi(w, "sort_order").unwrap_or(0);
        if !(0..=100_000).contains(&sort) || sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(AppError::validation("geçersiz fotoğraf"));
        }
        Ok((kind, v::iso(on), note, sort))
    })();
    let Ok((kind, on, note, sort)) = parsed else { return Ok(Outcome::Rejected("dogrulama")) };
    if let Some(id) = local_id(conn, "photos", c)? {
        // Fotoğraflar değişmez: yalnızca not/tarih/sıra
        store::write_photo_fields(conn, id, &on, sort, note.as_deref())?;
        return Ok(Outcome::Applied);
    }
    if store::check_photo_link(conn, child_id, kind, dose_id).is_err() {
        return Ok(Outcome::Rejected("dogrulama"));
    }
    // Görüntü: dosyadan, yoksa yerelde aynı kimlikli bir kopyadan
    let bytes: Option<Vec<u8>> = match cx.blobs.get(&sha) {
        Some(b) => Some(b.clone()),
        None => {
            let name: Option<String> = conn.query_row("SELECT sync_file_name FROM photos WHERE sha256=?1 LIMIT 1", [&sha], |r| r.get(0)).optional()?;
            name.and_then(|n| photos::read_file(cx.dir, &n).ok())
        }
    };
    let Some(bytes) = bytes else { return Ok(Outcome::Pending("goruntu")) };
    // 'profil' tekliği: hlc büyük olan kalır
    if kind == "profil" {
        let existing: Option<(i64, String)> = conn
            .query_row("SELECT id,uid FROM photos WHERE child_id=?1 AND kind='profil'", [child_id], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()?;
        if let Some((eid, euid)) = existing {
            let clk = |uid: &str| -> AppResult<(i64, String)> {
                Ok(conn
                    .query_row("SELECT hlc,device_id FROM field_clock WHERE tbl='photos' AND row_uid=?1 AND field='kind'", [uid], |r| Ok((r.get(0)?, r.get(1)?)))
                    .optional()?
                    .unwrap_or((0, String::new())))
            };
            let mine = w.get("kind").map(|(h, d, _)| (*h, d.clone())).unwrap_or((0, String::new()));
            let theirs = clk(&euid)?;
            if mine > theirs {
                let p = store::get_photo(conn, eid)?;
                cx.remove.extend([p.file_name, p.sync_file_name]);
                store::remove_photo_row(conn, eid)?;
                conn.execute("INSERT OR REPLACE INTO tombstones(tbl,row_uid,hlc) VALUES('photos',?1,?2)", params![euid, mine.0])?;
            } else {
                conn.execute("INSERT OR REPLACE INTO tombstones(tbl,row_uid,hlc) VALUES('photos',?1,?2)", params![c, theirs.0])?;
                return Ok(Outcome::Dead);
            }
        }
    }
    // Alıcı eşitleme kopyasını hem ana hem eşitleme dosyası olarak saklar.
    let name = photos::write_new(cx.dir, &bytes)?;
    cx.written.push(name.clone());
    let clean = store::CleanPhoto { dose_id, kind, taken_on: on, sort_order: sort, note };
    let files = PhotoFiles { sha256: sha, file_name: name.clone(), sync_file_name: name };
    store::insert_photo_row(conn, child_id, &clean, &files, &Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true), Some(c))?;
    cx.new_photos += 1;
    Ok(Outcome::Applied)
}

// ---------- dışarıya açılan işlemler ----------

fn count_pending(conn: &Connection) -> AppResult<usize> {
    Ok(conn.query_row("SELECT count(*) FROM pending_ops", [], |r| r.get::<_, i64>(0))? as usize)
}

/// Onay bekleyen çocuk eşleştirme önerileri.
pub fn pending_matches(conn: &Connection) -> AppResult<Vec<ChildProposal>> {
    let mut out = vec![];
    let mut st = conn.prepare("SELECT row_uid FROM pending_ops WHERE tbl='children' AND reason='match'")?;
    let uids = st.query_map([], |r| r.get::<_, String>(0))?.collect::<Result<Vec<_>, _>>()?;
    for u in uids {
        let w = winners(conn, "children", &u)?;
        if let (Some(name), Some(birth)) = (fs(&w, "name"), fs(&w, "birth_date")) {
            if let Some((lid, _, lname)) = child_match_candidate(conn, &name, &birth, &group(conn, &u)?)? {
                out.push(ChildProposal { incoming_uid: u, incoming_name: name, birth_date: birth, local_child_id: lid, local_name: lname });
            }
        }
    }
    Ok(out)
}

fn run(
    conn: &mut Connection,
    file: Option<&SyncFile>,
    dir: &Path,
    today: NaiveDate,
    extra: &BTreeMap<String, Vec<u8>>,
) -> AppResult<ApplyResult> {
    let mut res = ApplyResult::default();
    let mut blobs: BTreeMap<String, Vec<u8>> = extra.clone();
    if let Some(f) = file {
        for (sha, b64) in &f.blobs {
            let Ok(bytes) = STANDARD.decode(b64) else { continue };
            if v::jpeg_bytes(&bytes, MAX_BLOB_BYTES, "Fotoğraf").is_ok() && sha.len() == 64 {
                blobs.insert(sha.clone(), bytes);
            }
        }
    }
    let slack = today + chrono::Duration::days(2); // saat kayması payı
    let remove = {
        let tx = conn.transaction()?;
        let mut cx = Cx { conn: &tx, blobs: &blobs, dir, today: slack, written: vec![], remove: vec![], affected: BTreeSet::new(), new_photos: 0 };
        let body = suppressed(|| -> AppResult<()> {
            let mut touched: BTreeSet<(usize, String, String)> = BTreeSet::new();
            let mut applied_rows: BTreeSet<(String, String)> = BTreeSet::new();
            let mut dup_rows: BTreeSet<(String, String)> = BTreeSet::new();
            if let Some(f) = file {
                res.from_name = f.from_name.clone();
                // Veritabanı geri alınmışsa (seq yeniden kullanılıyor): yeni cihaz kimliği, yeniden op'lama.
                if let Some((n, digest)) = f.echo.get(&device_id(&tx)?) {
                    if *n > 0 && ops_window_digest(&tx, &device_id(&tx)?, *n)? != *digest {
                        rotate_device(&tx)?;
                        res.device_rotated = true;
                    }
                }
                adopt_aliases(&tx, &f.aliases)?;
                let max_h = max_hlc();
                for o in &f.ops {
                    if !valid_op(o, max_h) {
                        res.rejected_ops += 1;
                        continue;
                    }
                    let c = canon(&tx, &o.r)?;
                    // Silinmiş kaydı düzenleyen eş değişikliği: silme kazanır (say)
                    if o.f != "_deleted" && o.f != "_created" {
                        if let Some(th) = tomb(&tx, &o.t, &c)? {
                            if o.h > th {
                                res.delete_wins += 1;
                            }
                        }
                    }
                    if !insert_op(&tx, o)? {
                        res.duplicate_ops += 1;
                        dup_rows.insert((o.t.clone(), c.clone()));
                        continue;
                    }
                    res.applied_ops += 1;
                    applied_rows.insert((o.t.clone(), c.clone()));
                    observe_hlc(&tx, o.h)?;
                    if o.f == "sha256" && o.d == f.from {
                        // fotoğrafı çeken eşin elinde görüntü vardır
                        if let Some(s) = o.v.as_str() {
                            tx.execute("INSERT OR IGNORE INTO peer_blobs(device_id,sha256) VALUES(?1,?2)", params![f.from, s])?;
                        }
                    }
                    if o.f == "_deleted" {
                        let g = group(&tx, &c)?;
                        for u in g {
                            tx.execute("INSERT OR REPLACE INTO tombstones(tbl,row_uid,hlc) VALUES(?1,?2,?3)", params![o.t, u, o.h])?;
                        }
                    }
                    touched.insert((tbl_rank(&o.t), o.t.clone(), c));
                }
            }
            res.applied_changes = applied_rows.len();
            res.duplicate_changes = dup_rows.difference(&applied_rows).count();
            // Bekleyen satırları da yeniden dene
            {
                let mut st = tx.prepare("SELECT tbl,row_uid FROM pending_ops")?;
                for r in st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
                    let (t, u) = r?;
                    touched.insert((tbl_rank(&t), t, u));
                }
            }
            for (_, t, u) in touched {
                if matches!(process_row(&mut cx, &t, &u)?, Outcome::Rejected(_)) {
                    res.rejected_rows += 1;
                }
            }
            // Türetilmiş vadeler: telafi zincirini etkilenen çocuklar için yeniden hesapla
            let affected: Vec<i64> = cx.affected.iter().copied().collect();
            for cid in affected {
                if tx.query_row("SELECT 1 FROM children WHERE id=?1", [cid], |_| Ok(())).optional()?.is_some() {
                    store::recalc_child(&tx, cid)?;
                }
            }
            Ok(())
        });
        let (written, remove, new_photos) = (cx.written.clone(), cx.remove.clone(), cx.new_photos);
        match body {
            Ok(()) => {
                res.new_photos = new_photos;
                if let Some(f) = file {
                    // eşin sürüm vektörü ve adı
                    let old: Vv = tx
                        .query_row("SELECT vv FROM peer_vv WHERE device_id=?1", [&f.from], |r| r.get::<_, String>(0))
                        .optional()?
                        .and_then(|j| serde_json::from_str(&j).ok())
                        .unwrap_or_default();
                    let mut merged = old;
                    for (d, s) in &f.vv_sender {
                        let e = merged.entry(d.clone()).or_insert(0);
                        *e = (*e).max(*s);
                    }
                    // Göndericinin bıraktığı eski kimlikler: gönderen o günlüğü kaybetti, sürümü onun
                    // bildirdiğine indir ki eski op'ları yeniden alsın.
                    for x in f.rotated.iter().take(16) {
                        match f.vv_sender.get(x) {
                            Some(s) => merged.insert(x.clone(), *s),
                            None => merged.remove(x),
                        };
                    }
                    for sha in f.have_blobs.iter().take(20_000) {
                        if sha.len() == 64 && sha.bytes().all(|b| b.is_ascii_hexdigit()) {
                            tx.execute("INSERT OR IGNORE INTO peer_blobs(device_id,sha256) VALUES(?1,?2)", params![f.from, sha])?;
                        }
                    }
                    tx.execute(
                        "INSERT INTO peer_vv(device_id,name,vv,last_sync) VALUES(?1,?2,?3,?4)
                         ON CONFLICT(device_id) DO UPDATE SET name=excluded.name, vv=excluded.vv, last_sync=excluded.last_sync",
                        params![f.from, f.from_name, serde_json::to_string(&merged).unwrap_or_default(), Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)],
                    )?;
                    let back = ops_since(&tx, &f.vv_sender)?;
                    res.send_back_count = back.len();
                    res.send_back_changes = distinct_rows(&back);
                }
                res.pending_rows = count_pending(&tx)?;
                res.proposals = pending_matches(&tx)?;
                tx.commit()?;
                remove
            }
            Err(e) => {
                drop(tx);
                photos::remove_files(dir, &written);
                return Err(e);
            }
        }
    };
    photos::remove_files(dir, &remove);
    Ok(res)
}

/// Ertelenen dozun kullanıcının seçtiği (eşitlenen) vadesi: op geçmişindeki `due_date` kazananı.
/// Telafi zinciri vadeyi yerelde ileri itebilir; zincir her hesaplanışında bu değerden başlanır ki
/// iki cihaz aynı sonuca varsın (geri alma sonrası da).
pub(crate) fn user_due(conn: &Connection, uid: &str) -> AppResult<Option<String>> {
    let c = canon(conn, uid)?;
    Ok(fs(&winners(conn, "doses", &c)?, "due_date"))
}

/// Eşin onayladığı birleştirmeleri (eski uid -> kazanan uid) benimser: yerelde eski uid'li çocuk/doz
/// varsa uid'si yeniden yazılır; böylece aynı çocuk için ikinci kez eşleştirme sorulmaz.
fn adopt_aliases(conn: &Connection, aliases: &[(String, String)]) -> AppResult<()> {
    for (old, new) in aliases.iter().take(20_000) {
        if !crate::db::is_valid_uid(old) || !crate::db::is_valid_uid(new) || old == new {
            continue;
        }
        let (a, b) = (canon(conn, old)?, canon(conn, new)?);
        if a == b {
            continue;
        }
        // "küçük uid kazanır": gelen çift ters yönlüyse de yerel kural geçerlidir
        let (win, lose) = if a < b { (a, b) } else { (b, a) };
        let mut blocked = false;
        for tbl in ["children", "doses"] {
            if let Some(id) = local_id(conn, tbl, &lose)? {
                if local_id(conn, tbl, &win)?.is_none() {
                    store::rewrite_uid(conn, tbl, id, &win)?;
                    conn.execute("DELETE FROM field_clock WHERE tbl=?1 AND (row_uid=?2 OR row_uid=?3)", params![tbl, lose, win])?;
                } else {
                    // İki yerel kayıt var: eşleştirme/birleştirme akışı karar verir
                    blocked = true;
                }
            }
        }
        if !blocked {
            add_alias(conn, old, new)?;
        }
    }
    Ok(())
}

/// Dosyayı uygular (tek transaction). `today`: yerel bugün (testlerde sabit).
pub fn apply(conn: &mut Connection, file: &SyncFile, photos_dir: &Path, today: NaiveDate) -> AppResult<ApplyResult> {
    run(conn, Some(file), photos_dir, today, &BTreeMap::new())
}

/// Bekleyen satırları (katalog/doğrulama/ebeveyn/görüntü) yeniden dener. Açılışta `reconcile_schedule`
/// sonrasında çağrılır.
pub fn retry_pending(conn: &mut Connection, photos_dir: &Path, today: NaiveDate) -> AppResult<ApplyResult> {
    run(conn, None, photos_dir, today, &BTreeMap::new())
}

/// Kullanıcı bir çocuk eşleştirme önerisini onayladı/reddetti; bekleyen satırlar yeniden işlenir.
pub fn confirm_match(conn: &mut Connection, incoming_uid: &str, merge: bool, photos_dir: &Path, today: NaiveDate) -> AppResult<ApplyResult> {
    let uid = canon(conn, incoming_uid)?;
    let prop = pending_matches(conn)?.into_iter().find(|p| p.incoming_uid == uid);
    let value = if merge {
        let p = prop.ok_or_else(|| AppError::validation("Bu eşleştirme önerisi artık geçerli değil."))?;
        let luid: String = conn.query_row("SELECT uid FROM children WHERE id=?1", [p.local_child_id], |r| r.get(0))?;
        format!("merge:{luid}")
    } else {
        "separate".to_string()
    };
    set_state(conn, &format!("match:{uid}"), &value)?;
    run(conn, None, photos_dir, today, &BTreeMap::new())
}

// ---------- önizleme ----------

pub fn preview(conn: &Connection, file: &SyncFile, today: NaiveDate) -> AppResult<SyncPreview> {
    let mut new_ops: Vec<&Op> = vec![];
    let mut invalid = 0;
    let mut delete_wins = 0;
    let max_h = max_hlc();
    for o in &file.ops {
        if !valid_op(o, max_h) {
            invalid += 1;
            continue;
        }
        let seen: bool = conn.query_row("SELECT 1 FROM ops WHERE device_id=?1 AND seq=?2", params![o.d, o.s], |_| Ok(())).optional()?.is_some();
        if seen {
            continue;
        }
        if o.f != "_deleted" && o.f != "_created" {
            if let Some(th) = tomb(conn, &o.t, &canon(conn, &o.r)?)? {
                if o.h > th {
                    delete_wins += 1;
                }
            }
        }
        new_ops.push(o);
    }
    // satır bazında grupla
    let mut groups: BTreeMap<(usize, String, String), Vec<&Op>> = BTreeMap::new();
    for o in &new_ops {
        groups.entry((tbl_rank(&o.t), o.t.clone(), o.r.clone())).or_default().push(o);
    }
    let get = |ops: &[&Op], f: &str| -> Option<Value> { ops.iter().filter(|o| o.f == f).max_by_key(|o| (o.h, o.d.clone())).map(|o| o.v.clone()) };
    let incoming_row = |tbl: &str, uid: &str| -> Vec<&Op> { new_ops.iter().filter(|o| o.t == tbl && o.r == uid).copied().collect() };
    let child_name = |uid: &str| -> String {
        if let Some(n) = get(&incoming_row("children", uid), "name").and_then(|v| v.as_str().map(String::from)) {
            return n;
        }
        if let Ok(c) = canon(conn, uid) {
            if let Ok(Some(n)) = conn.query_row("SELECT name FROM children WHERE uid=?1", [&c], |r| r.get::<_, String>(0)).optional() {
                return n;
            }
        }
        crate::i18n::t(crate::i18n::from_db(conn), "f.child", &[])
    };
    let lang = crate::i18n::from_db(conn);
    let tl = |id: &str, p: &[(&str, &str)]| crate::i18n::t(lang, id, p);
    let iso = |s: &str| crate::i18n::iso(lang, s);
    let short = |code: &str, custom: Option<String>| -> String {
        custom.unwrap_or_else(|| crate::i18n::vaccine_short(lang, code, calendar::short_name(code).unwrap_or(code)))
    };
    let mut lines = vec![];
    let mut merged_catalog = 0usize;
    let mut photos_new = 0usize;
    let mut proposals = vec![];
    for ((_, tbl, uid), ops) in &groups {
        let deleted = ops.iter().any(|o| o.f == "_deleted");
        let created = ops.iter().any(|o| o.f == "_created");
        match tbl.as_str() {
            "children" => {
                let name = child_name(uid);
                if deleted {
                    lines.push(tl("s.child_deleted", &[("name", &iso(&name))]));
                } else if created {
                    lines.push(tl("s.child_new", &[("name", &iso(&name))]));
                    let known = local_id(conn, "children", &canon(conn, uid)?)?.is_some();
                    if !known {
                        if let Some(birth) = get(ops, "birth_date").and_then(|v| v.as_str().map(String::from)) {
                            if let Some((lid, _, lname)) = child_match_candidate(conn, &name, &birth, &[])? {
                                proposals.push(ChildProposal { incoming_uid: uid.clone(), incoming_name: name.clone(), birth_date: birth, local_child_id: lid, local_name: lname });
                            }
                        }
                    }
                } else {
                    lines.push(tl("s.child_upd", &[("name", &iso(&name))]));
                }
            }
            "doses" => {
                let local: Option<(String, String, String, Option<String>)> = conn
                    .query_row(
                        "SELECT (SELECT uid FROM children WHERE id=d.child_id),vaccine_code,dose_label,custom_name FROM doses d WHERE uid=?1",
                        [canon(conn, uid)?],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                    )
                    .optional()?;
                let cu = get(ops, "child_uid").and_then(|v| v.as_str().map(String::from)).or(local.as_ref().map(|l| l.0.clone())).unwrap_or_default();
                let code = get(ops, "vaccine_code").and_then(|v| v.as_str().map(String::from)).or(local.as_ref().map(|l| l.1.clone())).unwrap_or_default();
                let label = get(ops, "dose_label").and_then(|v| v.as_str().map(String::from)).or(local.as_ref().map(|l| l.2.clone())).unwrap_or_default();
                let custom = get(ops, "custom_name").and_then(|v| v.as_str().map(String::from)).or(local.as_ref().and_then(|l| l.3.clone()));
                let what = format!("{} · {} {}", iso(&child_name(&cu)), iso(&short(&code, custom)), crate::i18n::dose_label(lang, &label));
                if deleted {
                    lines.push(tl("s.dose_deleted", &[("what", &what)]));
                    continue;
                }
                let status = get(ops, "status").and_then(|v| v.as_str().map(String::from));
                match status.as_deref() {
                    Some("done") => {
                        let d = get(ops, "done_date").and_then(|v| v.as_str().map(String::from)).map(|d| format!(" ({})", tr_date(&d))).unwrap_or_default();
                        lines.push(tl("s.dose_done", &[("what", &what), ("date", &d)]));
                    }
                    Some("postponed") => lines.push(tl("s.dose_postponed", &[("what", &what)])),
                    Some("skipped") => lines.push(tl("s.dose_skipped", &[("what", &what)])),
                    Some("planned") if !created => lines.push(tl("s.dose_undone", &[("what", &what)])),
                    _ if created && get(ops, "is_custom").and_then(|v| v.as_i64()) == Some(1) => lines.push(tl("s.dose_added", &[("what", &what)])),
                    _ if created => merged_catalog += 1,
                    _ => lines.push(tl("s.dose_upd", &[("what", &what)])),
                }
            }
            "growth" | "reactions" | "photos" => {
                let cu = get(ops, "child_uid").and_then(|v| v.as_str().map(String::from)).or_else(|| {
                    conn.query_row(&format!("SELECT (SELECT uid FROM children WHERE id=x.child_id) FROM {tbl} x WHERE uid=?1"), [canon(conn, uid).ok()?], |r| r.get::<_, Option<String>>(0)).ok().flatten()
                }).unwrap_or_default();
                let who = iso(&child_name(&cu));
                let (noun, verb) = match tbl.as_str() {
                    "growth" => (tl("s.noun_growth", &[]), get(ops, "measured_on")),
                    "reactions" => (tl("s.noun_reaction", &[]), get(ops, "observed_on")),
                    _ => (tl("s.noun_photo", &[]), get(ops, "taken_on")),
                };
                let date = verb.and_then(|v| v.as_str().map(|s| format!(" ({})", tr_date(s)))).unwrap_or_default();
                if tbl == "photos" && created {
                    photos_new += 1;
                }
                let id = if deleted { "s.row_deleted" } else if created { "s.row_added" } else { "s.row_upd" };
                lines.push(tl(id, &[("who", &who), ("noun", &noun), ("date", &date)]));
            }
            _ => {
                let name = get(ops, "name").and_then(|v| v.as_str().map(String::from)).unwrap_or_else(|| "?".into());
                let id = if deleted { "s.contact_deleted" } else if created { "s.contact_new" } else { "s.contact_upd" };
                lines.push(tl(id, &[("name", &iso(&name))]));
            }
        }
    }
    if merged_catalog > 0 {
        lines.push(tl("s.merged", &[("n", &merged_catalog.to_string())]));
    }
    lines.truncate(300);
    let _ = today;
    Ok(SyncPreview {
        from_name: file.from_name.clone(),
        created: file.created.clone(),
        op_count: file.ops.len(),
        new_op_count: new_ops.len(),
        new_change_count: distinct_rows(new_ops.iter().copied()),
        already_applied: new_ops.is_empty() && file.blobs.is_empty(),
        lines,
        new_photos: photos_new.max(file.blobs.len()),
        invalid_ops: invalid,
        delete_wins,
        proposals,
        pending_rows: count_pending(conn)?,
    })
}

/// "2026-11-12" -> "12.11.2026"
fn tr_date(s: &str) -> String {
    match (s.get(0..4), s.get(5..7), s.get(8..10)) {
        (Some(y), Some(m), Some(d)) if s.len() == 10 => format!("{d}.{m}.{y}"),
        _ => s.to_string(),
    }
}

#[allow(dead_code)]
fn _unused(_: HashMap<i32, i32>) {}
