//! Veri katmanı: tüm SQL burada ve parametreli. Fonksiyonlar `today` alır (test edilebilirlik).

use crate::calendar::{self, CUSTOM_CODE, SCHEDULE_VERSION};
use crate::error::{AppError, AppResult};
use crate::validate as v;
use chrono::{NaiveDate, SecondsFormat, Utc};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ---------- Modeller ----------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Child {
    pub id: i64,
    pub name: String,
    pub birth_date: String,
    pub gender: Option<String>,
    pub color: i64,
    pub photo_path: Option<String>,
    pub doctor_id: Option<i64>,
    pub created_at: String,
    /// Aşı takviminin ülkesi (ISO kodu, ör. "TR", "DE").
    #[serde(default = "default_country")]
    pub country: String,
    /// Kararlı global kimlik (eşitleme için).
    #[serde(default)]
    pub uid: String,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Contact {
    pub id: i64,
    pub name: String,
    pub role: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub note: Option<String>,
    pub created_at: String,
    #[serde(default)]
    pub uid: String,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ContactInput {
    pub name: String,
    pub role: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChildInput {
    pub name: String,
    pub birth_date: String,
    pub gender: Option<String>,
    #[serde(default)]
    pub color: i64,
    pub photo_path: Option<String>,
    /// Boşsa Türkiye.
    #[serde(default)]
    pub country: Option<String>,
}

fn default_country() -> String {
    calendar::DEFAULT_COUNTRY.to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Dose {
    pub id: i64,
    pub child_id: i64,
    pub vaccine_code: String,
    pub vaccine_name: String,
    pub dose_label: String,
    pub due_date: String,
    pub status: String,
    pub done_date: Option<String>,
    pub place: Option<String>,
    pub lot_no: Option<String>,
    pub note: Option<String>,
    pub is_custom: bool,
    pub schedule_version: String,
    #[serde(default)]
    pub uid: String,
    #[serde(default)]
    pub updated_at: String,
    /// Önceki doz geç yapıldığı için vade, doğum + takvim yaşından daha geç mi (hesaplanır, saklanmaz).
    #[serde(default)]
    pub shifted: bool,
    /// Doz, çocuğun doğum kohortuna uygun değilse Türkçe neden (hesaplanır; normalde dozlar zaten üretilmez).
    #[serde(default)]
    pub uygun_degil: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DoseUpdate {
    pub status: String,
    /// `done` için; verilmezse bugün.
    pub done_date: Option<String>,
    /// Ertelemede yeni vade tarihi (isteğe bağlı).
    pub due_date: Option<String>,
    pub place: Option<String>,
    pub lot_no: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CustomDoseInput {
    pub name: String,
    pub dose_label: String,
    pub due_date: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DoseView {
    #[serde(flatten)]
    pub dose: Dose,
    pub child_name: String,
    pub child_color: i64,
    /// Vadeye kalan gün; geciken için negatif.
    pub days_left: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Summary {
    pub today: String,
    pub days: i64,
    pub overdue: Vec<DoseView>,
    pub upcoming: Vec<DoseView>,
}

pub fn today() -> NaiveDate {
    chrono::Local::now().date_naive()
}

fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

// ---------- Satır eşleme ----------

fn child_from_row(r: &Row) -> rusqlite::Result<Child> {
    Ok(Child {
        id: r.get(0)?,
        name: r.get(1)?,
        birth_date: r.get(2)?,
        gender: r.get(3)?,
        color: r.get(4)?,
        photo_path: r.get(5)?,
        created_at: r.get(6)?,
        doctor_id: r.get(7)?,
        uid: r.get::<_, Option<String>>(8)?.unwrap_or_default(),
        updated_at: r.get::<_, Option<String>>(9)?.unwrap_or_default(),
        country: r.get(10)?,
    })
}
const CHILD_COLS: &str = "id,name,birth_date,gender,color,photo_path,created_at,doctor_id,uid,updated_at,country";

fn contact_from_row(r: &Row) -> rusqlite::Result<Contact> {
    Ok(Contact {
        id: r.get(0)?,
        name: r.get(1)?,
        role: r.get(2)?,
        phone: r.get(3)?,
        email: r.get(4)?,
        note: r.get(5)?,
        created_at: r.get(6)?,
        uid: r.get::<_, Option<String>>(7)?.unwrap_or_default(),
        updated_at: r.get::<_, Option<String>>(8)?.unwrap_or_default(),
    })
}
const CONTACT_COLS: &str = "id,name,role,phone,email,note,created_at,uid,updated_at";

// ---------- Kişiler (doktor / aile hekimi) ----------

pub const MAX_CONTACTS: i64 = 100;

pub fn list_contacts(conn: &Connection) -> AppResult<Vec<Contact>> {
    let mut st = conn.prepare(&format!("SELECT {CONTACT_COLS} FROM contacts ORDER BY id"))?;
    let rows = st.query_map([], contact_from_row)?.collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn get_contact(conn: &Connection, id: i64) -> AppResult<Contact> {
    Ok(conn.query_row(
        &format!("SELECT {CONTACT_COLS} FROM contacts WHERE id=?1"),
        [id],
        contact_from_row,
    )?)
}

pub struct CleanContact {
    pub name: String,
    pub role: &'static str,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub note: Option<String>,
}

/// Kişi girdisini doğrular/normalleştirir (komutlar ve yedek içe aktarma ortak kullanır).
pub fn clean_contact(i: &ContactInput) -> AppResult<CleanContact> {
    Ok(CleanContact {
        name: v::required_text(&i.name, "İsim", v::CONTACT_NAME_MAX)?,
        role: v::role(&i.role)?,
        phone: v::optional_phone(&i.phone)?,
        email: v::optional_email(&i.email)?,
        note: v::optional_text(&i.note, "Not", v::CONTACT_NOTE_MAX, false)?,
    })
}

// Yazma noktası (eşitleme kancası): kişi eklemenin tek yolu.
pub(crate) fn insert_contact_row(conn: &Connection, c: &CleanContact, created_at: &str, uid: Option<&str>) -> AppResult<i64> {
    let uid = uid.map(String::from).unwrap_or_else(crate::db::new_uid);
    conn.execute(
        "INSERT INTO contacts (name,role,phone,email,note,created_at,uid,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        params![c.name, c.role, c.phone, c.email, c.note, created_at, uid, now_iso()],
    )?;
    let id = conn.last_insert_rowid();
    crate::sync::after_write(conn, "contacts", id, None)?;
    Ok(id)
}

// Yazma noktası: kişi güncellemenin tek yolu.
pub(crate) fn write_contact_fields(conn: &Connection, id: i64, c: &CleanContact) -> AppResult<usize> {
    let before = crate::sync::snap(conn, "contacts", id)?;
    let n = conn.execute(
        "UPDATE contacts SET name=?1,role=?2,phone=?3,email=?4,note=?5,updated_at=?6 WHERE id=?7",
        params![c.name, c.role, c.phone, c.email, c.note, now_iso(), id],
    )?;
    crate::sync::after_write(conn, "contacts", id, before)?;
    Ok(n)
}

pub fn add_contact(conn: &mut Connection, input: &ContactInput) -> AppResult<Contact> {
    let c = clean_contact(input)?;
    let tx = conn.transaction()?;
    let n: i64 = tx.query_row("SELECT count(*) FROM contacts", [], |r| r.get(0))?;
    if n >= MAX_CONTACTS {
        return Err(AppError::validation(format!("En fazla {MAX_CONTACTS} kişi eklenebilir.")));
    }
    let new_id = insert_contact_row(&tx, &c, &now_iso(), None)?;
    let out = get_contact(&tx, new_id)?;
    tx.commit()?;
    Ok(out)
}

pub fn update_contact(conn: &mut Connection, id: i64, input: &ContactInput) -> AppResult<Contact> {
    let c = clean_contact(input)?;
    let tx = conn.transaction()?;
    let n = write_contact_fields(&tx, id, &c)?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    let out = get_contact(&tx, id)?;
    tx.commit()?;
    Ok(out)
}

/// Silinen kişiye bağlı çocukların `doctor_id` değeri veritabanında NULL olur (ON DELETE SET NULL).
pub fn delete_contact(conn: &Connection, id: i64) -> AppResult<()> {
    // Bağlı çocukların doctor_id değeri SET NULL olur: o değişiklik de eşitlenmeli.
    let tree = crate::sync::tree_uids(conn, "contacts", id)?;
    let kids: Vec<i64> = {
        let mut st = conn.prepare("SELECT id FROM children WHERE doctor_id=?1")?;
        let rows = st.query_map([id], |r| r.get(0))?.collect::<Result<Vec<_>, _>>()?;
        rows
    };
    let mut before = vec![];
    for k in &kids {
        before.push((*k, crate::sync::snap(conn, "children", *k)?));
    }
    let n = conn.execute("DELETE FROM contacts WHERE id=?1", [id])?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    for (k, b) in before {
        crate::sync::after_write(conn, "children", k, b)?;
    }
    crate::sync::emit_deleted(conn, &tree)?;
    Ok(())
}

pub fn set_child_doctor(conn: &Connection, child_id: i64, contact_id: Option<i64>) -> AppResult<()> {
    if let Some(cid) = contact_id {
        get_contact(conn, cid)?;
    }
    let before = crate::sync::snap(conn, "children", child_id)?;
    let n = conn.execute(
        "UPDATE children SET doctor_id=?1, updated_at=?2 WHERE id=?3",
        params![contact_id, now_iso(), child_id],
    )?;
    crate::sync::after_write(conn, "children", child_id, before)?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

fn dose_from_row(r: &Row) -> rusqlite::Result<Dose> {
    let code: String = r.get(2)?;
    let custom_name: Option<String> = r.get(3)?;
    let name = custom_name.unwrap_or_else(|| {
        calendar::catalog()
            .asilar
            .iter()
            .find(|a| a.kod == code)
            .map(|a| a.ad.clone())
            .unwrap_or_else(|| code.clone())
    });
    Ok(Dose {
        id: r.get(0)?,
        child_id: r.get(1)?,
        vaccine_code: code,
        vaccine_name: name,
        dose_label: r.get(4)?,
        due_date: r.get(5)?,
        status: r.get(6)?,
        done_date: r.get(7)?,
        place: r.get(8)?,
        lot_no: r.get(9)?,
        note: r.get(10)?,
        is_custom: r.get::<_, i64>(11)? != 0,
        schedule_version: r.get(12)?,
        uid: r.get::<_, Option<String>>(13)?.unwrap_or_default(),
        updated_at: r.get::<_, Option<String>>(14)?.unwrap_or_default(),
        shifted: false,
        uygun_degil: None,
    })
}
const DOSE_COLS: &str = "id,child_id,vaccine_code,custom_name,dose_label,due_date,status,done_date,place,lot_no,note,is_custom,schedule_version,uid,updated_at";

// ---------- Çocuklar ----------

pub fn list_children(conn: &Connection) -> AppResult<Vec<Child>> {
    let mut st = conn.prepare(&format!("SELECT {CHILD_COLS} FROM children ORDER BY id"))?;
    let rows = st.query_map([], child_from_row)?.collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn get_child(conn: &Connection, id: i64) -> AppResult<Child> {
    Ok(conn.query_row(
        &format!("SELECT {CHILD_COLS} FROM children WHERE id = ?1"),
        [id],
        child_from_row,
    )?)
}

pub(crate) struct CleanChild {
    pub name: String,
    pub birth: NaiveDate,
    pub gender: Option<String>,
    pub color: i64,
    pub photo: Option<String>,
    pub country: String,
}

// Yazma noktası (eşitleme kancası): çocuk eklemenin tek yolu.
pub(crate) fn insert_child_row(
    conn: &Connection,
    c: &CleanChild,
    created_at: &str,
    doctor_id: Option<i64>,
    uid: Option<&str>,
) -> AppResult<i64> {
    let uid = uid.map(String::from).unwrap_or_else(crate::db::new_uid);
    conn.execute(
        "INSERT INTO children (name,birth_date,gender,color,photo_path,created_at,doctor_id,uid,updated_at,country)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
        params![c.name, v::iso(c.birth), c.gender, c.color, c.photo, created_at, doctor_id, uid, now_iso(), c.country],
    )?;
    let id = conn.last_insert_rowid();
    crate::sync::after_write(conn, "children", id, None)?;
    Ok(id)
}

// Yazma noktası: çocuk güncellemenin tek yolu.
pub(crate) fn write_child_fields(conn: &Connection, id: i64, c: &CleanChild) -> AppResult<usize> {
    let before = crate::sync::snap(conn, "children", id)?;
    let n = conn.execute(
        "UPDATE children SET name=?1,birth_date=?2,gender=?3,color=?4,photo_path=?5,updated_at=?6,country=?8 WHERE id=?7",
        params![c.name, v::iso(c.birth), c.gender, c.color, c.photo, now_iso(), id, c.country],
    )?;
    crate::sync::after_write(conn, "children", id, before)?;
    Ok(n)
}

fn clean_child(input: &ChildInput, today: NaiveDate) -> AppResult<CleanChild> {
    Ok(CleanChild {
        name: v::required_text(&input.name, "İsim", v::NAME_MAX)?,
        birth: v::birth_date(&input.birth_date, today)?,
        // Kız ya da Erkek zorunlu. Yedek/eşitlemeden gelen eski kayıtlarda boş olabilir (v::gender).
        gender: Some(v::gender(&input.gender)?.ok_or_else(|| AppError::validation("Lütfen cinsiyeti seçin: Kız ya da Erkek."))?),
        color: v::color(input.color)?,
        photo: v::photo_path(&input.photo_path)?,
        country: v::country(input.country.as_deref())?,
    })
}

pub(crate) struct NewDose<'a> {
    pub code: &'a str,
    pub custom_name: Option<&'a str>,
    pub label: &'a str,
    pub due: &'a str,
    pub status: &'a str,
    pub done_date: Option<&'a str>,
    pub place: Option<&'a str>,
    pub lot_no: Option<&'a str>,
    pub note: Option<&'a str>,
    pub schedule_version: &'a str,
    pub uid: Option<&'a str>,
}

// Yazma noktası (eşitleme kancası): doz eklemenin tek yolu.
pub(crate) fn insert_dose_row(conn: &Connection, child_id: i64, d: &NewDose) -> AppResult<i64> {
    let is_custom = d.code == CUSTOM_CODE;
    let uid = d.uid.map(String::from).unwrap_or_else(crate::db::new_uid);
    conn.execute(
        "INSERT INTO doses (child_id,vaccine_code,custom_name,dose_label,due_date,status,done_date,place,lot_no,note,is_custom,schedule_version,uid,updated_at)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
        params![
            child_id, d.code, d.custom_name, d.label, d.due, d.status, d.done_date, d.place, d.lot_no, d.note,
            is_custom as i64, d.schedule_version, uid, now_iso()
        ],
    )?;
    let id = conn.last_insert_rowid();
    crate::sync::after_write(conn, "doses", id, None)?;
    Ok(id)
}

// Yazma noktası: doz durum/alan güncellemesinin tek yolu (vade dahil).
#[allow(clippy::too_many_arguments)]
pub(crate) fn write_dose_fields(
    conn: &Connection,
    id: i64,
    status: &str,
    done_date: Option<&str>,
    due: &str,
    place: Option<&str>,
    lot: Option<&str>,
    note: Option<&str>,
) -> AppResult<()> {
    let before = crate::sync::snap(conn, "doses", id)?;
    conn.execute(
        "UPDATE doses SET status=?1,done_date=?2,due_date=?3,place=?4,lot_no=?5,note=?6,updated_at=?7 WHERE id=?8",
        params![status, done_date, due, place, lot, note, now_iso(), id],
    )?;
    crate::sync::after_write(conn, "doses", id, before)?;
    Ok(())
}

// Yazma noktası: yalnızca durum + yapılma tarihi (toplu işaretleme).
fn write_dose_status(conn: &Connection, id: i64, status: &str, done_date: Option<&str>) -> AppResult<usize> {
    let before = crate::sync::snap(conn, "doses", id)?;
    let n = conn.execute(
        "UPDATE doses SET status=?1, done_date=?2, updated_at=?3 WHERE id=?4",
        params![status, done_date, now_iso(), id],
    )?;
    crate::sync::after_write(conn, "doses", id, before)?;
    Ok(n)
}

// Yazma noktası: takvim sürümü damgası (yalnızca `schedule_version`; eşitlenmez).
pub(crate) fn write_dose_schedule_version(conn: &Connection, id: i64, version: &str) -> AppResult<()> {
    // `updated_at` değişmez: otomatik yazma kullanıcı değişikliği değildir (eşitlemede HLC kaynağı).
    conn.execute("UPDATE doses SET schedule_version=?1 WHERE id=?2", params![version, id])?;
    Ok(())
}

// Yazma noktası: doz satırını siler (yalnızca eşitleme uygulaması kullanır; çocuk silinince doz zaten düşer).
pub(crate) fn remove_dose_row(conn: &Connection, id: i64) -> AppResult<()> {
    let tree = crate::sync::tree_uids(conn, "doses", id)?;
    conn.execute("DELETE FROM doses WHERE id=?1", [id])?;
    crate::sync::emit_deleted(conn, &tree)?;
    Ok(())
}

/// (aşı kodu, doz etiketi, vade)
pub(crate) type AddedRow = (String, String, String);

/// Çocuğun dozlarını doğum kohortu kurallarına göre eşler: uygun olup eksik olan katalog dozlarını
/// planlı ekler, uygun olmayıp hâlâ "planlı" ve kullanıcı verisi (yer/lot/not) olmayanları siler.
/// Kullanıcı verisi olan ya da yapıldı/ertelendi/atlandı dozlara dokunulmaz.
/// Dönüş: (eklenenler, silinenler); vadeler için ardından `recalc_child_in` çağrılmalı.
pub(crate) fn sync_eligibility(
    conn: &Connection,
    child_id: i64,
    cat: &calendar::Catalog,
    version: &str,
) -> AppResult<(Vec<AddedRow>, Vec<Dose>)> {
    let child = get_child(conn, child_id)?;
    let birth = v::parse_date(&child.birth_date, "Doğum tarihi")?;
    let existing: Vec<Dose> = list_doses(conn, child_id)?.into_iter().filter(|d| !d.is_custom).collect();
    let (mut added, mut removed) = (vec![], vec![]);
    // Başka ülkenin takvimindeki dozlar uygun sayılmaz: ülke değişince boş planlılar kalkar,
    // yapılmış/notlu olanlar geçmiş olarak kalır.
    for vac in &cat.asilar {
        for def in &vac.dozlar {
            let cur = existing.iter().find(|d| d.vaccine_code == vac.kod && d.dose_label == def.etiket);
            match (vac.ulke == child.country && calendar::eligibility(def, birth).is_ok(), cur) {
                (true, None) => {
                    let due = v::iso(calendar::baseline_due(def, birth));
                    insert_dose_row(conn, child_id, &NewDose {
                        code: &vac.kod, custom_name: None, label: &def.etiket, due: &due, status: "planned",
                        done_date: None, place: None, lot_no: None, note: None, schedule_version: version, uid: None,
                    })?;
                    added.push((vac.kod.clone(), def.etiket.clone(), due));
                }
                (false, Some(d)) => {
                    let bare = d.status == "planned"
                        && d.place.is_none()
                        && d.lot_no.is_none()
                        && d.note.as_deref().map_or(true, str::is_empty);
                    if bare {
                        if crate::sync::in_family(conn) {
                            // Ailede mezar taşı YAZILMAZ: eş aynı dozu "yapıldı" işaretlemiş ama henüz eşitlememiş
                            // olabilir; silme kazanıp kaydı kaybettirirdi. Yalnızca yerelde kaldırılır; eşin sonraki
                            // op'u satırı yeniden getirir (eşin telefonu da aynı kuralla yerelde kaldırır).
                            crate::sync::suppressed(|| conn.execute("DELETE FROM doses WHERE id=?1", [d.id]))?;
                        } else {
                            remove_dose_row(conn, d.id)?;
                        }
                        removed.push(d.clone());
                    }
                }
                _ => {}
            }
        }
    }
    Ok((added, removed))
}

// Yazma noktası: satırın uid'sini değiştirir (eşitlemede iki kayıt birleşince küçük uid kazanır).
pub(crate) fn rewrite_uid(conn: &Connection, tbl: &str, id: i64, uid: &str) -> AppResult<()> {
    let sql = match tbl {
        "children" => "UPDATE children SET uid=?1 WHERE id=?2",
        "doses" => "UPDATE doses SET uid=?1 WHERE id=?2",
        "contacts" => "UPDATE contacts SET uid=?1 WHERE id=?2",
        _ => return Err(AppError::internal("uid yeniden yazılamaz")),
    };
    conn.execute(sql, params![uid, id])?;
    Ok(())
}

// Yazma noktası: yalnızca vade (telafi/doğum tarihi yeniden hesabı).
pub(crate) fn write_dose_due(conn: &Connection, id: i64, due: NaiveDate) -> AppResult<()> {
    // `updated_at` değişmez: telafi/yeniden hesap otomatik yazmadır, kullanıcı değişikliği değil.
    conn.execute("UPDATE doses SET due_date=?1 WHERE id=?2", params![v::iso(due), id])?;
    Ok(())
}

/// Çocuğun katalog dozlarını telafi zincirine göre yeniden hesaplar ve değişen vadeleri yazar:
/// `due = max(doğum + yas_ay, önceki doz yapılma tarihi + min_ara_gun)`, zincir halinde.
/// Doz yapıldı/geri alındı/tarihi değişti ve doğum tarihi değişti durumlarında çağrılır.
pub(crate) fn recalc_child(conn: &Connection, child_id: i64) -> AppResult<()> {
    recalc_child_in(conn, child_id, calendar::catalog())
}

/// `recalc_child` için katalog parametreli sürüm (takvim sürümü yükseltmesi ve testler).
pub(crate) fn recalc_child_in(conn: &Connection, child_id: i64, cat: &calendar::Catalog) -> AppResult<()> {
    let child = get_child(conn, child_id)?;
    let birth = v::parse_date(&child.birth_date, "Doğum tarihi")?;
    if crate::sync::in_family(conn) {
        // ertelenen dozların vadesi, eşitlenen kullanıcı tarihinden yeniden başlar (geri alma sonrası yakınsama)
        let mut st = conn.prepare("SELECT id,uid,due_date FROM doses WHERE child_id=?1 AND is_custom=0 AND status='postponed'")?;
        let rows = st
            .query_map([child_id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        for (id, uid, due) in rows {
            if let Some(u) = crate::sync::apply::user_due(conn, &uid)? {
                if u != due {
                    if let Ok(d) = v::parse_date(&u, "Vade") {
                        write_dose_due(conn, id, d)?;
                    }
                }
            }
        }
    }
    let doses = chain_doses(conn, child_id)?;
    for r in calendar::catchup_chain_in(cat, birth, &doses) {
        let cur = doses.iter().find(|d| d.id == r.id).map(|d| d.due);
        if cur != Some(r.due) {
            write_dose_due(conn, r.id, r.due)?;
        }
    }
    Ok(())
}

fn chain_doses(conn: &Connection, child_id: i64) -> AppResult<Vec<calendar::ChainDose>> {
    let mut st = conn.prepare(
        "SELECT id,vaccine_code,dose_label,due_date,status,done_date FROM doses WHERE child_id=?1 AND is_custom=0",
    )?;
    let rows = st
        .query_map([child_id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get::<_, String>(3)?, r.get(4)?, r.get::<_, Option<String>>(5)?))
        })?
        .collect::<Result<Vec<(i64, String, String, String, String, Option<String>)>, _>>()?;
    rows.into_iter()
        .map(|(id, vaccine_code, dose_label, due, status, done)| {
            Ok(calendar::ChainDose {
                id,
                vaccine_code,
                dose_label,
                due: v::parse_date(&due, "Vade tarihi")?,
                status,
                done_date: done.map(|s| v::parse_date(&s, "Yapılma tarihi")).transpose()?,
            })
        })
        .collect()
}

/// Çocuğun, vadesi telafi kuralıyla ileri alınmış (`shifted`) doz kimlikleri.
fn shifted_ids(conn: &Connection, child_id: i64, birth: NaiveDate) -> AppResult<std::collections::HashSet<i64>> {
    let doses = chain_doses(conn, child_id)?;
    Ok(calendar::catchup_chain(birth, &doses)
        .into_iter()
        .filter(|r| r.catchup > r.baseline && doses.iter().any(|d| d.id == r.id && d.due == r.catchup))
        .map(|r| r.id)
        .collect())
}

pub fn add_child(
    conn: &mut Connection,
    input: &ChildInput,
    mark_past_done: bool,
    today: NaiveDate,
) -> AppResult<Child> {
    let c = clean_child(input, today)?;
    let tx = conn.transaction()?;
    let n: i64 = tx.query_row("SELECT count(*) FROM children", [], |r| r.get(0))?;
    if n >= 50 {
        return Err(AppError::validation("En fazla 50 çocuk eklenebilir."));
    }
    let id = insert_child_row(&tx, &c, &now_iso(), None, None)?;
    for d in calendar::generate_doses_for(&c.country, c.birth) {
        let done = mark_past_done && d.due_date <= today;
        let due = v::iso(d.due_date);
        insert_dose_row(&tx, id, &NewDose {
            code: &d.vaccine_code, custom_name: None, label: &d.dose_label, due: &due,
            status: if done { "done" } else { "planned" },
            done_date: done.then_some(due.as_str()),
            place: None, lot_no: None, note: None, schedule_version: SCHEDULE_VERSION, uid: None,
        })?;
    }
    let child = get_child(&tx, id)?;
    tx.commit()?;
    Ok(child)
}

pub fn update_child(conn: &mut Connection, id: i64, input: &ChildInput, today: NaiveDate) -> AppResult<Child> {
    let mut c = clean_child(input, today)?;
    let tx = conn.transaction()?;
    let old = get_child(&tx, id)?;
    if input.country.is_none() {
        // Ülke gönderilmediyse (eski ön yüz, sesli komut vb.) değişmez.
        c.country = old.country.clone();
    }
    write_child_fields(&tx, id, &c)?;
    if old.birth_date != v::iso(c.birth) || old.country != c.country {
        // Doğum tarihi değişti: "planned" resmi takvim dozlarının vadesi yeniden hesaplanır
        // (telafi zinciri dahil); ertelenenler en fazla ileri itilir. Yapıldı/atlandı ve özel dozlara dokunulmaz.
        // Kohort kuralları da yeniden uygulanır: uygun hale gelen doz eklenir, uygunsuz kalan boş planlı doz silinir.
        sync_eligibility(&tx, id, calendar::catalog(), SCHEDULE_VERSION)?;
        recalc_child(&tx, id)?;
    }
    let child = get_child(&tx, id)?;
    tx.commit()?;
    Ok(child)
}

pub fn delete_child(conn: &Connection, id: i64) -> AppResult<()> {
    let tree = crate::sync::tree_uids(conn, "children", id)?;
    let n = conn.execute("DELETE FROM children WHERE id=?1", [id])?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    crate::sync::emit_deleted(conn, &tree)?;
    Ok(())
}

// ---------- Dozlar ----------

pub fn list_doses(conn: &Connection, child_id: i64) -> AppResult<Vec<Dose>> {
    get_child(conn, child_id)?;
    let mut st = conn.prepare(&format!(
        "SELECT {DOSE_COLS} FROM doses WHERE child_id=?1 ORDER BY due_date, id"
    ))?;
    let mut rows = st.query_map([child_id], dose_from_row)?.collect::<Result<Vec<_>, _>>()?;
    let birth = v::parse_date(&get_child(conn, child_id)?.birth_date, "Doğum tarihi")?;
    let shifted = shifted_ids(conn, child_id, birth)?;
    for d in &mut rows {
        d.shifted = shifted.contains(&d.id);
        d.uygun_degil = not_eligible(d, birth);
    }
    Ok(rows)
}

pub fn get_dose(conn: &Connection, id: i64) -> AppResult<Dose> {
    let mut d = conn.query_row(
        &format!("SELECT {DOSE_COLS} FROM doses WHERE id=?1"),
        [id],
        dose_from_row,
    )?;
    let birth = v::parse_date(&get_child(conn, d.child_id)?.birth_date, "Doğum tarihi")?;
    d.shifted = shifted_ids(conn, d.child_id, birth)?.contains(&d.id);
    d.uygun_degil = not_eligible(&d, birth);
    Ok(d)
}

fn not_eligible(d: &Dose, birth: NaiveDate) -> Option<String> {
    if d.is_custom {
        return None;
    }
    calendar::catalog()
        .asilar
        .iter()
        .find(|a| a.kod == d.vaccine_code)
        .and_then(|a| a.dozlar.iter().find(|x| x.etiket == d.dose_label))
        .and_then(|def| calendar::eligibility(def, birth).err())
}

fn check_done_date(s: &str, birth: NaiveDate, today: NaiveDate) -> AppResult<NaiveDate> {
    let d = v::parse_date(s, "Yapılma tarihi")?;
    if d > today {
        return Err(AppError::validation("Yapılma tarihi gelecekte olamaz."));
    }
    if d < birth {
        return Err(AppError::validation("Yapılma tarihi doğum tarihinden önce olamaz."));
    }
    Ok(d)
}

pub fn update_dose(conn: &mut Connection, id: i64, u: &DoseUpdate, today: NaiveDate) -> AppResult<Dose> {
    let status = v::status(&u.status)?;
    let place = v::optional_text(&u.place, "Yer", v::PLACE_MAX, false)?;
    let lot = v::optional_text(&u.lot_no, "Lot no", v::LOT_MAX, false)?;
    let note = v::optional_text(&u.note, "Not", v::NOTE_MAX, true)?;
    let new_due = u.due_date.as_deref().map(|s| v::parse_date(s, "Vade tarihi")).transpose()?;

    let tx = conn.transaction()?;
    let dose = get_dose(&tx, id)?;
    let child = get_child(&tx, dose.child_id)?;
    let birth = v::parse_date(&child.birth_date, "Doğum tarihi")?;
    let done_date = if status == "done" {
        let s = u.done_date.clone().unwrap_or_else(|| v::iso(today));
        Some(v::iso(check_done_date(&s, birth, today)?))
    } else {
        None
    };
    if let Some(nd) = new_due {
        if nd < birth {
            return Err(AppError::validation("Vade tarihi doğum tarihinden önce olamaz."));
        }
    }
    let due = new_due.map(v::iso).unwrap_or(dose.due_date);
    write_dose_fields(&tx, id, status, done_date.as_deref(), &due, place.as_deref(), lot.as_deref(), note.as_deref())?;
    // Doz yapıldı / geri alındı / tarihi değişti: sonraki dozların vadesini telafi kuralıyla yeniden hesapla.
    recalc_child(&tx, dose.child_id)?;
    let out = get_dose(&tx, id)?;
    tx.commit()?;
    Ok(out)
}

/// Toplu işaretleme. `done_date` yoksa her doz için vade tarihi (gelecekteyse bugün) kullanılır.
pub fn bulk_mark(
    conn: &mut Connection,
    ids: &[i64],
    status: &str,
    done_date: Option<&str>,
    today: NaiveDate,
) -> AppResult<usize> {
    let status = v::status(status)?;
    let mut ids: Vec<i64> = ids.to_vec();
    ids.sort_unstable();
    ids.dedup();
    if ids.is_empty() || ids.len() > v::BULK_MAX {
        return Err(AppError::validation(format!(
            "Bir seferde 1-{} doz işaretlenebilir.",
            v::BULK_MAX
        )));
    }
    let tx = conn.transaction()?;
    let mut changed = 0usize;
    let mut children: Vec<i64> = vec![];
    for id in &ids {
        let (due, birth): (String, String) = tx
            .query_row(
                "SELECT d.due_date, c.birth_date FROM doses d JOIN children c ON c.id=d.child_id WHERE d.id=?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?
            .ok_or(AppError::NotFound)?;
        let dd = if status == "done" {
            let birth = v::parse_date(&birth, "Doğum tarihi")?;
            let s = match done_date {
                Some(s) => s.to_string(),
                None => {
                    let due = v::parse_date(&due, "Vade tarihi")?;
                    v::iso(due.min(today))
                }
            };
            Some(v::iso(check_done_date(&s, birth, today)?))
        } else {
            None
        };
        changed += write_dose_status(&tx, *id, status, dd.as_deref())?;
        let cid: i64 = tx.query_row("SELECT child_id FROM doses WHERE id=?1", [id], |r| r.get(0))?;
        if !children.contains(&cid) {
            children.push(cid);
        }
    }
    for cid in children {
        recalc_child(&tx, cid)?;
    }
    tx.commit()?;
    Ok(changed)
}

pub fn add_custom_dose(conn: &mut Connection, child_id: i64, i: &CustomDoseInput) -> AppResult<Dose> {
    let name = v::required_text(&i.name, "Aşı adı", v::NAME_MAX)?;
    let label = v::required_text(&i.dose_label, "Doz etiketi", v::LABEL_MAX)?;
    let due = v::parse_date(&i.due_date, "Vade tarihi")?;
    let note = v::optional_text(&i.note, "Not", v::NOTE_MAX, true)?;
    let tx = conn.transaction()?;
    get_child(&tx, child_id)?;
    let n: i64 = tx.query_row(
        "SELECT count(*) FROM doses WHERE child_id=?1 AND is_custom=1",
        [child_id],
        |r| r.get(0),
    )?;
    if n >= 200 {
        return Err(AppError::validation("Bir çocuğa en fazla 200 özel aşı eklenebilir."));
    }
    let id = insert_dose_row(&tx, child_id, &NewDose {
        code: CUSTOM_CODE, custom_name: Some(&name), label: &label, due: &v::iso(due), status: "planned",
        done_date: None, place: None, lot_no: None, note: note.as_deref(), schedule_version: SCHEDULE_VERSION, uid: None,
    })?;
    let d = get_dose(&tx, id)?;
    tx.commit()?;
    Ok(d)
}

/// e-Nabız kartından aktarma (bkz. `enabiz::apply`): tek işlemde, eşitleme kancalarından geçerek yazar.
pub(crate) fn import_done(
    conn: &mut Connection,
    child_id: i64,
    items: &[crate::enabiz::ImportItem],
    note: Option<&str>,
    today: NaiveDate,
) -> AppResult<usize> {
    let tx = conn.transaction()?;
    let child = get_child(&tx, child_id)?;
    let birth = v::parse_date(&child.birth_date, "Doğum tarihi")?;
    let mut custom: i64 = tx.query_row(
        "SELECT count(*) FROM doses WHERE child_id=?1 AND is_custom=1",
        [child_id],
        |r| r.get(0),
    )?;
    let mut n = 0usize;
    for it in items {
        let date = v::iso(check_done_date(&it.date, birth, today)?);
        match it.dose_id {
            Some(id) => {
                let d = get_dose(&tx, id)?;
                if d.child_id != child_id {
                    return Err(AppError::NotFound);
                }
                let keep = d.note.as_deref().filter(|s| !s.trim().is_empty());
                write_dose_fields(&tx, id, "done", Some(&date), &d.due_date, d.place.as_deref(), d.lot_no.as_deref(), keep.or(note))?;
            }
            None => {
                let name = v::required_text(&it.name, "Aşı adı", v::NAME_MAX)?;
                let label = v::required_text(&it.label, "Doz etiketi", v::LABEL_MAX)?;
                if custom >= 200 {
                    return Err(AppError::validation("Bir çocuğa en fazla 200 özel aşı eklenebilir."));
                }
                custom += 1;
                insert_dose_row(&tx, child_id, &NewDose {
                    code: CUSTOM_CODE, custom_name: Some(&name), label: &label, due: &date, status: "done",
                    done_date: Some(&date), place: None, lot_no: None, note, schedule_version: SCHEDULE_VERSION, uid: None,
                })?;
            }
        }
        n += 1;
    }
    recalc_child(&tx, child_id)?;
    tx.commit()?;
    Ok(n)
}

pub fn summary(conn: &Connection, days: i64, today: NaiveDate) -> AppResult<Summary> {
    if !(0..=3650).contains(&days) {
        return Err(AppError::validation("Gün sayısı 0-3650 arasında olmalı."));
    }
    let horizon = today + chrono::Duration::days(days);
    let mut st = conn.prepare(
        "SELECT d.id,d.child_id,d.vaccine_code,d.custom_name,d.dose_label,d.due_date,d.status,d.done_date,
                d.place,d.lot_no,d.note,d.is_custom,d.schedule_version,d.uid,d.updated_at, c.name, c.color, c.birth_date
         FROM doses d JOIN children c ON c.id=d.child_id
         WHERE d.status IN ('planned','postponed') AND d.due_date <= ?1
         ORDER BY d.due_date, c.id, d.id",
    )?;
    let rows = st.query_map([v::iso(horizon)], |r| {
        let dose = dose_from_row(r)?;
        Ok((dose, r.get::<_, String>(15)?, r.get::<_, i64>(16)?, r.get::<_, String>(17)?))
    })?;
    let (mut overdue, mut upcoming) = (vec![], vec![]);
    let mut shifted_cache: std::collections::HashMap<i64, std::collections::HashSet<i64>> = Default::default();
    for row in rows {
        let (mut dose, child_name, child_color, birth) = row?;
        if let std::collections::hash_map::Entry::Vacant(e) = shifted_cache.entry(dose.child_id) {
            let b = v::parse_date(&birth, "Doğum tarihi")?;
            e.insert(shifted_ids(conn, dose.child_id, b)?);
        }
        dose.shifted = shifted_cache[&dose.child_id].contains(&dose.id);
        let due = v::parse_date(&dose.due_date, "Vade tarihi")?;
        let days_left = (due - today).num_days();
        let view = DoseView { dose, child_name, child_color, days_left };
        if days_left < 0 { overdue.push(view) } else { upcoming.push(view) }
    }
    Ok(Summary { today: v::iso(today), days, overdue, upcoming })
}

// ---------- Büyüme ölçümleri ----------

pub const MAX_GROWTH_PER_CHILD: i64 = 1000;
pub const MAX_REACTIONS_PER_CHILD: i64 = 1000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Growth {
    pub id: i64,
    pub uid: String,
    pub child_id: i64,
    pub measured_on: String,
    pub weight_g: Option<i64>,
    pub length_mm: Option<i64>,
    pub head_mm: Option<i64>,
    pub note: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GrowthInput {
    pub measured_on: String,
    pub weight_g: Option<i64>,
    pub length_mm: Option<i64>,
    pub head_mm: Option<i64>,
    pub note: Option<String>,
}

pub(crate) struct CleanGrowth {
    pub measured_on: String,
    pub weight_g: Option<i64>,
    pub length_mm: Option<i64>,
    pub head_mm: Option<i64>,
    pub note: Option<String>,
}

const GROWTH_COLS: &str = "id,uid,child_id,measured_on,weight_g,length_mm,head_mm,note,created_at,updated_at";

fn growth_from_row(r: &Row) -> rusqlite::Result<Growth> {
    Ok(Growth {
        id: r.get(0)?,
        uid: r.get(1)?,
        child_id: r.get(2)?,
        measured_on: r.get(3)?,
        weight_g: r.get(4)?,
        length_mm: r.get(5)?,
        head_mm: r.get(6)?,
        note: r.get(7)?,
        created_at: r.get(8)?,
        updated_at: r.get(9)?,
    })
}

/// Büyüme girdisini doğrular (yedek içe aktarma da kullanır).
pub(crate) fn clean_growth(i: &GrowthInput, birth: NaiveDate, today: NaiveDate) -> AppResult<CleanGrowth> {
    let on = v::date_in_life(&i.measured_on, "Ölçüm tarihi", birth, today)?;
    let (w, l, h) = v::growth_values(i.weight_g, i.length_mm, i.head_mm)?;
    Ok(CleanGrowth {
        measured_on: v::iso(on),
        weight_g: w,
        length_mm: l,
        head_mm: h,
        note: v::optional_text(&i.note, "Not", v::NOTE_MAX, true)?,
    })
}

// Yazma noktası (eşitleme kancası): büyüme kaydı eklemenin tek yolu.
pub(crate) fn insert_growth_row(
    conn: &Connection,
    child_id: i64,
    g: &CleanGrowth,
    created_at: &str,
    uid: Option<&str>,
) -> AppResult<i64> {
    let uid = uid.map(String::from).unwrap_or_else(crate::db::new_uid);
    conn.execute(
        "INSERT INTO growth (uid,child_id,measured_on,weight_g,length_mm,head_mm,note,created_at,updated_at)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![uid, child_id, g.measured_on, g.weight_g, g.length_mm, g.head_mm, g.note, created_at, now_iso()],
    )?;
    let id = conn.last_insert_rowid();
    crate::sync::after_write(conn, "growth", id, None)?;
    Ok(id)
}

// Yazma noktası: büyüme kaydı güncellemenin tek yolu.
pub(crate) fn write_growth_fields(conn: &Connection, id: i64, g: &CleanGrowth) -> AppResult<usize> {
    let before = crate::sync::snap(conn, "growth", id)?;
    let n = conn.execute(
        "UPDATE growth SET measured_on=?1,weight_g=?2,length_mm=?3,head_mm=?4,note=?5,updated_at=?6 WHERE id=?7",
        params![g.measured_on, g.weight_g, g.length_mm, g.head_mm, g.note, now_iso(), id],
    )?;
    crate::sync::after_write(conn, "growth", id, before)?;
    Ok(n)
}

fn child_birth(conn: &Connection, child_id: i64) -> AppResult<NaiveDate> {
    v::parse_date(&get_child(conn, child_id)?.birth_date, "Doğum tarihi")
}

pub fn list_growth(conn: &Connection, child_id: i64) -> AppResult<Vec<Growth>> {
    get_child(conn, child_id)?;
    let mut st = conn.prepare(&format!(
        "SELECT {GROWTH_COLS} FROM growth WHERE child_id=?1 ORDER BY measured_on, id"
    ))?;
    let rows = st.query_map([child_id], growth_from_row)?.collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn get_growth(conn: &Connection, id: i64) -> AppResult<Growth> {
    Ok(conn.query_row(&format!("SELECT {GROWTH_COLS} FROM growth WHERE id=?1"), [id], growth_from_row)?)
}

pub fn add_growth(conn: &mut Connection, child_id: i64, i: &GrowthInput, today: NaiveDate) -> AppResult<Growth> {
    let tx = conn.transaction()?;
    let birth = child_birth(&tx, child_id)?;
    let g = clean_growth(i, birth, today)?;
    let n: i64 = tx.query_row("SELECT count(*) FROM growth WHERE child_id=?1", [child_id], |r| r.get(0))?;
    if n >= MAX_GROWTH_PER_CHILD {
        return Err(AppError::validation(format!("Bir çocuğa en fazla {MAX_GROWTH_PER_CHILD} ölçüm eklenebilir.")));
    }
    let id = insert_growth_row(&tx, child_id, &g, &now_iso(), None)?;
    let out = get_growth(&tx, id)?;
    tx.commit()?;
    Ok(out)
}

pub fn update_growth(conn: &mut Connection, id: i64, i: &GrowthInput, today: NaiveDate) -> AppResult<Growth> {
    let tx = conn.transaction()?;
    let cur = get_growth(&tx, id)?;
    let g = clean_growth(i, child_birth(&tx, cur.child_id)?, today)?;
    write_growth_fields(&tx, id, &g)?;
    let out = get_growth(&tx, id)?;
    tx.commit()?;
    Ok(out)
}

pub fn delete_growth(conn: &Connection, id: i64) -> AppResult<()> {
    let tree = crate::sync::tree_uids(conn, "growth", id)?;
    if conn.execute("DELETE FROM growth WHERE id=?1", [id])? == 0 {
        return Err(AppError::NotFound);
    }
    crate::sync::emit_deleted(conn, &tree)?;
    Ok(())
}

// ---------- Aşı sonrası tepki günlüğü ----------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Reaction {
    pub id: i64,
    pub uid: String,
    pub child_id: i64,
    pub dose_id: Option<i64>,
    pub observed_on: String,
    /// Ateş, 10 ile çarpılmış (36,8 °C = 368).
    pub fever_c10: Option<i64>,
    /// Beyaz listedeki belirti kodları: ates, kizariklik, sislik, huzursuzluk, uyku, istahsizlik, kusma, dokuntu, diger.
    pub symptoms: Vec<String>,
    pub note: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReactionInput {
    pub dose_id: Option<i64>,
    pub observed_on: String,
    pub fever_c10: Option<i64>,
    #[serde(default)]
    pub symptoms: Vec<String>,
    pub note: Option<String>,
}

pub(crate) struct CleanReaction {
    pub dose_id: Option<i64>,
    pub observed_on: String,
    pub fever_c10: Option<i64>,
    pub symptoms: String,
    pub note: Option<String>,
}

const REACTION_COLS: &str = "id,uid,child_id,dose_id,observed_on,fever_c10,symptoms,note,created_at,updated_at";

fn reaction_from_row(r: &Row) -> rusqlite::Result<Reaction> {
    Ok(Reaction {
        id: r.get(0)?,
        uid: r.get(1)?,
        child_id: r.get(2)?,
        dose_id: r.get(3)?,
        observed_on: r.get(4)?,
        fever_c10: r.get(5)?,
        symptoms: v::split_symptoms(&r.get::<_, String>(6)?),
        note: r.get(7)?,
        created_at: r.get(8)?,
        updated_at: r.get(9)?,
    })
}

/// Tepki girdisini doğrular. `dose_id` çözümlemesini (çocuğa ait mi) çağıran yapar.
pub(crate) fn clean_reaction(i: &ReactionInput, birth: NaiveDate, today: NaiveDate) -> AppResult<CleanReaction> {
    let on = v::date_in_life(&i.observed_on, "Gözlem tarihi", birth, today)?;
    let fever = v::fever_c10(i.fever_c10)?;
    let symptoms = v::symptoms(&i.symptoms)?;
    let note = v::optional_text(&i.note, "Not", v::NOTE_MAX, true)?;
    if fever.is_none() && symptoms.is_empty() && note.is_none() {
        return Err(AppError::validation("Ateş, belirti ya da not girin."));
    }
    Ok(CleanReaction { dose_id: i.dose_id, observed_on: v::iso(on), fever_c10: fever, symptoms, note })
}

fn check_reaction_dose(conn: &Connection, child_id: i64, dose_id: Option<i64>) -> AppResult<()> {
    if let Some(d) = dose_id {
        let owner: Option<i64> = conn
            .query_row("SELECT child_id FROM doses WHERE id=?1", [d], |r| r.get(0))
            .optional()?;
        if owner != Some(child_id) {
            return Err(AppError::validation("Seçilen aşı bu çocuğa ait değil."));
        }
    }
    Ok(())
}

// Yazma noktası (eşitleme kancası): tepki kaydı eklemenin tek yolu.
pub(crate) fn insert_reaction_row(
    conn: &Connection,
    child_id: i64,
    x: &CleanReaction,
    created_at: &str,
    uid: Option<&str>,
) -> AppResult<i64> {
    let uid = uid.map(String::from).unwrap_or_else(crate::db::new_uid);
    conn.execute(
        "INSERT INTO reactions (uid,child_id,dose_id,observed_on,fever_c10,symptoms,note,created_at,updated_at)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![uid, child_id, x.dose_id, x.observed_on, x.fever_c10, x.symptoms, x.note, created_at, now_iso()],
    )?;
    let id = conn.last_insert_rowid();
    crate::sync::after_write(conn, "reactions", id, None)?;
    Ok(id)
}

// Yazma noktası: tepki kaydı güncellemenin tek yolu.
pub(crate) fn write_reaction_fields(conn: &Connection, id: i64, x: &CleanReaction) -> AppResult<usize> {
    let before = crate::sync::snap(conn, "reactions", id)?;
    let n = conn.execute(
        "UPDATE reactions SET dose_id=?1,observed_on=?2,fever_c10=?3,symptoms=?4,note=?5,updated_at=?6 WHERE id=?7",
        params![x.dose_id, x.observed_on, x.fever_c10, x.symptoms, x.note, now_iso(), id],
    )?;
    crate::sync::after_write(conn, "reactions", id, before)?;
    Ok(n)
}

pub fn list_reactions(conn: &Connection, child_id: i64) -> AppResult<Vec<Reaction>> {
    get_child(conn, child_id)?;
    let mut st = conn.prepare(&format!(
        "SELECT {REACTION_COLS} FROM reactions WHERE child_id=?1 ORDER BY observed_on DESC, id DESC"
    ))?;
    let rows = st.query_map([child_id], reaction_from_row)?.collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn get_reaction(conn: &Connection, id: i64) -> AppResult<Reaction> {
    Ok(conn.query_row(&format!("SELECT {REACTION_COLS} FROM reactions WHERE id=?1"), [id], reaction_from_row)?)
}

pub fn add_reaction(conn: &mut Connection, child_id: i64, i: &ReactionInput, today: NaiveDate) -> AppResult<Reaction> {
    let tx = conn.transaction()?;
    let x = clean_reaction(i, child_birth(&tx, child_id)?, today)?;
    check_reaction_dose(&tx, child_id, x.dose_id)?;
    let n: i64 = tx.query_row("SELECT count(*) FROM reactions WHERE child_id=?1", [child_id], |r| r.get(0))?;
    if n >= MAX_REACTIONS_PER_CHILD {
        return Err(AppError::validation(format!("Bir çocuğa en fazla {MAX_REACTIONS_PER_CHILD} tepki kaydı eklenebilir.")));
    }
    let id = insert_reaction_row(&tx, child_id, &x, &now_iso(), None)?;
    let out = get_reaction(&tx, id)?;
    tx.commit()?;
    Ok(out)
}

pub fn update_reaction(conn: &mut Connection, id: i64, i: &ReactionInput, today: NaiveDate) -> AppResult<Reaction> {
    let tx = conn.transaction()?;
    let cur = get_reaction(&tx, id)?;
    let x = clean_reaction(i, child_birth(&tx, cur.child_id)?, today)?;
    check_reaction_dose(&tx, cur.child_id, x.dose_id)?;
    write_reaction_fields(&tx, id, &x)?;
    let out = get_reaction(&tx, id)?;
    tx.commit()?;
    Ok(out)
}

pub fn delete_reaction(conn: &Connection, id: i64) -> AppResult<()> {
    let tree = crate::sync::tree_uids(conn, "reactions", id)?;
    if conn.execute("DELETE FROM reactions WHERE id=?1", [id])? == 0 {
        return Err(AppError::NotFound);
    }
    crate::sync::emit_deleted(conn, &tree)?;
    Ok(())
}

// ---------- Fotoğraflar (yalnızca üst veri; dosya işlemleri photos.rs'te) ----------

pub const MAX_PHOTOS_PER_CHILD: i64 = 200;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Photo {
    pub id: i64,
    pub uid: String,
    pub child_id: i64,
    pub dose_id: Option<i64>,
    /// 'kart' | 'etiket' (dose_id zorunlu) | 'profil' (çocuk başına tek).
    pub kind: String,
    pub taken_on: String,
    pub sort_order: i64,
    pub note: Option<String>,
    /// Ana dosyanın SHA-256 değeri (küçük harfli onaltılık).
    pub sha256: String,
    pub file_name: String,
    pub sync_file_name: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Dosyaları yazılmış bir fotoğrafın veritabanı kaydı için gereken bilgiler.
pub struct PhotoFiles {
    pub sha256: String,
    pub file_name: String,
    pub sync_file_name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PhotoUpdate {
    /// `None` = değişmez; boş metin = notu sil.
    pub note: Option<String>,
    pub taken_on: Option<String>,
    pub sort_order: Option<i64>,
}

pub(crate) struct CleanPhoto {
    pub dose_id: Option<i64>,
    pub kind: &'static str,
    pub taken_on: String,
    pub sort_order: i64,
    pub note: Option<String>,
}

const PHOTO_COLS: &str = "id,uid,child_id,dose_id,kind,taken_on,sort_order,note,sha256,file_name,sync_file_name,created_at,updated_at";

fn photo_from_row(r: &Row) -> rusqlite::Result<Photo> {
    Ok(Photo {
        id: r.get(0)?,
        uid: r.get(1)?,
        child_id: r.get(2)?,
        dose_id: r.get(3)?,
        kind: r.get(4)?,
        taken_on: r.get(5)?,
        sort_order: r.get(6)?,
        note: r.get(7)?,
        sha256: r.get(8)?,
        file_name: r.get(9)?,
        sync_file_name: r.get(10)?,
        created_at: r.get(11)?,
        updated_at: r.get(12)?,
    })
}

/// Tür/doz kuralı: etiket için doz zorunlu ve çocuğa ait; profil için doz olmaz.
pub(crate) fn check_photo_link(conn: &Connection, child_id: i64, kind: &str, dose_id: Option<i64>) -> AppResult<()> {
    match (kind, dose_id) {
        ("etiket", None) => Err(AppError::validation("Etiket fotoğrafı için bir aşı seçilmelidir.")),
        ("profil", Some(_)) => Err(AppError::validation("Profil fotoğrafı bir aşıya bağlanamaz.")),
        (_, Some(_)) => check_reaction_dose(conn, child_id, dose_id),
        _ => Ok(()),
    }
}

// Yazma noktası (eşitleme kancası): fotoğraf kaydı eklemenin tek yolu.
pub(crate) fn insert_photo_row(
    conn: &Connection,
    child_id: i64,
    p: &CleanPhoto,
    f: &PhotoFiles,
    created_at: &str,
    uid: Option<&str>,
) -> AppResult<i64> {
    let uid = uid.map(String::from).unwrap_or_else(crate::db::new_uid);
    conn.execute(
        "INSERT INTO photos (uid,child_id,dose_id,kind,taken_on,sort_order,note,sha256,file_name,sync_file_name,created_at,updated_at)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
        params![uid, child_id, p.dose_id, p.kind, p.taken_on, p.sort_order, p.note, f.sha256, f.file_name, f.sync_file_name, created_at, now_iso()],
    )?;
    let id = conn.last_insert_rowid();
    crate::sync::after_write(conn, "photos", id, None)?;
    Ok(id)
}

// Yazma noktası: fotoğraf üst verisi güncellemenin tek yolu (dosyalar değişmez).
pub(crate) fn write_photo_fields(conn: &Connection, id: i64, taken_on: &str, sort_order: i64, note: Option<&str>) -> AppResult<()> {
    let before = crate::sync::snap(conn, "photos", id)?;
    conn.execute(
        "UPDATE photos SET taken_on=?1,sort_order=?2,note=?3,updated_at=?4 WHERE id=?5",
        params![taken_on, sort_order, note, now_iso(), id],
    )?;
    crate::sync::after_write(conn, "photos", id, before)?;
    Ok(())
}

// Yazma noktası: fotoğraf silmenin tek yolu.
pub(crate) fn remove_photo_row(conn: &Connection, id: i64) -> AppResult<()> {
    let tree = crate::sync::tree_uids(conn, "photos", id)?;
    conn.execute("DELETE FROM photos WHERE id=?1", [id])?;
    crate::sync::emit_deleted(conn, &tree)?;
    Ok(())
}

pub fn list_photos(conn: &Connection, child_id: i64) -> AppResult<Vec<Photo>> {
    get_child(conn, child_id)?;
    let mut st = conn.prepare(&format!(
        "SELECT {PHOTO_COLS} FROM photos WHERE child_id=?1 ORDER BY sort_order, taken_on, id"
    ))?;
    let rows = st.query_map([child_id], photo_from_row)?.collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn get_photo(conn: &Connection, id: i64) -> AppResult<Photo> {
    Ok(conn.query_row(&format!("SELECT {PHOTO_COLS} FROM photos WHERE id=?1"), [id], photo_from_row)?)
}

/// (ana, eşitleme) dosya adları: çocuk silinmeden önce okunur.
pub fn photo_files_of_child(conn: &Connection, child_id: i64) -> AppResult<Vec<String>> {
    let mut st = conn.prepare("SELECT file_name,sync_file_name FROM photos WHERE child_id=?1")?;
    let rows = st
        .query_map([child_id], |r| Ok([r.get::<_, String>(0)?, r.get::<_, String>(1)?]))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows.into_iter().flatten().collect())
}

pub fn all_photo_files(conn: &Connection) -> AppResult<std::collections::HashSet<String>> {
    let mut st = conn.prepare("SELECT file_name,sync_file_name FROM photos")?;
    let rows = st
        .query_map([], |r| Ok([r.get::<_, String>(0)?, r.get::<_, String>(1)?]))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows.into_iter().flatten().collect())
}

/// Fotoğraf kaydı ekler (dosyalar önceden yazılmış). 'profil' ise eski profil kaydı silinir.
/// Dönen liste: artık gereksiz kalan (eski profil) dosya adları; çağıran siler.
pub fn add_photo(
    conn: &mut Connection,
    child_id: i64,
    kind: &str,
    dose_id: Option<i64>,
    taken_on: Option<&str>,
    f: &PhotoFiles,
    today: NaiveDate,
) -> AppResult<(Photo, Vec<String>)> {
    let kind = v::photo_kind(kind)?;
    let tx = conn.transaction()?;
    let birth = child_birth(&tx, child_id)?;
    let on = match taken_on {
        Some(s) if !s.is_empty() => v::iso(v::date_in_life(s, "Çekim tarihi", birth, today)?),
        _ => v::iso(today.max(birth)),
    };
    check_photo_link(&tx, child_id, kind, dose_id)?;
    let n: i64 = tx.query_row("SELECT count(*) FROM photos WHERE child_id=?1", [child_id], |r| r.get(0))?;
    if n >= MAX_PHOTOS_PER_CHILD {
        return Err(AppError::validation(format!("Bir çocuğa en fazla {MAX_PHOTOS_PER_CHILD} fotoğraf eklenebilir.")));
    }
    let mut replaced = vec![];
    if kind == "profil" {
        let old: Vec<(i64, String, String)> = {
            let mut st = tx.prepare("SELECT id,file_name,sync_file_name FROM photos WHERE child_id=?1 AND kind='profil'")?;
            let rows = st
                .query_map([child_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect::<Result<Vec<_>, _>>()?;
            rows
        };
        for (id, a, b) in old {
            remove_photo_row(&tx, id)?;
            replaced.extend([a, b]);
        }
    }
    let sort: i64 = tx.query_row("SELECT COALESCE(MAX(sort_order),-1)+1 FROM photos WHERE child_id=?1", [child_id], |r| r.get(0))?;
    let clean = CleanPhoto { dose_id, kind, taken_on: on, sort_order: sort, note: None };
    let id = insert_photo_row(&tx, child_id, &clean, f, &now_iso(), None)?;
    let out = get_photo(&tx, id)?;
    tx.commit()?;
    Ok((out, replaced))
}

pub fn update_photo(conn: &mut Connection, id: i64, u: &PhotoUpdate, today: NaiveDate) -> AppResult<Photo> {
    let tx = conn.transaction()?;
    let cur = get_photo(&tx, id)?;
    let birth = child_birth(&tx, cur.child_id)?;
    let on = match &u.taken_on {
        Some(s) => v::iso(v::date_in_life(s, "Çekim tarihi", birth, today)?),
        None => cur.taken_on.clone(),
    };
    let note = match &u.note {
        Some(_) => v::optional_text(&u.note, "Not", v::NOTE_MAX, true)?,
        None => cur.note.clone(),
    };
    let sort = u.sort_order.unwrap_or(cur.sort_order);
    if !(0..=100_000).contains(&sort) {
        return Err(AppError::validation("Geçersiz sıra değeri."));
    }
    write_photo_fields(&tx, id, &on, sort, note.as_deref())?;
    let out = get_photo(&tx, id)?;
    tx.commit()?;
    Ok(out)
}

/// Kaydı siler; silinecek dosya adlarını (ana + eşitleme) döner.
pub fn delete_photo(conn: &mut Connection, id: i64) -> AppResult<Vec<String>> {
    let tx = conn.transaction()?;
    let p = get_photo(&tx, id)?;
    remove_photo_row(&tx, id)?;
    tx.commit()?;
    Ok(vec![p.file_name, p.sync_file_name])
}

// ---------- Ayarlar ----------

pub const SETTING_KEYS: [&str; 11] = [
    "reminder_days_before",
    "reminder_hour",
    "overdue_repeat_days",
    "theme",
    "lock_enabled",
    "notify_hide_content",
    "alarm_enabled",
    "grip_hatirlatma",
    "takvim_guncelleme_ozeti",
    "takvim_bildirim_surum",
    "dil",
];

pub fn setting_default(key: &str) -> &'static str {
    match key {
        "reminder_days_before" => "3",
        "reminder_hour" => "10",
        "overdue_repeat_days" => "7",
        "theme" => "system",
        "dil" => "tr",
        "takvim_bildirim_surum" => "", // "<sürüm>|<bildirim zamanı unix>"; aynı sürüm için tekrar bildirilmez
        "takvim_guncelleme_ozeti" => "", // JSON; boşsa gösterilecek güncelleme yok
        "grip_hatirlatma" => "1", // yıllık grip hatırlatması (1 Ekim) varsayılan açık
        _ => "0", // lock_enabled, notify_hide_content, alarm_enabled
    }
}

/// Anahtar beyaz listede mi ve değer geçerli mi; normalize edilmiş değeri döner.
pub fn validate_setting(key: &str, value: &str) -> AppResult<String> {
    let bad = || AppError::validation("Geçersiz ayar değeri.");
    let int_in = |lo: i64, hi: i64| -> AppResult<String> {
        let n: i64 = value.trim().parse().map_err(|_| bad())?;
        if (lo..=hi).contains(&n) { Ok(n.to_string()) } else { Err(bad()) }
    };
    match key {
        "reminder_days_before" => int_in(0, 30),
        "reminder_hour" => int_in(0, 23),
        "overdue_repeat_days" => int_in(0, 30),
        "dil" => match value {
            "tr" | "en" | "ar" => Ok(value.to_string()),
            _ => Err(bad()),
        },
        "theme" => match value {
            "system" | "light" | "dark" => Ok(value.to_string()),
            _ => Err(bad()),
        },
        "takvim_bildirim_surum" => {
            let ok = value.len() <= 64 && value.chars().all(|c| c.is_ascii_alphanumeric() || "._|:+-".contains(c));
            if ok { Ok(value.to_string()) } else { Err(bad()) }
        }
        "takvim_guncelleme_ozeti" => {
            // boş ya da en çok 100 KB'lık geçerli bir JSON nesnesi
            if value.is_empty() {
                return Ok(String::new());
            }
            let ok = value.len() <= 100_000
                && serde_json::from_str::<serde_json::Value>(value).is_ok_and(|j| j.is_object());
            if ok { Ok(value.to_string()) } else { Err(bad()) }
        }
        "lock_enabled" | "notify_hide_content" | "alarm_enabled" | "grip_hatirlatma" => match value {
            "0" | "1" => Ok(value.to_string()),
            _ => Err(bad()),
        },
        _ => Err(AppError::validation("Bilinmeyen ayar anahtarı.")),
    }
}

pub fn get_settings(conn: &Connection) -> AppResult<BTreeMap<String, String>> {
    let mut m: BTreeMap<String, String> = SETTING_KEYS
        .iter()
        .map(|k| (k.to_string(), setting_default(k).to_string()))
        .collect();
    let mut st = conn.prepare("SELECT key,value FROM settings")?;
    let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    for row in rows {
        let (k, val) = row?;
        // Beyaz liste dışı ya da bozuk değerler yok sayılır.
        if SETTING_KEYS.contains(&k.as_str()) && validate_setting(&k, &val).is_ok() {
            m.insert(k, val);
        }
    }
    Ok(m)
}

pub fn set_setting(conn: &Connection, key: &str, value: &str) -> AppResult<()> {
    let val = validate_setting(key, value)?;
    conn.execute(
        "INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
        params![key, val],
    )?;
    Ok(())
}

// ---------- Bildirimler için okuma ----------

#[derive(Debug, Clone)]
pub struct NotifDose {
    pub child_id: i64,
    pub child_name: String,
    pub vaccine_code: String,
    pub custom_name: Option<String>,
    pub dose_label: String,
    pub due_date: NaiveDate,
}

pub fn pending_for_notifications(conn: &Connection) -> AppResult<Vec<NotifDose>> {
    let mut st = conn.prepare(
        "SELECT d.child_id,c.name,d.vaccine_code,d.custom_name,d.dose_label,d.due_date
         FROM doses d JOIN children c ON c.id=d.child_id
         WHERE d.status IN ('planned','postponed')
         ORDER BY d.due_date, d.child_id, d.id LIMIT 5000",
    )?;
    let rows = st.query_map([], |r| {
        Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get::<_, String>(5)?))
    })?;
    let mut out = vec![];
    for row in rows {
        let (child_id, child_name, vaccine_code, custom_name, dose_label, due) = row?;
        out.push(NotifDose {
            child_id,
            child_name,
            vaccine_code,
            custom_name,
            dose_label,
            due_date: v::parse_date(&due, "Vade tarihi")?,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_memory;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }
    fn input(name: &str, birth: &str) -> ChildInput {
        ChildInput { name: name.into(), birth_date: birth.into(), gender: Some("k".into()), color: 3, photo_path: None, country: None }
    }

    #[test]
    fn contacts_crud_and_doctor_link() {
        let mut c = open_memory();
        let ch = add_child(&mut c, &input("Defne", "2025-06-15"), false, d(2026, 6, 1)).unwrap();
        assert_eq!(ch.doctor_id, None);
        let ci = ContactInput {
            name: " Dr. Ayşe ".into(),
            role: "aile_hekimi".into(),
            phone: Some("0532 123 45 67".into()),
            email: Some("ayse@hastane.com".into()),
            note: Some("".into()),
        };
        let k = add_contact(&mut c, &ci).unwrap();
        assert_eq!((k.name.as_str(), k.phone.as_deref(), k.note.as_deref()), ("Dr. Ayşe", Some("+905321234567"), None));
        set_child_doctor(&c, ch.id, Some(k.id)).unwrap();
        assert_eq!(list_children(&c).unwrap()[0].doctor_id, Some(k.id));
        assert!(matches!(set_child_doctor(&c, ch.id, Some(999)), Err(AppError::NotFound)));
        assert!(matches!(set_child_doctor(&c, 999, None), Err(AppError::NotFound)));
        let mut bad = ci.clone();
        bad.role = "x".into();
        assert!(add_contact(&mut c, &bad).is_err());
        bad = ci.clone();
        bad.phone = Some("12".into());
        assert!(update_contact(&mut c, k.id, &bad).is_err());
        bad = ci.clone();
        bad.note = Some("a".repeat(201));
        assert!(add_contact(&mut c, &bad).is_err());
        let mut up = ci.clone();
        up.role = "cocuk_doktoru".into();
        assert_eq!(update_contact(&mut c, k.id, &up).unwrap().role, "cocuk_doktoru");
        assert!(matches!(update_contact(&mut c, 999, &up), Err(AppError::NotFound)));
        delete_contact(&c, k.id).unwrap();
        assert_eq!(list_children(&c).unwrap()[0].doctor_id, None);
        assert!(matches!(delete_contact(&c, k.id), Err(AppError::NotFound)));
    }

    #[test]
    fn add_child_generates_20_doses() {
        let mut c = open_memory();
        let ch = add_child(&mut c, &input("Defne", "2025-06-15"), false, d(2026, 1, 1)).unwrap();
        let doses = list_doses(&c, ch.id).unwrap();
        assert_eq!(doses.len(), 20);
        assert!(doses.iter().all(|x| x.status == "planned" && x.done_date.is_none()));
    }

    #[test]
    fn mark_past_done() {
        let mut c = open_memory();
        let today = d(2026, 1, 1);
        let ch = add_child(&mut c, &input("Defne", "2025-06-15"), true, today).unwrap();
        let doses = list_doses(&c, ch.id).unwrap();
        for x in &doses {
            if x.due_date.as_str() <= "2026-01-01" {
                assert_eq!(x.status, "done");
                assert_eq!(x.done_date.as_deref(), Some(x.due_date.as_str()));
            } else {
                assert_eq!(x.status, "planned");
            }
        }
        assert!(doses.iter().filter(|x| x.status == "done").count() >= 4);
    }

    #[test]
    fn validation_errors() {
        let mut c = open_memory();
        let t = d(2026, 1, 1);
        assert!(add_child(&mut c, &input("", "2020-01-01"), false, t).is_err());
        assert!(add_child(&mut c, &input(&"a".repeat(61), "2020-01-01"), false, t).is_err());
        assert!(add_child(&mut c, &input("A", "2026-01-02"), false, t).is_err()); // gelecek
        assert!(add_child(&mut c, &input("A", "1899-01-01"), false, t).is_err());
        let mut bad = input("A", "2020-01-01");
        bad.gender = Some("x".into());
        assert!(add_child(&mut c, &bad, false, t).is_err());
        // cinsiyet zorunlu: Kız ya da Erkek
        bad.gender = None;
        assert!(add_child(&mut c, &bad, false, t).is_err());
        bad.gender = Some("".into());
        assert!(add_child(&mut c, &bad, false, t).is_err());
        assert!(list_children(&c).unwrap().is_empty());
    }

    #[test]
    fn enabiz_import_old_schedule_child() {
        use crate::enabiz::{self, ImportItem};
        let mut c = open_memory();
        let t = d(2026, 12, 4);
        let ch = add_child(&mut c, &input("Emir", "2012-11-28"), false, t).unwrap();
        let card = enabiz::parse_text(
            "Adı Soyadı: X Y Doğum Tarihi: 28.11.2012 Yaş Hep-B ✓ 1.Doz 28.11.2012 ✓ 2.Doz 28.12.2012 \
             KPA ✓ 1.Doz 27.01.2013 ✓ 6.Rapel 03.12.2013 DaBT-İPA-HİB ✓ 1.Doz 27.01.2013 Td ! 6.Rapel 25.11.2025",
        );
        let p = enabiz::preview(&card, d(2012, 11, 28), &list_doses(&c, ch.id).unwrap(), t).unwrap();
        assert!(p.birth_matches);
        assert_eq!(p.pending.len(), 1);
        let acts: Vec<(&str, &str, &str)> = p.items.iter().map(|i| (i.vaccine_code.as_str(), i.label.as_str(), i.action.as_str())).collect();
        assert_eq!(acts, vec![
            ("HEPB", "1. doz", "mark"), (CUSTOM_CODE, "2. doz", "custom"),
            ("KPA", "1. doz", "mark"), ("KPA", "Rapel", "mark"), ("ALTILI", "1. doz", "mark"),
        ]);
        let items: Vec<ImportItem> = p.items.iter().map(|i| ImportItem {
            dose_id: i.dose_id, name: i.name.clone(), label: i.label.clone(), date: i.date.clone(),
        }).collect();
        assert_eq!(enabiz::apply(&mut c, ch.id, &items, Some("e-Nabız"), t).unwrap(), 5);
        let doses = list_doses(&c, ch.id).unwrap();
        let hb2 = doses.iter().find(|x| x.is_custom && x.dose_label == "2. doz").unwrap();
        assert_eq!((hb2.status.as_str(), hb2.done_date.as_deref(), hb2.note.as_deref()), ("done", Some("2012-12-28"), Some("e-Nabız")));
        let kpa = doses.iter().find(|x| x.vaccine_code == "KPA" && x.dose_label == "Rapel").unwrap();
        assert_eq!(kpa.done_date.as_deref(), Some("2013-12-03"));
        // yeniden aktarma: hepsi "same", yeni doz eklenmez
        let p2 = enabiz::preview(&card, d(2012, 11, 28), &doses, t).unwrap();
        assert!(p2.items.iter().all(|i| i.action == "same"), "{:?}", p2.items);
        // başka çocuğun dozu reddedilir
        let other = add_child(&mut c, &input("Ece", "2019-01-01"), false, t).unwrap();
        let bad = vec![ImportItem { dose_id: Some(kpa.id), name: "KPA".into(), label: "Rapel".into(), date: "2020-01-01".into() }];
        assert!(enabiz::apply(&mut c, other.id, &bad, None, t).is_err());
        // gelecek tarih reddedilir
        let fut = vec![ImportItem { dose_id: None, name: "X".into(), label: "1. doz".into(), date: "2027-01-01".into() }];
        assert!(enabiz::apply(&mut c, ch.id, &fut, None, t).is_err());
    }

    #[test]
    fn update_dose_and_bulk() {
        let mut c = open_memory();
        let t = d(2026, 1, 1);
        let ch = add_child(&mut c, &input("Ali", "2025-06-15"), false, t).unwrap();
        let doses = list_doses(&c, ch.id).unwrap();
        let u = DoseUpdate { status: "done".into(), done_date: Some("2025-06-20".into()), due_date: None,
            place: Some("ASM".into()), lot_no: Some("L1".into()), note: None };
        let r = update_dose(&mut c, doses[0].id, &u, t).unwrap();
        assert_eq!(r.status, "done");
        assert_eq!(r.place.as_deref(), Some("ASM"));
        // gelecek tarih / doğumdan önce / geçersiz status
        let mut bad = u.clone();
        bad.done_date = Some("2026-02-01".into());
        assert!(update_dose(&mut c, doses[1].id, &bad, t).is_err());
        bad.done_date = Some("2025-06-01".into());
        assert!(update_dose(&mut c, doses[1].id, &bad, t).is_err());
        bad.status = "weird".into();
        assert!(update_dose(&mut c, doses[1].id, &bad, t).is_err());
        let mut early = u.clone();
        early.status = "postponed".into();
        early.done_date = None;
        early.due_date = Some("2025-06-01".into());
        assert!(update_dose(&mut c, doses[1].id, &early, t).is_err());
        // geri alma
        let undo = DoseUpdate { status: "planned".into(), done_date: Some("2025-06-20".into()), due_date: None, place: None, lot_no: None, note: None };
        let r = update_dose(&mut c, doses[0].id, &undo, t).unwrap();
        assert!(r.done_date.is_none());
        // toplu
        let ids: Vec<i64> = doses.iter().take(3).map(|x| x.id).collect();
        assert_eq!(bulk_mark(&mut c, &ids, "done", None, t).unwrap(), 3);
        assert!(bulk_mark(&mut c, &[], "done", None, t).is_err());
        assert!(bulk_mark(&mut c, &[999999], "done", None, t).is_err());
    }

    #[test]
    fn custom_dose_summary_and_cascade() {
        let mut c = open_memory();
        let t = d(2026, 1, 1);
        let ch = add_child(&mut c, &input("Zeynep", "2025-11-01"), false, t).unwrap();
        let cd = add_custom_dose(&mut c, ch.id, &CustomDoseInput {
            name: "Rotavirüs".into(), dose_label: "1. doz".into(), due_date: "2026-01-05".into(), note: None }).unwrap();
        assert!(cd.is_custom);
        assert_eq!(cd.vaccine_name, "Rotavirüs");
        let s = summary(&c, 7, t).unwrap();
        assert!(s.overdue.iter().all(|x| x.days_left < 0));
        assert!(s.upcoming.iter().any(|x| x.dose.id == cd.id && x.days_left == 4));
        assert!(summary(&c, -1, t).is_err());
        delete_child(&c, ch.id).unwrap();
        assert!(list_doses(&c, ch.id).is_err());
        let n: i64 = c.query_row("SELECT count(*) FROM doses", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 0);
    }

    #[test]
    fn birth_change_recomputes_planned() {
        let mut c = open_memory();
        let t = d(2026, 1, 1);
        let ch = add_child(&mut c, &input("Ali", "2025-06-15"), false, t).unwrap();
        update_child(&mut c, ch.id, &input("Ali", "2025-06-20"), t).unwrap();
        let doses = list_doses(&c, ch.id).unwrap();
        assert_eq!(doses[0].due_date, "2025-06-20");
        assert_eq!(doses.len(), 20);
    }

    #[test]
    fn settings_whitelist() {
        let c = open_memory();
        assert!(set_setting(&c, "evil", "1").is_err());
        assert!(set_setting(&c, "reminder_hour", "24").is_err());
        assert!(set_setting(&c, "theme", "neon").is_err());
        set_setting(&c, "reminder_hour", "9").unwrap();
        set_setting(&c, "theme", "dark").unwrap();
        let s = get_settings(&c).unwrap();
        assert_eq!(s["reminder_hour"], "9");
        assert_eq!(s["theme"], "dark");
        assert_eq!(s["reminder_days_before"], "3");
        assert_eq!(s["overdue_repeat_days"], "7");
        assert_eq!(s["notify_hide_content"], "0");
        assert!(set_setting(&c, "notify_hide_content", "2").is_err());
    }

    fn dose_by<'a>(doses: &'a [Dose], code: &str, label: &str) -> &'a Dose {
        doses.iter().find(|x| x.vaccine_code == code && x.dose_label == label).unwrap()
    }
    fn done(date: &str) -> DoseUpdate {
        DoseUpdate { status: "done".into(), done_date: Some(date.into()), due_date: None, place: None, lot_no: None, note: None }
    }
    fn planned_up() -> DoseUpdate {
        DoseUpdate { status: "planned".into(), done_date: None, due_date: None, place: None, lot_no: None, note: None }
    }

    #[test]
    fn catchup_shifts_chain_and_reverts() {
        let mut c = open_memory();
        let t = d(2027, 6, 1);
        let ch = add_child(&mut c, &input("Ali", "2025-01-31"), false, t).unwrap();
        let doses = list_doses(&c, ch.id).unwrap();
        assert!(doses.iter().all(|x| !x.shifted && !x.uid.is_empty()));
        let a1 = dose_by(&doses, "ALTILI", "1. doz").id;
        let a2 = dose_by(&doses, "ALTILI", "2. doz").id;
        let base2 = dose_by(&doses, "ALTILI", "2. doz").due_date.clone();
        let base3 = dose_by(&doses, "ALTILI", "3. doz").due_date.clone();
        // 1. doz 4. aydan sonra (15 Ağustos 2025) yapıldı: 2. doz 12 Eylül'e, 3. doz zincirle 10 Ekim'e kayar.
        update_dose(&mut c, a1, &done("2025-08-15"), t).unwrap();
        let doses = list_doses(&c, ch.id).unwrap();
        let (x2, x3) = (dose_by(&doses, "ALTILI", "2. doz"), dose_by(&doses, "ALTILI", "3. doz"));
        assert_eq!((x2.due_date.as_str(), x2.shifted), ("2025-09-12", true));
        assert_eq!((x3.due_date.as_str(), x3.shifted), ("2025-10-10", true));
        assert!(!dose_by(&doses, "KPA", "2. doz").shifted);
        assert_eq!(get_dose(&c, a2).unwrap().due_date, "2025-09-12");
        // Rapel (taban 31 Tem 2026): 10 Ekim 2025 + 180 gün = 8 Nis 2026 -> kayma yok
        assert!(!dose_by(&doses, "ALTILI", "Rapel").shifted);
        // özet de shifted taşır
        let s = summary(&c, 3650, t).unwrap();
        assert!(s.overdue.iter().any(|v| v.dose.id == a2 && v.dose.shifted));
        // geri alma: eski vadelere döner
        update_dose(&mut c, a1, &planned_up(), t).unwrap();
        let doses = list_doses(&c, ch.id).unwrap();
        assert_eq!(dose_by(&doses, "ALTILI", "2. doz").due_date, base2);
        assert_eq!(dose_by(&doses, "ALTILI", "3. doz").due_date, base3);
        assert!(doses.iter().all(|x| !x.shifted));
        // done_date değişince yeniden hesaplanır
        update_dose(&mut c, a1, &done("2025-08-15"), t).unwrap();
        update_dose(&mut c, a1, &done("2025-09-01"), t).unwrap();
        assert_eq!(get_dose(&c, a2).unwrap().due_date, "2025-09-29");
    }

    #[test]
    fn catchup_bulk_birth_change_and_postponed() {
        let mut c = open_memory();
        let t = d(2027, 6, 1);
        let ch = add_child(&mut c, &input("Ali", "2025-01-10"), false, t).unwrap();
        let doses = list_doses(&c, ch.id).unwrap();
        let ek = dose_by(&doses, "KKK", "Ek doz").id;
        let k1 = dose_by(&doses, "KKK", "1. doz").id;
        // toplu: Ek doz 20 Ocak 2026'da yapıldı (taban 12. ay = 10 Oca 2026) -> 1. doz 17 Şubat
        assert_eq!(bulk_mark(&mut c, &[ek], "done", Some("2026-01-20"), t).unwrap(), 1);
        assert_eq!(get_dose(&c, k1).unwrap().due_date, "2026-02-17");
        assert!(get_dose(&c, k1).unwrap().shifted);
        // doğum tarihi değişti: planned doz yeniden hesaplanır, yapılan dokunulmaz
        update_child(&mut c, ch.id, &input("Ali", "2025-01-20"), t).unwrap();
        let k = get_dose(&c, k1).unwrap();
        assert_eq!(k.due_date, "2026-02-17"); // 20 Oca 2026 + 28; taban 20 Oca 2026
        assert!(k.shifted);
        assert_eq!(get_dose(&c, ek).unwrap().done_date.as_deref(), Some("2026-01-20"));
        update_child(&mut c, ch.id, &input("Ali", "2025-03-01"), t).unwrap();
        let k = get_dose(&c, k1).unwrap(); // taban 1 Mar 2026 > 17 Şub
        assert_eq!(k.due_date, "2026-03-01");
        assert!(!k.shifted);
        // ertelenen: kullanıcının tarihi korunur
        let post = DoseUpdate { status: "postponed".into(), done_date: None, due_date: Some("2026-05-01".into()), place: None, lot_no: None, note: None };
        update_dose(&mut c, k1, &post, t).unwrap();
        assert_eq!(get_dose(&c, k1).unwrap().due_date, "2026-05-01");
        assert!(!get_dose(&c, k1).unwrap().shifted);
    }

    #[test]
    fn uids_and_updated_at_everywhere() {
        let mut c = open_memory();
        let t = d(2026, 6, 1);
        let ch = add_child(&mut c, &input("Ali", "2025-01-31"), false, t).unwrap();
        assert!(crate::db::is_valid_uid(&ch.uid) && !ch.updated_at.is_empty());
        let doses = list_doses(&c, ch.id).unwrap();
        let uids: std::collections::HashSet<_> = doses.iter().map(|x| x.uid.clone()).collect();
        assert_eq!(uids.len(), 20);
        let cd = add_custom_dose(&mut c, ch.id, &CustomDoseInput { name: "X".into(), dose_label: "1".into(), due_date: "2026-07-01".into(), note: None }).unwrap();
        assert!(crate::db::is_valid_uid(&cd.uid));
        let k = add_contact(&mut c, &ContactInput { name: "Dr".into(), role: "diger".into(), phone: None, email: None, note: None }).unwrap();
        assert!(crate::db::is_valid_uid(&k.uid));
        // updated_at güncellenir
        c.execute("UPDATE contacts SET updated_at='2000-01-01T00:00:00Z'", []).unwrap();
        let k2 = update_contact(&mut c, k.id, &ContactInput { name: "Dr2".into(), role: "diger".into(), phone: None, email: None, note: None }).unwrap();
        assert!(k2.updated_at.as_str() > "2000-01-01T00:00:00Z");
        assert_eq!(k2.uid, k.uid);
    }

    #[test]
    fn catchup_cascades_from_altili_to_dabtipa() {
        let mut c = open_memory();
        let t = d(2030, 1, 1);
        let ch = add_child(&mut c, &input("Ali", "2025-01-10"), false, t).unwrap();
        let doses = list_doses(&c, ch.id).unwrap();
        let rapel = dose_by(&doses, "ALTILI", "Rapel").id;
        let dabt = dose_by(&doses, "DABTIPA", "Rapel").id;
        assert_eq!(get_dose(&c, dabt).unwrap().due_date, "2029-01-10");
        update_dose(&mut c, rapel, &done("2029-01-01"), t).unwrap();
        let x = get_dose(&c, dabt).unwrap();
        assert_eq!((x.due_date.as_str(), x.shifted), ("2029-06-30", true));
        // ALTILI zincirinde yukarıdan gelen değişiklik de ulaşır
        update_dose(&mut c, rapel, &planned_up(), t).unwrap();
        assert_eq!(get_dose(&c, dabt).unwrap().due_date, "2029-01-10");
        let a3 = dose_by(&doses, "ALTILI", "3. doz").id;
        update_dose(&mut c, a3, &done("2028-06-01"), t).unwrap();
        assert_eq!(get_dose(&c, rapel).unwrap().due_date, "2028-11-28");
        assert_eq!(get_dose(&c, dabt).unwrap().due_date, "2029-05-27");
        assert!(get_dose(&c, dabt).unwrap().shifted);
    }

    #[test]
    fn grip_setting() {
        let c = open_memory();
        assert_eq!(get_settings(&c).unwrap()["grip_hatirlatma"], "1");
        set_setting(&c, "grip_hatirlatma", "0").unwrap();
        assert_eq!(get_settings(&c).unwrap()["grip_hatirlatma"], "0");
        assert!(set_setting(&c, "grip_hatirlatma", "2").is_err());
    }

    fn gi(on: &str, w: Option<i64>, l: Option<i64>, h: Option<i64>) -> GrowthInput {
        GrowthInput { measured_on: on.into(), weight_g: w, length_mm: l, head_mm: h, note: None }
    }

    #[test]
    fn growth_crud_and_validation() {
        let mut c = open_memory();
        let t = d(2026, 1, 1);
        let ch = add_child(&mut c, &input("Ali", "2025-06-15"), false, t).unwrap();
        let g = add_growth(&mut c, ch.id, &gi("2025-09-15", Some(6500), Some(620), None), t).unwrap();
        assert_eq!((g.weight_g, g.length_mm, g.head_mm), (Some(6500), Some(620), None));
        assert!(crate::db::is_valid_uid(&g.uid));
        assert!(add_growth(&mut c, ch.id, &gi("2025-09-15", None, None, None), t).is_err());
        assert!(add_growth(&mut c, ch.id, &gi("2025-06-14", Some(3000), None, None), t).is_err()); // doğumdan önce
        assert!(add_growth(&mut c, ch.id, &gi("2026-01-02", Some(3000), None, None), t).is_err()); // gelecek
        assert!(add_growth(&mut c, ch.id, &gi("2025-09-15", Some(299), None, None), t).is_err());
        assert!(add_growth(&mut c, 999, &gi("2025-09-15", Some(3000), None, None), t).is_err());
        let u = update_growth(&mut c, g.id, &gi("2025-09-20", None, None, Some(420)), t).unwrap();
        assert_eq!((u.weight_g, u.head_mm, u.measured_on.as_str()), (None, Some(420), "2025-09-20"));
        assert_eq!(list_growth(&c, ch.id).unwrap().len(), 1);
        delete_growth(&c, g.id).unwrap();
        assert!(matches!(delete_growth(&c, g.id), Err(AppError::NotFound)));
        // cascade
        add_growth(&mut c, ch.id, &gi("2025-09-15", Some(6500), None, None), t).unwrap();
        delete_child(&c, ch.id).unwrap();
        let n: i64 = c.query_row("SELECT count(*) FROM growth", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 0);
    }

    #[test]
    fn reactions_crud_and_validation() {
        let mut c = open_memory();
        let t = d(2026, 1, 1);
        let ch = add_child(&mut c, &input("Ali", "2025-06-15"), false, t).unwrap();
        let other = add_child(&mut c, &input("Ayşe", "2025-06-15"), false, t).unwrap();
        let dose = list_doses(&c, ch.id).unwrap()[0].id;
        let odose = list_doses(&c, other.id).unwrap()[0].id;
        let ri = |dose_id: Option<i64>, fever: Option<i64>, sy: &[&str]| ReactionInput {
            dose_id, observed_on: "2025-08-20".into(), fever_c10: fever, symptoms: sy.iter().map(|s| s.to_string()).collect(), note: None,
        };
        let r = add_reaction(&mut c, ch.id, &ri(Some(dose), Some(385), &["kusma", "ates"]), t).unwrap();
        assert_eq!((r.fever_c10, r.symptoms.clone()), (Some(385), vec!["ates".to_string(), "kusma".to_string()]));
        assert!(add_reaction(&mut c, ch.id, &ri(Some(odose), Some(385), &[]), t).is_err()); // başka çocuğun dozu
        assert!(add_reaction(&mut c, ch.id, &ri(None, Some(500), &[]), t).is_err());
        assert!(add_reaction(&mut c, ch.id, &ri(None, None, &["hack"]), t).is_err());
        assert!(add_reaction(&mut c, ch.id, &ri(None, None, &[]), t).is_err()); // boş
        let u = update_reaction(&mut c, r.id, &ri(None, None, &["uyku"]), t).unwrap();
        assert_eq!((u.dose_id, u.fever_c10), (None, None));
        // doz silinince dose_id NULL (SET NULL)
        let r2 = add_reaction(&mut c, ch.id, &ri(Some(dose), Some(370), &[]), t).unwrap();
        c.execute("DELETE FROM doses WHERE id=?1", [dose]).unwrap();
        assert_eq!(get_reaction(&c, r2.id).unwrap().dose_id, None);
        assert_eq!(list_reactions(&c, ch.id).unwrap().len(), 2);
        delete_reaction(&c, r2.id).unwrap();
        assert!(matches!(delete_reaction(&c, r2.id), Err(AppError::NotFound)));
    }

    fn files(tag: &str) -> PhotoFiles {
        PhotoFiles { sha256: "a".repeat(64), file_name: format!("{}.jpg", tag.repeat(32)), sync_file_name: format!("{}.jpg", "f".repeat(32)) }
    }

    #[test]
    fn photos_rules() {
        let mut c = open_memory();
        let t = d(2026, 1, 1);
        let ch = add_child(&mut c, &input("Ali", "2025-06-15"), false, t).unwrap();
        let other = add_child(&mut c, &input("Ayşe", "2025-06-15"), false, t).unwrap();
        let dose = list_doses(&c, ch.id).unwrap()[0].id;
        let odose = list_doses(&c, other.id).unwrap()[0].id;
        // etiket doz ister ve doz çocuğa ait olmalı
        assert!(add_photo(&mut c, ch.id, "etiket", None, None, &files("1"), t).is_err());
        assert!(add_photo(&mut c, ch.id, "etiket", Some(odose), None, &files("1"), t).is_err());
        let (e, rep) = add_photo(&mut c, ch.id, "etiket", Some(dose), Some("2025-08-01"), &files("1"), t).unwrap();
        assert!(rep.is_empty() && e.dose_id == Some(dose) && e.taken_on == "2025-08-01" && crate::db::is_valid_uid(&e.uid));
        assert!(add_photo(&mut c, ch.id, "profil", Some(dose), None, &files("2"), t).is_err());
        assert!(add_photo(&mut c, ch.id, "hack", None, None, &files("2"), t).is_err());
        assert!(add_photo(&mut c, ch.id, "kart", None, Some("2025-01-01"), &files("2"), t).is_err()); // doğumdan önce
        // profil değişimi: eski kayıt gider, eski dosyalar döner
        let (p1, _) = add_photo(&mut c, ch.id, "profil", None, None, &files("3"), t).unwrap();
        let (p2, rep) = add_photo(&mut c, ch.id, "profil", None, None, &files("4"), t).unwrap();
        assert_eq!(rep, vec![p1.file_name.clone(), p1.sync_file_name.clone()]);
        let profs = list_photos(&c, ch.id).unwrap().into_iter().filter(|p| p.kind == "profil").count();
        assert_eq!(profs, 1);
        assert!(matches!(get_photo(&c, p1.id), Err(AppError::NotFound)));
        // taken_on varsayılanı bugün
        assert_eq!(p2.taken_on, "2026-01-01");
        // güncelleme: yalnızca not/tarih/sıra
        let u = update_photo(&mut c, p2.id, &PhotoUpdate { note: Some(" not ".into()), taken_on: Some("2025-12-01".into()), sort_order: Some(7) }, t).unwrap();
        assert_eq!((u.note.as_deref(), u.taken_on.as_str(), u.sort_order, u.file_name.as_str()), (Some("not"), "2025-12-01", 7, p2.file_name.as_str()));
        let u = update_photo(&mut c, p2.id, &PhotoUpdate { note: Some("".into()), taken_on: None, sort_order: None }, t).unwrap();
        assert_eq!((u.note, u.sort_order), (None, 7));
        assert!(update_photo(&mut c, p2.id, &PhotoUpdate { note: None, taken_on: Some("2027-01-01".into()), sort_order: None }, t).is_err());
        // dosya listesi ve silme
        assert_eq!(photo_files_of_child(&c, ch.id).unwrap().len(), 4);
        assert_eq!(all_photo_files(&c).unwrap().len(), 3); // sync adı ortak
        assert_eq!(delete_photo(&mut c, p2.id).unwrap().len(), 2);
        delete_child(&c, ch.id).unwrap();
        assert!(list_photos(&c, ch.id).is_err());
    }
}
