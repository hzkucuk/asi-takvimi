//! Yedekleme: JSON (sürüm alanlı) + ZORUNLU parola ile şifreleme
//! (Argon2id -> XChaCha20-Poly1305). İçe aktarma doğrulanır ve tek transaction'da uygulanır.
//!
//! Şifreli dosya düzeni (baytlar):
//! `"ASIB"(4) | sürüm u8 | m_cost_kib u32 BE | t_cost u8 | parallelism u8 | salt(16) | nonce(24) | şifreli metin+tag`
//! Başlığın tamamı AEAD "associated data" olarak doğrulanır (parametre kurcalama sezilir).

use crate::calendar::{self, CUSTOM_CODE};
use crate::error::{AppError, AppResult};
use crate::store;
use crate::validate as v;
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use chrono::{SecondsFormat, Utc};
use zeroize::Zeroizing;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

pub const MAX_BACKUP_BYTES: usize = 10 * 1024 * 1024;
const FORMAT: &str = "asi-takvimi-backup";
/// Sürüm 2: `contacts` ve `children[].doctor_id` eklendi. Sürüm 1 yedekleri okunmaya devam eder.
const FORMAT_VERSION: u32 = 2;
const MAGIC: &[u8; 4] = b"ASIB";
const ENC_VERSION: u8 = 1;
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 24;
const HEADER_LEN: usize = 4 + 1 + 4 + 1 + 1 + SALT_LEN + NONCE_LEN;
const MAX_CHILDREN: usize = 50;
const MAX_DOSES: usize = 20_000;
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

pub fn build_backup(conn: &Connection) -> AppResult<BackupFile> {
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
        })
        .collect();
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
        })
        .collect();
    let mut st = conn.prepare(
        "SELECT child_id,vaccine_code,custom_name,dose_label,due_date,status,done_date,place,lot_no,note,schedule_version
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
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(BackupFile {
        format: FORMAT.into(),
        version: FORMAT_VERSION,
        created_at: Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true),
        schedule_version: calendar::SCHEDULE_VERSION.into(),
        children,
        contacts,
        doses,
        settings: store::get_settings(conn)?,
    })
}

/// Her zaman şifreli çıktı üretir; düz JSON dışa aktarma yoktur.
pub fn export(conn: &Connection, password: &str, kdf: KdfParams) -> AppResult<Vec<u8>> {
    let json = Zeroizing::new(serde_json::to_vec(&build_backup(conn)?).map_err(AppError::internal)?);
    encrypt_with(&json, password, kdf)
}

// ---------- İçe aktarma ----------

