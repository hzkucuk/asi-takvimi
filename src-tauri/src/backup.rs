//! Yedekleme: JSON (sürüm alanlı) + ZORUNLU parola ile şifreleme
//! (Argon2id -> XChaCha20-Poly1305). İçe aktarma doğrulanır ve tek transaction'da uygulanır.
//!
//! Şifreli dosya düzeni (baytlar):
//! `"ASIB"(4) | sürüm u8 | m_cost_kib u32 BE | t_cost u8 | parallelism u8 | salt(16) | nonce(24) | şifreli metin+tag`
//! Başlığın tamamı AEAD "associated data" olarak doğrulanır (parametre kurcalama sezilir).

use crate::calendar::{self, CUSTOM_CODE};
use crate::error::{AppError, AppResult};
use crate::photos;
use crate::store;
use crate::validate as v;
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use chrono::{SecondsFormat, Utc};
use zeroize::Zeroizing;
use base64::{engine::general_purpose::STANDARD, Engine};
use rusqlite::Connection;
use std::path::Path;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// Fotoğraflar (ana + eşitleme kopyası, base64) dahil üst sınır.
pub const MAX_BACKUP_BYTES: usize = 64 * 1024 * 1024;
const FORMAT: &str = "asi-takvimi-backup";
/// Sürüm 2: `contacts` ve `children[].doctor_id` eklendi.
/// Sürüm 3: `uid` alanları, `growth`, `reactions` ve `photos` (ana + eşitleme JPEG'leri, base64) eklendi.
/// Sürüm 1 ve 2 yedekleri okunmaya devam eder.
const FORMAT_VERSION: u32 = 3;
const MAGIC: &[u8; 4] = b"ASIB";
const ENC_VERSION: u8 = 1;
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 24;
const HEADER_LEN: usize = 4 + 1 + 4 + 1 + 1 + SALT_LEN + NONCE_LEN;
const MAX_CHILDREN: usize = 50;
const MAX_DOSES: usize = 20_000;
const MAX_ROWS: usize = 50_000;
const MAX_PHOTOS: usize = 10_000;
pub const PASSWORD_MIN: usize = 8;
pub const PASSWORD_MAX: usize = 256;

