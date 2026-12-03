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
    })
}
const CHILD_COLS: &str = "id,name,birth_date,gender,color,photo_path,created_at,doctor_id";

fn contact_from_row(r: &Row) -> rusqlite::Result<Contact> {
    Ok(Contact {
        id: r.get(0)?,
        name: r.get(1)?,
        role: r.get(2)?,
        phone: r.get(3)?,
        email: r.get(4)?,
        note: r.get(5)?,
        created_at: r.get(6)?,
    })
}
const CONTACT_COLS: &str = "id,name,role,phone,email,note,created_at";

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

pub fn add_contact(conn: &mut Connection, input: &ContactInput) -> AppResult<Contact> {
    let c = clean_contact(input)?;
    let tx = conn.transaction()?;
    let n: i64 = tx.query_row("SELECT count(*) FROM contacts", [], |r| r.get(0))?;
    if n >= MAX_CONTACTS {
        return Err(AppError::validation(format!("En fazla {MAX_CONTACTS} kişi eklenebilir.")));
    }
    tx.execute(
        "INSERT INTO contacts (name,role,phone,email,note,created_at) VALUES (?1,?2,?3,?4,?5,?6)",
        params![c.name, c.role, c.phone, c.email, c.note, now_iso()],
    )?;
    let out = get_contact(&tx, tx.last_insert_rowid())?;
    tx.commit()?;
    Ok(out)
}

pub fn update_contact(conn: &mut Connection, id: i64, input: &ContactInput) -> AppResult<Contact> {
    let c = clean_contact(input)?;
    let tx = conn.transaction()?;
    let n = tx.execute(
        "UPDATE contacts SET name=?1,role=?2,phone=?3,email=?4,note=?5 WHERE id=?6",
        params![c.name, c.role, c.phone, c.email, c.note, id],
    )?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    let out = get_contact(&tx, id)?;
    tx.commit()?;
    Ok(out)
}

/// Silinen kişiye bağlı çocukların `doctor_id` değeri veritabanında NULL olur (ON DELETE SET NULL).
pub fn delete_contact(conn: &Connection, id: i64) -> AppResult<()> {
    let n = conn.execute("DELETE FROM contacts WHERE id=?1", [id])?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

pub fn set_child_doctor(conn: &Connection, child_id: i64, contact_id: Option<i64>) -> AppResult<()> {
    if let Some(cid) = contact_id {
        get_contact(conn, cid)?;
    }
    let n = conn.execute("UPDATE children SET doctor_id=?1 WHERE id=?2", params![contact_id, child_id])?;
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
    })
}
const DOSE_COLS: &str = "id,child_id,vaccine_code,custom_name,dose_label,due_date,status,done_date,place,lot_no,note,is_custom,schedule_version";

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

struct CleanChild {
    name: String,
    birth: NaiveDate,
    gender: Option<String>,
    color: i64,
    photo: Option<String>,
}

fn clean_child(input: &ChildInput, today: NaiveDate) -> AppResult<CleanChild> {
    Ok(CleanChild {
        name: v::required_text(&input.name, "İsim", v::NAME_MAX)?,
        birth: v::birth_date(&input.birth_date, today)?,
        gender: v::gender(&input.gender)?,
        color: v::color(input.color)?,
        photo: v::photo_path(&input.photo_path)?,
    })
}

struct NewDose<'a> {
    code: &'a str,
    custom_name: Option<&'a str>,
    label: &'a str,
    due: NaiveDate,
    done: bool,
    note: Option<&'a str>,
}

fn insert_dose_row(conn: &Connection, child_id: i64, d: &NewDose) -> AppResult<i64> {
    let is_custom = d.code == CUSTOM_CODE;
    conn.execute(
        "INSERT INTO doses (child_id,vaccine_code,custom_name,dose_label,due_date,status,done_date,note,is_custom,schedule_version)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
        params![
            child_id,
            d.code,
            d.custom_name,
            d.label,
            v::iso(d.due),
            if d.done { "done" } else { "planned" },
            if d.done { Some(v::iso(d.due)) } else { None },
            d.note,
            is_custom as i64,
            SCHEDULE_VERSION
        ],
    )?;
    Ok(conn.last_insert_rowid())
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
    tx.execute(
        "INSERT INTO children (name,birth_date,gender,color,photo_path,created_at) VALUES (?1,?2,?3,?4,?5,?6)",
        params![c.name, v::iso(c.birth), c.gender, c.color, c.photo, now_iso()],
    )?;
    let id = tx.last_insert_rowid();
    for d in calendar::generate_doses(c.birth) {
        let done = mark_past_done && d.due_date <= today;
        insert_dose_row(&tx, id, &NewDose { code: &d.vaccine_code, custom_name: None, label: &d.dose_label, due: d.due_date, done, note: None })?;
    }
    let child = get_child(&tx, id)?;
    tx.commit()?;
    Ok(child)
}