pub fn parse_and_validate(data: &[u8], password: &str, today: chrono::NaiveDate) -> AppResult<BackupFile> {
    if data.is_empty() || data.len() > MAX_BACKUP_BYTES {
        return Err(AppError::backup("Yedek dosyası boş ya da çok büyük (en fazla 10 MB)."));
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
        || file.contacts.len() > store::MAX_CONTACTS as usize
        || file.children.len() > MAX_CHILDREN || file.doses.len() > MAX_DOSES {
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

fn validate_file(f: &BackupFile, today: chrono::NaiveDate) -> AppResult<()> {
    let mut ids = std::collections::HashSet::new();
    for c in &f.children {
        if !ids.insert(c.id) {
            return Err(AppError::validation("yinelenen id"));
        }
        v::required_text(&c.name, "İsim", v::NAME_MAX)?;
        v::birth_date(&c.birth_date, today)?;
        v::gender(&c.gender)?;
        v::color(c.color)?;
        v::required_text(&c.created_at, "created_at", 40)?;
    }
    let mut contact_ids = std::collections::HashSet::new();
    for k in &f.contacts {
        if !contact_ids.insert(k.id) {
            return Err(AppError::validation("yinelenen kişi id"));
        }
        store::clean_contact(&contact_input(k))?;
        v::required_text(&k.created_at, "created_at", 40)?;
    }
    for c in &f.children {
        if c.doctor_id.is_some_and(|d| !contact_ids.contains(&d)) {
            return Err(AppError::validation("bilinmeyen doktor"));
        }
    }
    let mut seen_catalog = std::collections::HashSet::new();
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
    for (k, val) in &f.settings {
        store::validate_setting(k, val)?;
    }
    Ok(())
}

/// Doğrulanmış yedeği tek transaction'da mevcut verinin yerine yazar.
pub fn apply(conn: &mut Connection, f: &BackupFile) -> AppResult<ImportSummary> {
    let fail = |e: rusqlite::Error| {
        eprintln!("[asi-takvimi] yedek yazılamadı: {e}");
        AppError::backup("Yedek dosyasındaki veriler geçersiz; hiçbir şey değiştirilmedi.")
    };
    let tx = conn.transaction().map_err(fail)?;
    tx.execute("DELETE FROM doses", []).map_err(fail)?;
    tx.execute("DELETE FROM children", []).map_err(fail)?;
    tx.execute("DELETE FROM contacts", []).map_err(fail)?;
    tx.execute("DELETE FROM settings", []).map_err(fail)?;
    let mut kmap: HashMap<i64, i64> = HashMap::new();
    for k in &f.contacts {
        let c = store::clean_contact(&contact_input(k)).map_err(|_| fail(rusqlite::Error::InvalidQuery))?;
        tx.execute(
            "INSERT INTO contacts (name,role,phone,email,note,created_at) VALUES (?1,?2,?3,?4,?5,?6)",
            params![c.name, c.role, c.phone, c.email, c.note, k.created_at],
        )
        .map_err(fail)?;
        kmap.insert(k.id, tx.last_insert_rowid());
    }
    let mut map: HashMap<i64, i64> = HashMap::new();
    for c in &f.children {
        tx.execute(
            "INSERT INTO children (name,birth_date,gender,color,photo_path,created_at,doctor_id) VALUES (?1,?2,?3,?4,?5,?6,?7)",
            // Yedekteki fotoğraf yolu başka cihaza ait ve güvenilmez: her zaman NULL.
            params![
                c.name.trim(), c.birth_date, c.gender, c.color, Option::<String>::None, c.created_at,
                c.doctor_id.and_then(|d| kmap.get(&d).copied())
            ],
        )
        .map_err(fail)?;
        map.insert(c.id, tx.last_insert_rowid());
    }
    for d in &f.doses {
        let is_custom = d.vaccine_code == CUSTOM_CODE;
        let done_date = if d.status == "done" { d.done_date.as_deref() } else { None };
        tx.execute(
            "INSERT INTO doses (child_id,vaccine_code,custom_name,dose_label,due_date,status,done_date,place,lot_no,note,is_custom,schedule_version)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
            params![
                map[&d.child_id], d.vaccine_code, d.custom_name, d.dose_label, d.due_date, d.status,
                done_date, d.place, d.lot_no, d.note, is_custom as i64, d.schedule_version
            ],
        )
        .map_err(fail)?;
    }
    for (k, val) in &f.settings {
        tx.execute("INSERT INTO settings(key,value) VALUES(?1,?2)", params![k, val]).map_err(fail)?;
    }
    tx.commit().map_err(fail)?;
    Ok(ImportSummary { children: f.children.len(), doses: f.doses.len() })
}

pub fn import(
    conn: &mut Connection,
    data: &[u8],
    password: &str,
    today: chrono::NaiveDate,
) -> AppResult<ImportSummary> {
    let file = parse_and_validate(data, password, today)?;
    apply(conn, &file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_memory;
    use crate::store::{add_child, list_children, list_doses, set_setting, ChildInput};
    use chrono::NaiveDate;

    const FAST: KdfParams = KdfParams { m_kib: 64, t: 1, p: 1 };

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 6, 1).unwrap()
    }
    fn seeded() -> Connection {
        let mut c = open_memory();
        let i = ChildInput { name: "Defne".into(), birth_date: "2025-06-15".into(), gender: Some("k".into()), color: 2, photo_path: None };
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
        let bytes = export(&src, "guclu-parola", FAST).unwrap();
        assert_eq!(&bytes[..4], b"ASIB");
        let mut dst = open_memory();
        let i = ChildInput { name: "Eski".into(), birth_date: "2020-01-01".into(), gender: None, color: 0, photo_path: None };
        add_child(&mut dst, &i, false, today()).unwrap();
        let s = import(&mut dst, &bytes, "guclu-parola", today()).unwrap();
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
        let bytes = export(&src, "guclu-parola", FAST).unwrap();
        let mut dst = open_memory();
        // hedefte farklı id'li eski kişi olsun: id eşlemesi sınanır
        store::add_contact(&mut dst, &store::ContactInput { name: "Eski".into(), role: "diger".into(), phone: None, email: None, note: None }).unwrap();
        import(&mut dst, &bytes, "guclu-parola", today()).unwrap();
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
        let mk = |phone: &str| BContact { id: 1, name: "X".into(), role: "diger".into(), phone: Some(phone.into()), email: None, note: None, created_at: "x".into() };
        let mut f = build_backup(&src).unwrap();
        f.contacts.push(mk("123"));
        assert!(import(&mut src, &enc(&f), pw, today()).is_err());
        let mut f = build_backup(&src).unwrap();
        f.children[0].doctor_id = Some(77); // olmayan kişi
        assert!(import(&mut src, &enc(&f), pw, today()).is_err());
        let mut f = build_backup(&src).unwrap();
        f.contacts.push(mk("+905321234567"));
        f.contacts.push(mk("+905321234567")); // yinelenen id
        assert!(import(&mut src, &enc(&f), pw, today()).is_err());
        let mut f = build_backup(&src).unwrap();
        f.contacts.push(mk("+905321234567"));
        f.contacts[0].role = "root".into();
        assert!(import(&mut src, &enc(&f), pw, today()).is_err());
        // v1 yedekte kişi olamaz
        let mut f = build_backup(&src).unwrap();
        f.version = 1;
        f.contacts.push(mk("+905321234567"));
        assert!(import(&mut src, &enc(&f), pw, today()).is_err());
    }

    #[test]
    fn v1_backup_still_imports() {
        // v1 biçimi: "contacts" ve "doctor_id" alanları hiç yok.
        let src = seeded();
        let mut json = serde_json::to_value(build_backup(&src).unwrap()).unwrap();
        json["version"] = 1.into();
        json.as_object_mut().unwrap().remove("contacts");
        for c in json["children"].as_array_mut().unwrap() {
            c.as_object_mut().unwrap().remove("doctor_id");
        }
        assert!(json.get("contacts").is_none());
        let bytes = encrypt_with(&serde_json::to_vec(&json).unwrap(), "guclu-parola", FAST).unwrap();
        let mut dst = open_memory();
        let s = import(&mut dst, &bytes, "guclu-parola", today()).unwrap();
        assert_eq!(s, ImportSummary { children: 1, doses: 20 });
        assert!(store::list_contacts(&dst).unwrap().is_empty());
        assert_eq!(list_children(&dst).unwrap()[0].doctor_id, None);
    }

    #[test]
    fn export_requires_password() {
        assert!(export(&seeded(), "", FAST).is_err());
        assert!(export(&seeded(), "kisa", FAST).is_err());
    }

    #[test]
    fn plain_json_is_rejected() {
        let mut dst = open_memory();
        let plain = serde_json::to_vec(&build_backup(&seeded()).unwrap()).unwrap();
        let e = import(&mut dst, &plain, "guclu-parola", today()).unwrap_err();
        assert_eq!(e.to_string(), "Yalnızca şifreli Aşı Takvimi yedekleri açılabilir.");
        assert!(list_children(&dst).unwrap().is_empty());
    }

    #[test]
    fn import_nulls_photo_path() {
        let src = seeded();
        src.execute("UPDATE children SET photo_path='foto.jpg'", []).unwrap();
        let bytes = export(&src, "guclu-parola", FAST).unwrap();
        let mut dst = open_memory();
        import(&mut dst, &bytes, "guclu-parola", today()).unwrap();
        assert!(list_children(&dst).unwrap()[0].photo_path.is_none());
    }

    #[test]
    fn encrypted_needs_correct_password() {
        let bytes = export(&seeded(), "guclu-parola", FAST).unwrap();
        let mut dst = open_memory();
        assert!(import(&mut dst, &bytes, "", today()).is_err());
        assert!(import(&mut dst, &bytes, "yanlis-parola", today()).is_err());
    }

    #[test]
    fn invalid_files_leave_data_untouched() {
        let mut dst = seeded();
        let before = list_children(&dst).unwrap();
        let pw = "guclu-parola";
        let enc = |f: &BackupFile| encrypt_with(&serde_json::to_vec(f).unwrap(), pw, FAST).unwrap();
        assert!(import(&mut dst, b"", pw, today()).is_err());
        assert!(import(&mut dst, b"{}", pw, today()).is_err());
        assert!(import(&mut dst, &vec![b'a'; MAX_BACKUP_BYTES + 1], pw, today()).is_err());
        // geçersiz içerik: kötü status
        let mut f = build_backup(&dst).unwrap();
        f.doses[0].status = "hack".into();
        assert!(import(&mut dst, &enc(&f), pw, today()).is_err());
        // gelecek sürüm
        let mut f = build_backup(&dst).unwrap();
        f.version = 99;
        assert!(import(&mut dst, &enc(&f), pw, today()).is_err());
        // olmayan çocuğa doz
        let mut f = build_backup(&dst).unwrap();
        f.doses[0].child_id = 12345;
        assert!(import(&mut dst, &enc(&f), pw, today()).is_err());
        assert_eq!(list_children(&dst).unwrap(), before);
    }
}