/// Varsayılan Argon2id parametreleri: 32 MiB, 3 tur, 1 hat (mobil için makul).
#[derive(Debug, Clone, Copy)]
pub struct KdfParams {
    pub m_kib: u32,
    pub t: u8,
    pub p: u8,
}
pub const DEFAULT_KDF: KdfParams = KdfParams { m_kib: 32 * 1024, t: 3, p: 1 };
// İçe aktarmada başlıktan gelen parametreler için üst sınırlar (hizmet reddi koruması).
const MAX_M_KIB: u32 = 128 * 1024;
const MAX_T: u8 = 10;
const MAX_P: u8 = 4;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackupFile {
    pub format: String,
    pub version: u32,
    pub created_at: String,
    pub schedule_version: String,
    pub children: Vec<BChild>,
    #[serde(default)]
    pub contacts: Vec<BContact>,
    pub doses: Vec<BDose>,
    pub settings: BTreeMap<String, String>,
    #[serde(default)]
    pub growth: Vec<BGrowth>,
    #[serde(default)]
    pub reactions: Vec<BReaction>,
    #[serde(default)]
    pub photos: Vec<BPhoto>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BChild {
    pub id: i64,
    pub name: String,
    pub birth_date: String,
    pub gender: Option<String>,
    pub color: i64,
    pub photo_path: Option<String>,
    #[serde(default)]
    pub doctor_id: Option<i64>,
    pub created_at: String,
    #[serde(default)]
    pub uid: Option<String>,
    /// Takvim ülkesi; Türkiye ise yazılmaz (eski sürümler `deny_unknown_fields` ile okuyabilsin).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BContact {
    pub id: i64,
    pub name: String,
    pub role: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub note: Option<String>,
    pub created_at: String,
    #[serde(default)]
    pub uid: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BDose {
    pub child_id: i64,
    pub vaccine_code: String,
    pub custom_name: Option<String>,
    pub dose_label: String,
    pub due_date: String,
    pub status: String,
    pub done_date: Option<String>,
    pub place: Option<String>,
    pub lot_no: Option<String>,
    pub note: Option<String>,
    pub schedule_version: String,
    #[serde(default)]
    pub uid: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BGrowth {
    #[serde(default)]
    pub uid: Option<String>,
    pub child_id: i64,
    pub measured_on: String,
    pub weight_g: Option<i64>,
    pub length_mm: Option<i64>,
    pub head_mm: Option<i64>,
    pub note: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BReaction {
    #[serde(default)]
    pub uid: Option<String>,
    pub child_id: i64,
    /// Bağlı dozun `uid` değeri (doz kimlikleri yedekte yoktur).
    #[serde(default)]
    pub dose_uid: Option<String>,
    pub observed_on: String,
    pub fever_c10: Option<i64>,
    #[serde(default)]
    pub symptoms: Vec<String>,
    pub note: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BPhoto {
    #[serde(default)]
    pub uid: Option<String>,
    pub child_id: i64,
    #[serde(default)]
    pub dose_uid: Option<String>,
    pub kind: String,
    pub taken_on: String,
    pub sort_order: i64,
    pub note: Option<String>,
    pub sha256: String,
    pub created_at: String,
    /// Ana JPEG (base64).
    pub main_b64: String,
    /// Eşitleme kopyası JPEG (base64).
    pub sync_b64: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ImportSummary {
    pub children: usize,
    pub doses: usize,
}

// ---------- Şifreleme ----------

fn check_password(pw: &str) -> AppResult<()> {
    let n = pw.chars().count();
    if !(PASSWORD_MIN..=PASSWORD_MAX).contains(&n) {
        return Err(AppError::backup(format!(
            "Parola {PASSWORD_MIN}-{PASSWORD_MAX} karakter olmalı."
        )));
    }
    Ok(())
}

fn derive_key(pw: &str, salt: &[u8], k: KdfParams) -> AppResult<Zeroizing<[u8; 32]>> {
    let params = Params::new(k.m_kib, k.t as u32, k.p as u32, Some(32)).map_err(AppError::internal)?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = Zeroizing::new([0u8; 32]);
    argon
        .hash_password_into(pw.as_bytes(), salt, &mut *key)
        .map_err(AppError::internal)?;
    Ok(key)
}

pub fn encrypt_with(plain: &[u8], pw: &str, k: KdfParams) -> AppResult<Vec<u8>> {
    check_password(pw)?;
    let mut salt = [0u8; SALT_LEN];
    let mut nonce = [0u8; NONCE_LEN];
    getrandom::fill(&mut salt).map_err(AppError::internal)?;
    getrandom::fill(&mut nonce).map_err(AppError::internal)?;
    let mut header = Vec::with_capacity(HEADER_LEN);
    header.extend_from_slice(MAGIC);
    header.push(ENC_VERSION);
    header.extend_from_slice(&k.m_kib.to_be_bytes());
    header.push(k.t);
    header.push(k.p);
    header.extend_from_slice(&salt);
    header.extend_from_slice(&nonce);
    let key = derive_key(pw, &salt, k)?;
    let cipher = XChaCha20Poly1305::new(Key::from_slice(&*key));
    let ct = cipher
        .encrypt(XNonce::from_slice(&nonce), Payload { msg: plain, aad: &header })
        .map_err(|_| AppError::internal("şifreleme başarısız"))?;
    header.extend_from_slice(&ct);
    Ok(header)
}

pub fn decrypt(data: &[u8], pw: &str) -> AppResult<Vec<u8>> {
    let corrupt = || AppError::backup("Yedek dosyası bozuk veya desteklenmeyen biçimde.");
    if data.len() < HEADER_LEN + 16 || &data[..4] != MAGIC {
        return Err(corrupt());
    }
    if data[4] != ENC_VERSION {
        return Err(AppError::backup("Bu yedek daha yeni bir uygulama sürümüyle oluşturulmuş."));
    }
    let m_kib = u32::from_be_bytes(data[5..9].try_into().map_err(|_| corrupt())?);
    let (t, p) = (data[9], data[10]);
    if !(8..=MAX_M_KIB).contains(&m_kib) || t == 0 || t > MAX_T || p == 0 || p > MAX_P {
        return Err(corrupt());
    }
    let salt = &data[11..11 + SALT_LEN];
    let nonce = &data[11 + SALT_LEN..HEADER_LEN];
    let key = derive_key(pw, salt, KdfParams { m_kib, t, p })?;
    let cipher = XChaCha20Poly1305::new(Key::from_slice(&*key));
    cipher
        .decrypt(
            XNonce::from_slice(nonce),
            Payload { msg: &data[HEADER_LEN..], aad: &data[..HEADER_LEN] },
        )
        .map_err(|_| AppError::backup("Parola yanlış ya da yedek dosyası bozulmuş."))
}

// ---------- Dışa aktarma ----------

fn opt_uid(u: &str) -> Option<String> {
    (!u.is_empty()).then(|| u.to_string())
}

pub fn build_backup(conn: &Connection, photos_dir: &Path) -> AppResult<BackupFile> {
    let children = store::list_children(conn)?
        .into_iter()
        .map(|c| BChild {
            id: c.id,
            name: c.name,
            birth_date: c.birth_date,
            gender: c.gender,
            color: c.color,
            photo_path: c.photo_path,
            doctor_id: c.doctor_id,
            created_at: c.created_at,
            uid: opt_uid(&c.uid),
            country: (c.country != crate::calendar::DEFAULT_COUNTRY).then_some(c.country),
        })
        .collect::<Vec<_>>();
    let contacts = store::list_contacts(conn)?
        .into_iter()
        .map(|k| BContact {
            id: k.id,
            name: k.name,
            role: k.role,
            phone: k.phone,
            email: k.email,
            note: k.note,
            created_at: k.created_at,
            uid: opt_uid(&k.uid),
        })
        .collect();
    let mut st = conn.prepare(
        "SELECT child_id,vaccine_code,custom_name,dose_label,due_date,status,done_date,place,lot_no,note,schedule_version,uid
         FROM doses ORDER BY child_id, due_date, id",
    )?;
    let doses = st
        .query_map([], |r| {
            Ok(BDose {
                child_id: r.get(0)?,
                vaccine_code: r.get(1)?,
                custom_name: r.get(2)?,
                dose_label: r.get(3)?,
                due_date: r.get(4)?,
                status: r.get(5)?,
                done_date: r.get(6)?,
                place: r.get(7)?,
                lot_no: r.get(8)?,
                note: r.get(9)?,
                schedule_version: r.get(10)?,
                uid: r.get(11)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    // doz id -> uid (tepki/fotoğraf bağlantıları uid ile taşınır)
    let dose_uid = |id: Option<i64>| -> AppResult<Option<String>> {
        match id {
            None => Ok(None),
            Some(i) => Ok(opt_uid(&store::get_dose(conn, i)?.uid)),
        }
    };
    let mut growth = vec![];
    let mut reactions = vec![];
    let mut photo_list = vec![];
    for c in &children {
        for g in store::list_growth(conn, c.id)? {
            growth.push(BGrowth {
                uid: opt_uid(&g.uid),
                child_id: g.child_id,
                measured_on: g.measured_on,
                weight_g: g.weight_g,
                length_mm: g.length_mm,
                head_mm: g.head_mm,
                note: g.note,
                created_at: g.created_at,
            });
        }
        for x in store::list_reactions(conn, c.id)? {
            reactions.push(BReaction {
                uid: opt_uid(&x.uid),
                child_id: x.child_id,
                dose_uid: dose_uid(x.dose_id)?,
                observed_on: x.observed_on,
                fever_c10: x.fever_c10,
                symptoms: x.symptoms,
                note: x.note,
                created_at: x.created_at,
            });
        }
        for p in store::list_photos(conn, c.id)? {
            // Dosyası kaybolmuş fotoğraf yedeğe alınamaz; atlanır.
            let (Ok(main), Ok(sync)) = (photos::read_file(photos_dir, &p.file_name), photos::read_file(photos_dir, &p.sync_file_name)) else {
                eprintln!("[asi-takvimi] yedekte atlanan fotoğraf: dosya yok");
                continue;
            };
            photo_list.push(BPhoto {
                uid: opt_uid(&p.uid),
                child_id: p.child_id,
                dose_uid: dose_uid(p.dose_id)?,
                kind: p.kind,
                taken_on: p.taken_on,
                sort_order: p.sort_order,
                note: p.note,
                sha256: p.sha256,
                created_at: p.created_at,
                main_b64: STANDARD.encode(main),
                sync_b64: STANDARD.encode(sync),
            });
        }
    }
    Ok(BackupFile {
        format: FORMAT.into(),
        version: FORMAT_VERSION,
        created_at: Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true),
        schedule_version: calendar::SCHEDULE_VERSION.into(),
        children,
        contacts,
        doses,
        settings: store::get_settings(conn)?,
        growth,
        reactions,
        photos: photo_list,
    })
}

/// Her zaman şifreli çıktı üretir; düz JSON dışa aktarma yoktur.
pub fn export(conn: &Connection, password: &str, kdf: KdfParams, photos_dir: &Path) -> AppResult<Vec<u8>> {
    let json = Zeroizing::new(serde_json::to_vec(&build_backup(conn, photos_dir)?).map_err(AppError::internal)?);
    if json.len() > MAX_BACKUP_BYTES {
        return Err(AppError::backup("Yedek (fotoğraflarla birlikte) çok büyük; bazı fotoğrafları silip tekrar deneyin."));
    }
    encrypt_with(&json, password, kdf)
}

// ---------- İçe aktarma ----------

pub fn parse_and_validate(data: &[u8], password: &str, today: chrono::NaiveDate) -> AppResult<BackupFile> {
    if data.is_empty() || data.len() > MAX_BACKUP_BYTES {
        return Err(AppError::backup("Yedek dosyası boş ya da çok büyük (en fazla 64 MB)."));
    }
    if !data.starts_with(MAGIC) {
        return Err(AppError::backup("Yalnızca şifreli Aşı Takvimi yedekleri açılabilir."));
    }
    if password.is_empty() {
        return Err(AppError::backup("Yedeği açmak için parolayı girin."));
    }
    let json = Zeroizing::new(decrypt(data, password)?);
    if json.len() > MAX_BACKUP_BYTES {
        return Err(AppError::backup("Yedek içeriği çok büyük."));
    }
    let bad = || AppError::backup("Yedek dosyası geçersiz veya bozuk.");
    let file: BackupFile = serde_json::from_slice(&json[..]).map_err(|_| bad())?;
    if file.format != FORMAT {
        return Err(bad());
    }
    if file.version > FORMAT_VERSION {
        return Err(AppError::backup("Bu yedek daha yeni bir uygulama sürümüyle oluşturulmuş."));
    }
    if file.version == 0
        || (file.version < 2 && (!file.contacts.is_empty() || file.children.iter().any(|c| c.doctor_id.is_some())))
        || (file.version < 3 && (!file.growth.is_empty() || !file.reactions.is_empty() || !file.photos.is_empty()))
        || file.contacts.len() > store::MAX_CONTACTS as usize
        || file.children.len() > MAX_CHILDREN || file.doses.len() > MAX_DOSES
        || file.growth.len() > MAX_ROWS || file.reactions.len() > MAX_ROWS || file.photos.len() > MAX_PHOTOS {
        return Err(bad());
    }
    validate_file(&file, today).map_err(|e| match e {
        AppError::Validation(_) => bad(),
        other => other,
    })?;
    Ok(file)
}

fn contact_input(k: &BContact) -> store::ContactInput {
    store::ContactInput {
        name: k.name.clone(),
        role: k.role.clone(),
        phone: k.phone.clone(),
        email: k.email.clone(),
        note: k.note.clone(),
    }
}

/// `uid` verilmişse geçerli ve tabloda benzersiz olmalı.
fn check_uid(u: &Option<String>, seen: &mut std::collections::HashSet<String>) -> AppResult<()> {
    if let Some(u) = u {
        if !crate::db::is_valid_uid(u) || !seen.insert(u.clone()) {
            return Err(AppError::validation("geçersiz ya da yinelenen uid"));
        }
    }
    Ok(())
}

fn decode_photo(p: &BPhoto) -> AppResult<(Vec<u8>, Vec<u8>)> {
    let bad = || AppError::validation("geçersiz fotoğraf");
    let main = STANDARD.decode(&p.main_b64).map_err(|_| bad())?;
    let sync = STANDARD.decode(&p.sync_b64).map_err(|_| bad())?;
    v::jpeg_bytes(&main, v::PHOTO_MAIN_MAX, "Fotoğraf")?;
    v::jpeg_bytes(&sync, v::PHOTO_SYNC_MAX, "Fotoğraf")?;
    if photos::sha256_hex(&main) != p.sha256 {
        return Err(bad());
    }
    Ok((main, sync))
}

fn validate_file(f: &BackupFile, today: chrono::NaiveDate) -> AppResult<()> {
    let mut ids = std::collections::HashSet::new();
    let mut births = HashMap::new();
    let mut uids = std::collections::HashSet::new();
    for c in &f.children {
        if !ids.insert(c.id) {
            return Err(AppError::validation("yinelenen id"));
        }
        v::required_text(&c.name, "İsim", v::NAME_MAX)?;
        births.insert(c.id, v::birth_date(&c.birth_date, today)?);
        v::gender(&c.gender)?;
        v::color(c.color)?;
        v::country(c.country.as_deref())?;
        v::required_text(&c.created_at, "created_at", 40)?;
        check_uid(&c.uid, &mut uids)?;
    }
    let mut contact_ids = std::collections::HashSet::new();
    let mut contact_uids = std::collections::HashSet::new();
    for k in &f.contacts {
        if !contact_ids.insert(k.id) {
            return Err(AppError::validation("yinelenen kişi id"));
        }
        store::clean_contact(&contact_input(k))?;
        v::required_text(&k.created_at, "created_at", 40)?;
        check_uid(&k.uid, &mut contact_uids)?;
    }
    for c in &f.children {
        if c.doctor_id.is_some_and(|d| !contact_ids.contains(&d)) {
            return Err(AppError::validation("bilinmeyen doktor"));
        }
    }
    let mut seen_catalog = std::collections::HashSet::new();
    let mut dose_uids = std::collections::HashSet::new();
    // doz uid -> çocuk
    let mut dose_owner: HashMap<&str, i64> = HashMap::new();
    for d in &f.doses {
        if !ids.contains(&d.child_id) {
            return Err(AppError::validation("bilinmeyen çocuk"));
        }
        v::status(&d.status)?;
        v::parse_date(&d.due_date, "Vade")?;
        v::required_text(&d.dose_label, "Doz", v::LABEL_MAX)?;
        v::required_text(&d.schedule_version, "Sürüm", 20)?;
        v::optional_text(&d.place, "Yer", v::PLACE_MAX, false)?;
        v::optional_text(&d.lot_no, "Lot", v::LOT_MAX, false)?;
        v::optional_text(&d.note, "Not", v::NOTE_MAX, true)?;
        check_uid(&d.uid, &mut dose_uids)?;
        if let Some(u) = &d.uid {
            dose_owner.insert(u, d.child_id);
        }
        if d.status == "done" {
            let s = d.done_date.as_deref().ok_or_else(|| AppError::validation("done_date eksik"))?;
            v::parse_date(s, "Yapılma")?;
        }
        if d.vaccine_code == CUSTOM_CODE {
            let n = d.custom_name.as_deref().ok_or_else(|| AppError::validation("ad eksik"))?;
            v::required_text(n, "Aşı adı", v::NAME_MAX)?;
        } else {
            if d.custom_name.is_some() || !calendar::catalog().asilar.iter().any(|a| a.kod == d.vaccine_code) {
                return Err(AppError::validation("bilinmeyen aşı"));
            }
            if !seen_catalog.insert((d.child_id, d.vaccine_code.clone(), d.dose_label.clone())) {
                return Err(AppError::validation("yinelenen doz"));
            }
        }
    }
    let dose_ref_ok = |child: i64, du: &Option<String>| match du {
        None => true,
        Some(u) => dose_owner.get(u.as_str()) == Some(&child),
    };
    let mut growth_uids = std::collections::HashSet::new();
    for g in &f.growth {
        let birth = *births.get(&g.child_id).ok_or_else(|| AppError::validation("bilinmeyen çocuk"))?;
        store::clean_growth(
            &store::GrowthInput { measured_on: g.measured_on.clone(), weight_g: g.weight_g, length_mm: g.length_mm, head_mm: g.head_mm, note: g.note.clone() },
            birth,
            today,
        )?;
        v::required_text(&g.created_at, "created_at", 40)?;
        check_uid(&g.uid, &mut growth_uids)?;
    }
    let mut reaction_uids = std::collections::HashSet::new();
    for x in &f.reactions {
        let birth = *births.get(&x.child_id).ok_or_else(|| AppError::validation("bilinmeyen çocuk"))?;
        store::clean_reaction(
            &store::ReactionInput { dose_id: None, observed_on: x.observed_on.clone(), fever_c10: x.fever_c10, symptoms: x.symptoms.clone(), note: x.note.clone() },
            birth,
            today,
        )?;
        if !dose_ref_ok(x.child_id, &x.dose_uid) {
            return Err(AppError::validation("bilinmeyen doz"));
        }
        v::required_text(&x.created_at, "created_at", 40)?;
        check_uid(&x.uid, &mut reaction_uids)?;
    }
    let mut photo_uids = std::collections::HashSet::new();
    let mut profiles = std::collections::HashSet::new();
    let mut per_child: HashMap<i64, i64> = HashMap::new();
    for p in &f.photos {
        let birth = *births.get(&p.child_id).ok_or_else(|| AppError::validation("bilinmeyen çocuk"))?;
        let kind = v::photo_kind(&p.kind)?;
        v::date_in_life(&p.taken_on, "Çekim tarihi", birth, today)?;
        v::optional_text(&p.note, "Not", v::NOTE_MAX, true)?;
        if !(0..=100_000).contains(&p.sort_order) {
            return Err(AppError::validation("geçersiz sıra"));
        }
        if !dose_ref_ok(p.child_id, &p.dose_uid)
            || (kind == "etiket" && p.dose_uid.is_none())
            || (kind == "profil" && (p.dose_uid.is_some() || !profiles.insert(p.child_id)))
        {
            return Err(AppError::validation("geçersiz fotoğraf bağlantısı"));
        }
        let n = per_child.entry(p.child_id).or_insert(0);
        *n += 1;
        if *n > store::MAX_PHOTOS_PER_CHILD {
            return Err(AppError::validation("çok fazla fotoğraf"));
        }
        v::required_text(&p.created_at, "created_at", 40)?;
        check_uid(&p.uid, &mut photo_uids)?;
        decode_photo(p)?;
    }
    for (k, val) in &f.settings {
        store::validate_setting(k, val)?;
    }
    Ok(())
}

/// Doğrulanmış yedeği tek transaction'da mevcut verinin yerine yazar. Fotoğraf dosyaları önce
/// `photos_dir` altına yeni adlarla yazılır; hata olursa silinir. Eski (artık kaydı olmayan)
/// dosyaları çağıran temizler (`photos::sweep_orphans`).
pub fn apply(conn: &mut Connection, f: &BackupFile, photos_dir: &Path) -> AppResult<ImportSummary> {
    let fail = |e: &dyn std::fmt::Display| {
        eprintln!("[asi-takvimi] yedek yazılamadı: {e}");
        AppError::backup("Yedek dosyasındaki veriler geçersiz; hiçbir şey değiştirilmedi.")
    };
    // 1) fotoğraf dosyaları
    let mut written: Vec<String> = vec![];
    let mut names: Vec<(String, String)> = vec![];
    type Written = (Vec<String>, Vec<(String, String)>);
    let write_all = || -> AppResult<Written> {
        let mut written = vec![];
        let mut names = vec![];
        let res: AppResult<()> = (|| {
            for p in &f.photos {
                let (main, sync) = decode_photo(p)?;
                let m = photos::write_new(photos_dir, &main)?;
                written.push(m.clone());
                let s = photos::write_new(photos_dir, &sync)?;
                written.push(s.clone());
                names.push((m, s));
            }
            Ok(())
        })();
        match res {
            Ok(()) => Ok((written, names)),
            Err(e) => {
                photos::remove_files(photos_dir, &written);
                Err(e)
            }
        }
    };
    if !f.photos.is_empty() {
        (written, names) = write_all().map_err(|e| fail(&e))?;
    }
    let result = crate::sync::suppressed(|| -> AppResult<ImportSummary> {
        let tx = conn.transaction()?;
        tx.execute("DELETE FROM doses", [])?;
        tx.execute("DELETE FROM children", [])?;
        tx.execute("DELETE FROM contacts", [])?;
        tx.execute("DELETE FROM settings", [])?;
        let mut kmap: HashMap<i64, i64> = HashMap::new();
        for k in &f.contacts {
            let c = store::clean_contact(&contact_input(k))?;
            kmap.insert(k.id, store::insert_contact_row(&tx, &c, &k.created_at, k.uid.as_deref())?);
        }
        let mut map: HashMap<i64, i64> = HashMap::new();
        for c in &f.children {
            let clean = store::CleanChild {
                name: c.name.trim().to_string(),
                birth: v::parse_date(&c.birth_date, "Doğum tarihi")?,
                gender: c.gender.clone(),
                color: c.color,
                // Yedekteki fotoğraf yolu başka cihaza ait ve güvenilmez: her zaman NULL.
                photo: None,
                country: v::country(c.country.as_deref())?,
            };
            let doc = c.doctor_id.and_then(|d| kmap.get(&d).copied());
            map.insert(c.id, store::insert_child_row(&tx, &clean, &c.created_at, doc, c.uid.as_deref())?);
        }
        let mut dmap: HashMap<&str, i64> = HashMap::new();
        for d in &f.doses {
            let done_date = if d.status == "done" { d.done_date.as_deref() } else { None };
            let id = store::insert_dose_row(
                &tx,
                map[&d.child_id],
                &store::NewDose {
                    code: &d.vaccine_code,
                    custom_name: d.custom_name.as_deref(),
                    label: &d.dose_label,
                    due: &d.due_date,
                    status: &d.status,
                    done_date,
                    place: d.place.as_deref(),
                    lot_no: d.lot_no.as_deref(),
                    note: d.note.as_deref(),
                    schedule_version: &d.schedule_version,
                    uid: d.uid.as_deref(),
                },
            )?;
            if let Some(u) = &d.uid {
                dmap.insert(u, id);
            }
        }
        let dose_id = |du: &Option<String>| du.as_deref().and_then(|u| dmap.get(u).copied());
        for g in &f.growth {
            let c = store::CleanGrowth {
                measured_on: g.measured_on.clone(),
                weight_g: g.weight_g,
                length_mm: g.length_mm,
                head_mm: g.head_mm,
                note: v::optional_text(&g.note, "Not", v::NOTE_MAX, true)?,
            };
            store::insert_growth_row(&tx, map[&g.child_id], &c, &g.created_at, g.uid.as_deref())?;
        }
        for x in &f.reactions {
            let c = store::CleanReaction {
                dose_id: dose_id(&x.dose_uid),
                observed_on: x.observed_on.clone(),
                fever_c10: x.fever_c10,
                symptoms: v::symptoms(&x.symptoms)?,
                note: v::optional_text(&x.note, "Not", v::NOTE_MAX, true)?,
            };
            store::insert_reaction_row(&tx, map[&x.child_id], &c, &x.created_at, x.uid.as_deref())?;
        }
        for (p, (main, sync)) in f.photos.iter().zip(&names) {
            let c = store::CleanPhoto {
                dose_id: dose_id(&p.dose_uid),
                kind: v::photo_kind(&p.kind)?,
                taken_on: p.taken_on.clone(),
                sort_order: p.sort_order,
                note: v::optional_text(&p.note, "Not", v::NOTE_MAX, true)?,
            };
            let files = store::PhotoFiles { sha256: p.sha256.clone(), file_name: main.clone(), sync_file_name: sync.clone() };
            store::insert_photo_row(&tx, map[&p.child_id], &c, &files, &p.created_at, p.uid.as_deref())?;
        }
        for (k, val) in &f.settings {
            tx.execute("INSERT INTO settings(key,value) VALUES(?1,?2)", rusqlite::params![k, val])?;
        }
        // Yedek biçiminde `updated_at` yok: satırlar oluşturulma zamanını taşır (çok eski), "şimdi" değil.
        // Böylece aileye bağlıyken eski bir yedeği geri yüklemek eşin daha yeni kayıtlarını ezmez.
        for t in ["children", "contacts", "growth", "reactions", "photos"] {
            tx.execute(&format!("UPDATE {t} SET updated_at=created_at"), [])?;
        }
        tx.execute("UPDATE doses SET updated_at=(SELECT created_at FROM children WHERE children.id=doses.child_id)", [])?;
        // Aileye bağlıysa eşitleme günlüğü geri yüklenen veriden yeniden kurulur.
        crate::sync::after_restore(&tx)?;
        tx.commit()?;
        Ok(ImportSummary { children: f.children.len(), doses: f.doses.len() })
    });
    match result {
        Ok(s) => Ok(s),
        Err(e) => {
            photos::remove_files(photos_dir, &written);
            Err(fail(&e))
        }
    }
}

pub fn import(
    conn: &mut Connection,
    data: &[u8],
    password: &str,
    today: chrono::NaiveDate,
    photos_dir: &Path,
) -> AppResult<ImportSummary> {
    let file = parse_and_validate(data, password, today)?;
    apply(conn, &file, photos_dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_memory;
    use crate::store::{add_child, list_children, list_doses, set_setting, ChildInput};
    use crate::photos;
    use chrono::NaiveDate;

    const FAST: KdfParams = KdfParams { m_kib: 64, t: 1, p: 1 };

    fn pd() -> std::path::PathBuf {
        std::env::temp_dir().join(format!("asi-backup-test-{}", std::process::id()))
    }
    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 6, 1).unwrap()
    }
    fn seeded() -> Connection {
        let mut c = open_memory();
        let i = ChildInput { name: "Defne".into(), birth_date: "2025-06-15".into(), gender: Some("k".into()), color: 2, photo_path: None, country: None };
        add_child(&mut c, &i, true, today()).unwrap();
        set_setting(&c, "theme", "dark").unwrap();
        c
    }

    #[test]
    fn encrypt_roundtrip_and_wrong_password() {
        let ct = encrypt_with(b"merhaba", "dogru-parola", FAST).unwrap();
        assert_eq!(&ct[..4], b"ASIB");
        assert_eq!(decrypt(&ct, "dogru-parola").unwrap(), b"merhaba");
        assert!(decrypt(&ct, "yanlis-parola").is_err());
        // rastgele salt/nonce: aynı girdi farklı çıktı
        assert_ne!(ct, encrypt_with(b"merhaba", "dogru-parola", FAST).unwrap());
        // kurcalama
        let mut t = ct.clone();
        let n = t.len();
        t[n - 1] ^= 1;
        assert!(decrypt(&t, "dogru-parola").is_err());
        let mut h = ct.clone();
        h[9] = 2; // t_cost başlıkta değişti -> AAD/anahtar uyuşmaz
        assert!(decrypt(&h, "dogru-parola").is_err());
        assert!(encrypt_with(b"x", "kisa", FAST).is_err());
    }

    #[test]
    fn rejects_abusive_kdf_params() {
        let mut ct = encrypt_with(b"x", "dogru-parola", FAST).unwrap();
        ct[5..9].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(decrypt(&ct, "dogru-parola").is_err());
    }

    #[test]
    fn export_import_roundtrip() {
        let src = seeded();
        let bytes = export(&src, "guclu-parola", FAST, &pd()).unwrap();
        assert_eq!(&bytes[..4], b"ASIB");
        let mut dst = open_memory();
        let i = ChildInput { name: "Eski".into(), birth_date: "2020-01-01".into(), gender: Some("e".into()), color: 0, photo_path: None, country: None };
        add_child(&mut dst, &i, false, today()).unwrap();
        let s = import(&mut dst, &bytes, "guclu-parola", today(), &pd()).unwrap();
        assert_eq!(s, ImportSummary { children: 1, doses: 20 });
        let ch = list_children(&dst).unwrap();
        assert_eq!(ch.len(), 1);
        assert_eq!(ch[0].name, "Defne");
        let doses = list_doses(&dst, ch[0].id).unwrap();
        assert_eq!(doses.len(), 20);
        assert!(doses.iter().any(|d| d.status == "done"));
        assert_eq!(store::get_settings(&dst).unwrap()["theme"], "dark");
    }

    #[test]
    fn contacts_roundtrip_in_backup() {
        let mut src = seeded();
        let k = store::add_contact(
            &mut src,
            &store::ContactInput {
                name: "Dr. Ayşe".into(),
                role: "aile_hekimi".into(),
                phone: Some("0532 123 45 67".into()),
                email: Some("ayse@hastane.com".into()),
                note: Some("Pzt-Cuma".into()),
            },
        )
        .unwrap();
        let cid = list_children(&src).unwrap()[0].id;
        store::set_child_doctor(&src, cid, Some(k.id)).unwrap();
        let bytes = export(&src, "guclu-parola", FAST, &pd()).unwrap();
        let mut dst = open_memory();
        // hedefte farklı id'li eski kişi olsun: id eşlemesi sınanır
        store::add_contact(&mut dst, &store::ContactInput { name: "Eski".into(), role: "diger".into(), phone: None, email: None, note: None }).unwrap();
        import(&mut dst, &bytes, "guclu-parola", today(), &pd()).unwrap();
        let ks = store::list_contacts(&dst).unwrap();
        assert_eq!(ks.len(), 1);
        assert_eq!(ks[0].phone.as_deref(), Some("+905321234567"));
        assert_eq!(list_children(&dst).unwrap()[0].doctor_id, Some(ks[0].id));
    }

    #[test]
    fn invalid_contacts_rejected() {
        let mut src = seeded();
        let pw = "guclu-parola";
        let enc = |f: &BackupFile| encrypt_with(&serde_json::to_vec(f).unwrap(), pw, FAST).unwrap();
        let mk = |phone: &str| BContact { id: 1, name: "X".into(), role: "diger".into(), phone: Some(phone.into()), email: None, note: None, created_at: "x".into(), uid: None };
        let mut f = build_backup(&src, &pd()).unwrap();
        f.contacts.push(mk("123"));
        assert!(import(&mut src, &enc(&f), pw, today(), &pd()).is_err());
        let mut f = build_backup(&src, &pd()).unwrap();
        f.children[0].doctor_id = Some(77); // olmayan kişi
        assert!(import(&mut src, &enc(&f), pw, today(), &pd()).is_err());
        let mut f = build_backup(&src, &pd()).unwrap();
        f.contacts.push(mk("+905321234567"));
        f.contacts.push(mk("+905321234567")); // yinelenen id
        assert!(import(&mut src, &enc(&f), pw, today(), &pd()).is_err());
        let mut f = build_backup(&src, &pd()).unwrap();
        f.contacts.push(mk("+905321234567"));
        f.contacts[0].role = "root".into();
        assert!(import(&mut src, &enc(&f), pw, today(), &pd()).is_err());
        // v1 yedekte kişi olamaz
        let mut f = build_backup(&src, &pd()).unwrap();
        f.version = 1;
        f.contacts.push(mk("+905321234567"));
        assert!(import(&mut src, &enc(&f), pw, today(), &pd()).is_err());
    }

    #[test]
    fn v1_backup_still_imports() {
        // v1 biçimi: "contacts" ve "doctor_id" alanları hiç yok.
        let src = seeded();
        let mut json = serde_json::to_value(build_backup(&src, &pd()).unwrap()).unwrap();
        json["version"] = 1.into();
        json.as_object_mut().unwrap().remove("contacts");
        for c in json["children"].as_array_mut().unwrap() {
            c.as_object_mut().unwrap().remove("doctor_id");
        }
        assert!(json.get("contacts").is_none());
        let bytes = encrypt_with(&serde_json::to_vec(&json).unwrap(), "guclu-parola", FAST).unwrap();
        let mut dst = open_memory();
        let s = import(&mut dst, &bytes, "guclu-parola", today(), &pd()).unwrap();
        assert_eq!(s, ImportSummary { children: 1, doses: 20 });
        assert!(store::list_contacts(&dst).unwrap().is_empty());
        assert_eq!(list_children(&dst).unwrap()[0].doctor_id, None);
    }

    #[test]
    fn export_requires_password() {
        assert!(export(&seeded(), "", FAST, &pd()).is_err());
        assert!(export(&seeded(), "kisa", FAST, &pd()).is_err());
    }

    #[test]
    fn plain_json_is_rejected() {
        let mut dst = open_memory();
        let plain = serde_json::to_vec(&build_backup(&seeded(), &pd()).unwrap()).unwrap();
        let e = import(&mut dst, &plain, "guclu-parola", today(), &pd()).unwrap_err();
        assert_eq!(e.to_string(), "Yalnızca şifreli Aşı Takvimi yedekleri açılabilir.");
        assert!(list_children(&dst).unwrap().is_empty());
    }

    #[test]
    fn import_nulls_photo_path() {
        let src = seeded();
        src.execute("UPDATE children SET photo_path='foto.jpg'", []).unwrap();
        let bytes = export(&src, "guclu-parola", FAST, &pd()).unwrap();
        let mut dst = open_memory();
        import(&mut dst, &bytes, "guclu-parola", today(), &pd()).unwrap();
        assert!(list_children(&dst).unwrap()[0].photo_path.is_none());
    }

    #[test]
    fn encrypted_needs_correct_password() {
        let bytes = export(&seeded(), "guclu-parola", FAST, &pd()).unwrap();
        let mut dst = open_memory();
        assert!(import(&mut dst, &bytes, "", today(), &pd()).is_err());
        assert!(import(&mut dst, &bytes, "yanlis-parola", today(), &pd()).is_err());
    }

    #[test]
    fn invalid_files_leave_data_untouched() {
        let mut dst = seeded();
        let before = list_children(&dst).unwrap();
        let pw = "guclu-parola";
        let enc = |f: &BackupFile| encrypt_with(&serde_json::to_vec(f).unwrap(), pw, FAST).unwrap();
        assert!(import(&mut dst, b"", pw, today(), &pd()).is_err());
        assert!(import(&mut dst, b"{}", pw, today(), &pd()).is_err());
        assert!(import(&mut dst, &vec![b'a'; MAX_BACKUP_BYTES + 1], pw, today(), &pd()).is_err());
        // geçersiz içerik: kötü status
        let mut f = build_backup(&dst, &pd()).unwrap();
        f.doses[0].status = "hack".into();
        assert!(import(&mut dst, &enc(&f), pw, today(), &pd()).is_err());
        // gelecek sürüm
        let mut f = build_backup(&dst, &pd()).unwrap();
        f.version = 99;
        assert!(import(&mut dst, &enc(&f), pw, today(), &pd()).is_err());
        // olmayan çocuğa doz
        let mut f = build_backup(&dst, &pd()).unwrap();
        f.doses[0].child_id = 12345;
        assert!(import(&mut dst, &enc(&f), pw, today(), &pd()).is_err());
        assert_eq!(list_children(&dst).unwrap(), before);
    }

    fn jpeg(n: u8) -> Vec<u8> {
        vec![0xFF, 0xD8, 0xFF, 0xE0, n, n, n, 0xFF, 0xD9]
    }

    /// Büyüme + tepki + fotoğraflı (profil + doza bağlı etiket) kaynak veritabanı.
    fn rich(dir: &Path) -> Connection {
        let mut c = seeded();
        let cid = list_children(&c).unwrap()[0].id;
        let dose = list_doses(&c, cid).unwrap()[0].clone();
        store::add_growth(&mut c, cid, &store::GrowthInput { measured_on: "2025-09-15".into(), weight_g: Some(6500), length_mm: Some(620), head_mm: None, note: Some("kontrol".into()) }, today()).unwrap();
        store::add_reaction(&mut c, cid, &store::ReactionInput { dose_id: Some(dose.id), observed_on: "2025-08-20".into(), fever_c10: Some(380), symptoms: vec!["ates".into()], note: None }, today()).unwrap();
        for (kind, dose_id, n) in [("profil", None, 1u8), ("etiket", Some(dose.id), 2)] {
            let (main, sync) = (jpeg(n), jpeg(n + 10));
            let files = store::PhotoFiles {
                sha256: photos::sha256_hex(&main),
                file_name: photos::write_new(dir, &main).unwrap(),
                sync_file_name: photos::write_new(dir, &sync).unwrap(),
            };
            store::add_photo(&mut c, cid, kind, dose_id, None, &files, today()).unwrap();
        }
        c
    }

    #[test]
    fn growth_reactions_photos_roundtrip() {
        let src_dir = std::env::temp_dir().join(format!("asi-bk-src-{}", std::process::id()));
        let dst_dir = std::env::temp_dir().join(format!("asi-bk-dst-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&src_dir);
        let _ = std::fs::remove_dir_all(&dst_dir);
        let src = rich(&src_dir);
        let bytes = export(&src, "guclu-parola", FAST, &src_dir).unwrap();
        let mut dst = open_memory();
        import(&mut dst, &bytes, "guclu-parola", today(), &dst_dir).unwrap();
        let cid = list_children(&dst).unwrap()[0].id;
        // uid korunur
        assert_eq!(list_children(&dst).unwrap()[0].uid, list_children(&src).unwrap()[0].uid);
        let g = store::list_growth(&dst, cid).unwrap();
        assert_eq!((g.len(), g[0].weight_g, g[0].note.as_deref()), (1, Some(6500), Some("kontrol")));
        let r = store::list_reactions(&dst, cid).unwrap();
        assert_eq!((r[0].fever_c10, r[0].symptoms.clone()), (Some(380), vec!["ates".to_string()]));
        // tepki, yeni veritabanındaki ilk doza bağlı kalır
        assert_eq!(r[0].dose_id, Some(list_doses(&dst, cid).unwrap().iter().find(|d| d.uid == list_doses(&src, 1).unwrap()[0].uid).unwrap().id));
        let ph = store::list_photos(&dst, cid).unwrap();
        assert_eq!(ph.len(), 2);
        let et = ph.iter().find(|p| p.kind == "etiket").unwrap();
        assert_eq!(et.dose_id, r[0].dose_id);
        assert_eq!(photos::read_file(&dst_dir, &et.file_name).unwrap(), jpeg(2));
        assert_eq!(photos::read_file(&dst_dir, &et.sync_file_name).unwrap(), jpeg(12));
        assert_eq!(et.sha256, photos::sha256_hex(&jpeg(2)));
        // bozuk sha256 reddedilir ve hiçbir şey değişmez
        let mut f = build_backup(&src, &src_dir).unwrap();
        f.photos[0].sha256 = "0".repeat(64);
        let enc = encrypt_with(&serde_json::to_vec(&f).unwrap(), "guclu-parola", FAST).unwrap();
        let before = std::fs::read_dir(&dst_dir).unwrap().count();
        assert!(import(&mut dst, &enc, "guclu-parola", today(), &dst_dir).is_err());
        assert_eq!(std::fs::read_dir(&dst_dir).unwrap().count(), before);
        assert_eq!(store::list_photos(&dst, cid).unwrap().len(), 2);
        // PNG içerik, etiket + doz yok, ikinci profil: reddedilir
        let mut f = build_backup(&src, &src_dir).unwrap();
        f.photos[0].main_b64 = STANDARD.encode([0x89, b'P', b'N', b'G', 1, 2]);
        assert!(parse_and_validate(&encrypt_with(&serde_json::to_vec(&f).unwrap(), "guclu-parola", FAST).unwrap(), "guclu-parola", today()).is_err());
        let mut f = build_backup(&src, &src_dir).unwrap();
        for p in f.photos.iter_mut().filter(|p| p.kind == "etiket") {
            p.dose_uid = None;
        }
        assert!(parse_and_validate(&encrypt_with(&serde_json::to_vec(&f).unwrap(), "guclu-parola", FAST).unwrap(), "guclu-parola", today()).is_err());
        let mut f = build_backup(&src, &src_dir).unwrap();
        f.photos[1].kind = "profil".into();
        f.photos[1].dose_uid = None;
        assert!(parse_and_validate(&encrypt_with(&serde_json::to_vec(&f).unwrap(), "guclu-parola", FAST).unwrap(), "guclu-parola", today()).is_err());
        // yinelenen uid
        let mut f = build_backup(&src, &src_dir).unwrap();
        f.photos[1].uid = f.photos[0].uid.clone();
        assert!(parse_and_validate(&encrypt_with(&serde_json::to_vec(&f).unwrap(), "guclu-parola", FAST).unwrap(), "guclu-parola", today()).is_err());
        let _ = std::fs::remove_dir_all(&src_dir);
        let _ = std::fs::remove_dir_all(&dst_dir);
    }

    #[test]
    fn v2_backup_still_imports() {
        // v2 biçimi: uid, growth, reactions, photos alanları yok.
        let src = seeded();
        let mut json = serde_json::to_value(build_backup(&src, &pd()).unwrap()).unwrap();
        json["version"] = 2.into();
        let o = json.as_object_mut().unwrap();
        for k in ["growth", "reactions", "photos"] {
            o.remove(k);
        }
        for k in ["children", "contacts", "doses"] {
            for r in json[k].as_array_mut().unwrap() {
                r.as_object_mut().unwrap().remove("uid");
            }
        }
        let bytes = encrypt_with(&serde_json::to_vec(&json).unwrap(), "guclu-parola", FAST).unwrap();
        let mut dst = open_memory();
        let s = import(&mut dst, &bytes, "guclu-parola", today(), &pd()).unwrap();
        assert_eq!(s, ImportSummary { children: 1, doses: 20 });
        // eksik uid yeniden üretilir
        assert!(list_children(&dst).unwrap().iter().all(|c| crate::db::is_valid_uid(&c.uid)));
        assert!(list_doses(&dst, 1).unwrap().iter().all(|d| crate::db::is_valid_uid(&d.uid)));
        // v2 yedekte fotoğraf olamaz
        let mut json = serde_json::to_value(build_backup(&src, &pd()).unwrap()).unwrap();
        json["version"] = 2.into();
        json["growth"] = serde_json::json!([{"child_id":1,"measured_on":"2025-09-15","weight_g":6500,"length_mm":null,"head_mm":null,"note":null,"created_at":"x"}]);
        let bytes = encrypt_with(&serde_json::to_vec(&json).unwrap(), "guclu-parola", FAST).unwrap();
        assert!(import(&mut dst, &bytes, "guclu-parola", today(), &pd()).is_err());
    }
}