pub fn update_child(conn: &mut Connection, id: i64, input: &ChildInput, today: NaiveDate) -> AppResult<Child> {
    let c = clean_child(input, today)?;
    let tx = conn.transaction()?;
    let old = get_child(&tx, id)?;
    tx.execute(
        "UPDATE children SET name=?1,birth_date=?2,gender=?3,color=?4,photo_path=?5 WHERE id=?6",
        params![c.name, v::iso(c.birth), c.gender, c.color, c.photo, id],
    )?;
    if old.birth_date != v::iso(c.birth) {
        // Doğum tarihi değişti: yalnızca "planned" resmi takvim dozlarının vadesi yeniden hesaplanır.
        // Yapıldı/ertelendi/atlandı ve özel dozlara dokunulmaz.
        for d in calendar::generate_doses(c.birth) {
            tx.execute(
                "UPDATE doses SET due_date=?1 WHERE child_id=?2 AND vaccine_code=?3 AND dose_label=?4
                 AND is_custom=0 AND status='planned'",
                params![v::iso(d.due_date), id, d.vaccine_code, d.dose_label],
            )?;
        }
    }
    let child = get_child(&tx, id)?;
    tx.commit()?;
    Ok(child)
}

pub fn delete_child(conn: &Connection, id: i64) -> AppResult<()> {
    let n = conn.execute("DELETE FROM children WHERE id=?1", [id])?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

// ---------- Dozlar ----------

pub fn list_doses(conn: &Connection, child_id: i64) -> AppResult<Vec<Dose>> {
    get_child(conn, child_id)?;
    let mut st = conn.prepare(&format!(
        "SELECT {DOSE_COLS} FROM doses WHERE child_id=?1 ORDER BY due_date, id"
    ))?;
    let rows = st.query_map([child_id], dose_from_row)?.collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn get_dose(conn: &Connection, id: i64) -> AppResult<Dose> {
    Ok(conn.query_row(
        &format!("SELECT {DOSE_COLS} FROM doses WHERE id=?1"),
        [id],
        dose_from_row,
    )?)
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
    tx.execute(
        "UPDATE doses SET status=?1,done_date=?2,due_date=?3,place=?4,lot_no=?5,note=?6 WHERE id=?7",
        params![status, done_date, due, place, lot, note, id],
    )?;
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
        changed += tx.execute(
            "UPDATE doses SET status=?1, done_date=?2 WHERE id=?3",
            params![status, dd, id],
        )?;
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
    let id = insert_dose_row(&tx, child_id, &NewDose { code: CUSTOM_CODE, custom_name: Some(&name), label: &label, due, done: false, note: note.as_deref() })?;
    let d = get_dose(&tx, id)?;
    tx.commit()?;
    Ok(d)
}

pub fn summary(conn: &Connection, days: i64, today: NaiveDate) -> AppResult<Summary> {
    if !(0..=3650).contains(&days) {
        return Err(AppError::validation("Gün sayısı 0-3650 arasında olmalı."));
    }
    let horizon = today + chrono::Duration::days(days);
    let mut st = conn.prepare(
        "SELECT d.id,d.child_id,d.vaccine_code,d.custom_name,d.dose_label,d.due_date,d.status,d.done_date,
                d.place,d.lot_no,d.note,d.is_custom,d.schedule_version, c.name, c.color
         FROM doses d JOIN children c ON c.id=d.child_id
         WHERE d.status IN ('planned','postponed') AND d.due_date <= ?1
         ORDER BY d.due_date, c.id, d.id",
    )?;
    let rows = st.query_map([v::iso(horizon)], |r| {
        let dose = dose_from_row(r)?;
        Ok((dose, r.get::<_, String>(13)?, r.get::<_, i64>(14)?))
    })?;
    let (mut overdue, mut upcoming) = (vec![], vec![]);
    for row in rows {
        let (dose, child_name, child_color) = row?;
        let due = v::parse_date(&dose.due_date, "Vade tarihi")?;
        let days_left = (due - today).num_days();
        let view = DoseView { dose, child_name, child_color, days_left };
        if days_left < 0 { overdue.push(view) } else { upcoming.push(view) }
    }
    Ok(Summary { today: v::iso(today), days, overdue, upcoming })
}

// ---------- Ayarlar ----------

pub const SETTING_KEYS: [&str; 7] = [
    "reminder_days_before",
    "reminder_hour",
    "overdue_repeat_days",
    "theme",
    "lock_enabled",
    "notify_hide_content",
    "alarm_enabled",
];

pub fn setting_default(key: &str) -> &'static str {
    match key {
        "reminder_days_before" => "3",
        "reminder_hour" => "10",
        "overdue_repeat_days" => "7",
        "theme" => "system",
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
        "theme" => match value {
            "system" | "light" | "dark" => Ok(value.to_string()),
            _ => Err(bad()),
        },
        "lock_enabled" | "notify_hide_content" | "alarm_enabled" => match value {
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
        ChildInput { name: name.into(), birth_date: birth.into(), gender: Some("k".into()), color: 3, photo_path: None }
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
        assert!(list_children(&c).unwrap().is_empty());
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
}
