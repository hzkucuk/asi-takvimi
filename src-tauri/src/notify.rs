//! Bildirim planlama (saf mantık) ve tauri-plugin-notification ile uygulama.
//!
//! Yaklaşım: her seferinde bekleyen tüm zamanlanmış bildirimler iptal edilir, sonra planned/postponed
//! dozlardan en yakın en fazla `MAX_SCHEDULED` bildirim yeniden kurulur. Kimlikler (child, tarih, tür)
//! üzerinden deterministiktir. Zamanlama yalnızca mobilde yapılır; masaüstünde atlanır.

use crate::calendar;
use crate::i18n::{self, Lang};
use crate::error::AppResult;
use crate::reconcile;
use crate::store::{self, NotifDose};
use chrono::{Datelike, DateTime, Duration, Local, NaiveDate, TimeZone};
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};

/// iOS en fazla 64 bekleyen yerel bildirim tutar; pay bırakıyoruz.
pub const MAX_SCHEDULED: usize = 48;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedNotification {
    pub id: i32,
    pub at: DateTime<Local>,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RescheduleReport {
    /// Bu platformda zamanlama destekleniyor mu (mobil).
    pub supported: bool,
    /// Bildirim izni verilmiş mi (desteklenmiyorsa false).
    pub permission_granted: bool,
    pub scheduled: usize,
}

fn fnv1a(s: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for b in s.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// (çocuk, bildirim günü, tür) -> deterministik pozitif i32. Çakışmada doğrusal yoklama.
fn make_id(child_id: i64, date: NaiveDate, kind: u8, used: &mut HashSet<i32>) -> i32 {
    let mut id = (fnv1a(&format!("{child_id}|{date}|{kind}")) & 0x7FFF_FFFF) as i32;
    while !used.insert(id) {
        id = (id.wrapping_add(1)) & 0x7FFF_FFFF;
    }
    id
}

/// "KKK 1. doz" / "KKK dose 1" / Arapçada adı yalıtılmış (FSI/PDI) metin; yalnızca ekranda gösterilir.
pub(crate) fn dose_label_l(lang: Lang, d: &NotifDose) -> String {
    let name = match &d.custom_name {
        Some(n) => n.clone(),
        None => i18n::vaccine_short(lang, &d.vaccine_code, calendar::short_name(&d.vaccine_code).unwrap_or(&d.vaccine_code)),
    };
    let translated = i18n::dose_label(lang, &d.dose_label);
    let mut label = translated.chars();
    let lower = match label.next() {
        Some(f) => f.to_lowercase().collect::<String>() + label.as_str(),
        None => String::new(),
    };
    format!("{} {lower}", i18n::iso(lang, &name))
}

fn when_text(lang: Lang, days_before: i64) -> String {
    match days_before {
        0 => i18n::t(lang, "n.when0", &[]),
        1 => i18n::t(lang, "n.when1", &[]),
        n => i18n::t(lang, "n.whenn", &[("n", &n.to_string())]),
    }
}

const MONTHS: [(&str, &str); 12] = [
    ("Ocak", "tan"),
    ("Şubat", "tan"),
    ("Mart", "tan"),
    ("Nisan", "dan"),
    ("Mayıs", "tan"),
    ("Haziran", "dan"),
    ("Temmuz", "dan"),
    ("Ağustos", "tan"),
    ("Eylül", "den"),
    ("Ekim", "den"),
    ("Kasım", "dan"),
    ("Aralık", "tan"),
];

/// "20 Kasım'dan"
fn date_from_text(d: NaiveDate) -> String {
    let (m, suf) = MONTHS[(d.month0()) as usize];
    format!("{} {m}'{suf}", d.day())
}

fn is_vowel(c: char) -> bool {
    "aeıioöuü".contains(c)
}

fn norm(c: char) -> char {
    match c {
        'İ' => 'i',
        'I' => 'ı',
        c => c.to_lowercase().next().unwrap_or(c),
    }
}

/// Tamlayan eki: "Ali" -> "Ali'nin", "Kerem" -> "Kerem'in", "Okan" -> "Okan'ın".
fn genitive(name: &str) -> String {
    let lower: Vec<char> = name.chars().map(norm).collect();
    let ends_vowel = lower.last().is_some_and(|c| is_vowel(*c));
    let last_vowel = lower.iter().rev().find(|c| is_vowel(**c)).copied().unwrap_or('e');
    let v = match last_vowel {
        'a' | 'ı' => 'ı',
        'e' | 'i' => 'i',
        'o' | 'u' => 'u',
        _ => 'ü',
    };
    if ends_vowel {
        format!("{name}'n{v}n")
    } else {
        format!("{name}'{v}n")
    }
}

pub(crate) fn fire_time(date: NaiveDate, hour: u32) -> Option<DateTime<Local>> {
    Local
        .from_local_datetime(&date.and_hms_opt(hour, 0, 0)?)
        .earliest()
}

pub const OVERDUE_MAX_REPEATS: i64 = 4;

#[derive(Debug, Clone, Copy)]
pub struct PlanConfig {
    pub days_before: i64,
    pub hour: u32,
    /// 0 = geciken hatırlatması kapalı.
    pub overdue_repeat_days: i64,
    pub hide_content: bool,
    pub lang: Lang,
}

fn truncate(mut body: String) -> String {
    if body.chars().count() > 240 {
        body = body.chars().take(237).collect::<String>() + "...";
    }
    body
}

/// Yıllık grip hatırlatması için çocuk özeti.
#[derive(Debug, Clone)]
pub struct FluChild {
    pub child_id: i64,
    pub name: String,
    pub birth: NaiveDate,
}

/// Grip hatırlatması her yıl bu gün (1 Ekim) kurulur; katalogda grip aşısı dozu yoktur.
pub const FLU_MONTH: u32 = 10;
pub const FLU_DAY: u32 = 1;
/// Grip aşısı için asgari yaş (ay).
pub const FLU_MIN_AGE_MONTHS: u32 = 6;

/// Çocuk için bir sonraki grip hatırlatma günü: `after` tarihinden sonraki ilk 1 Ekim;
/// o gün çocuk en az 6 aylık değilse bir sonraki yıla bakılır (en çok 2 yıl ileri).
pub fn next_flu_day(birth: NaiveDate, after: NaiveDate) -> Option<NaiveDate> {
    (after.year()..=after.year() + 2)
        .filter_map(|y| NaiveDate::from_ymd_opt(y, FLU_MONTH, FLU_DAY))
        .find(|day| *day >= after && calendar::add_months(birth, FLU_MIN_AGE_MONTHS) <= *day)
}

/// Saf planlama (yalnızca doz bildirimleri); testlerde kısayol.
#[cfg(test)]
pub fn plan(
    doses: &[NotifDose],
    cfg: PlanConfig,
    now: DateTime<Local>,
    limit: usize,
) -> Vec<PlannedNotification> {
    plan_with(doses, &[], cfg, now, limit)
}

/// Saf planlama: hangi bildirimler kurulmalı. `now` geçmişi elemek için kullanılır.
/// Tür (kind): 0 = X gün önce, 1 = aşı günü, 2 = geciken, 3 = yıllık grip (1 Ekim).
/// `flu` boşsa grip hatırlatması yoktur (ayar kapalı).
pub fn plan_with(
    doses: &[NotifDose],
    flu: &[FluChild],
    cfg: PlanConfig,
    now: DateTime<Local>,
    limit: usize,
) -> Vec<PlannedNotification> {
    let lang = cfg.lang;
    let today = now.date_naive();
    type Key = (NaiveDate, i64, u8);
    struct Cand {
        at: DateTime<Local>,
        key: Key,
        title: String,
        body: String,
    }
    let soon = now + Duration::minutes(1);
    let mut cands: Vec<Cand> = vec![];

    // --- yaklaşan: (bildirim günü, çocuk, tür) -> (çocuk adı, etiketler, kaç gün kala)
    let mut groups: BTreeMap<Key, (String, Vec<String>, i64)> = BTreeMap::new();
    let mut offsets: Vec<(i64, u8)> = vec![(0, 1)];
    if cfg.days_before > 0 {
        offsets.push((cfg.days_before, 0));
    }
    for d in doses.iter().filter(|d| d.due_date >= today) {
        for (off, kind) in &offsets {
            let day = d.due_date - Duration::days(*off);
            groups
                .entry((day, d.child_id, *kind))
                .or_insert_with(|| (d.child_name.clone(), vec![], *off))
                .1
                .push(dose_label_l(lang, d));
        }
    }
    for (key, (name, labels, off)) in groups {
        let Some(at) = fire_time(key.0, cfg.hour) else { continue };
        if at <= soon {
            continue;
        }
        let (title, body) = if cfg.hide_content {
            (i18n::t(lang, "n.reminder", &[]), i18n::t(lang, "n.hidden_up", &[]))
        } else {
            (
                i18n::t(lang, if off == 0 { "n.day" } else { "n.reminder" }, &[]),
                truncate(i18n::t(
                    lang,
                    "n.up_body",
                    &[("name", &i18n::iso(lang, &name)), ("labels", &i18n::join(lang, &labels)), ("when", &when_text(lang, off))],
                )),
            )
        };
        cands.push(Cand { at, key, title, body });
    }

    // --- geciken: çocuk başına tek bildirim, her N günde bir, en fazla 4 tekrar
    if cfg.overdue_repeat_days > 0 {
        let mut per_child: BTreeMap<i64, (String, Vec<&NotifDose>)> = BTreeMap::new();
        for d in doses.iter().filter(|d| d.due_date < today) {
            per_child
                .entry(d.child_id)
                .or_insert_with(|| (d.child_name.clone(), vec![]))
                .1
                .push(d);
        }
        let start_day = match fire_time(today, cfg.hour) {
            Some(t) if t > soon => today,
            _ => today + Duration::days(1),
        };
        for (child_id, (name, list)) in per_child {
            let earliest = list.iter().map(|d| d.due_date).min().unwrap_or(today);
            let n = list.len();
            let (title, body) = if cfg.hide_content {
                (i18n::t(lang, "n.reminder", &[]), i18n::t(lang, "n.hidden_over", &[]))
            } else {
                let mut labels: Vec<String> = list.iter().take(3).map(|d| dose_label_l(lang, d)).collect();
                if n > 3 {
                    labels.push(i18n::t(lang, "n.more", &[("n", &(n - 3).to_string())]));
                }
                let (who, since) = match lang {
                    Lang::Tr => (genitive(&name), date_from_text(earliest)),
                    _ => (i18n::iso(lang, &name), i18n::date_long(lang, earliest)),
                };
                (
                    i18n::t(lang, "n.over_title", &[("name", &who), ("n", &n.to_string())]),
                    truncate(i18n::t(lang, "n.over_body", &[("labels", &i18n::join(lang, &labels)), ("since", &since)])),
                )
            };
            // Aralık, gecikmenin başladığı (en eski vade) günden sayılır: ilk tekrar vade + N gün, sonra N
            // günde bir; bugün/yarına sabitlenmez. Bu hesap durumsuzdur, yeniden planlayınca kaymaz.
            let gap = (start_day - earliest).num_days().max(0);
            let first_k = ((gap + cfg.overdue_repeat_days - 1) / cfg.overdue_repeat_days).max(1);
            // Her gün seçildiyse bir hafta boyunca; uygulama açıldıkça yeniden planlanır.
            let repeats = if cfg.overdue_repeat_days == 1 { 7 } else { OVERDUE_MAX_REPEATS };
            for k in 0..repeats {
                let day = earliest + Duration::days((first_k + k) * cfg.overdue_repeat_days);
                let Some(at) = fire_time(day, cfg.hour) else { continue };
                cands.push(Cand { at, key: (day, child_id, 2), title: title.clone(), body: body.clone() });
            }
        }
    }

    // --- yıllık grip: çocuk başına bir sonraki 1 Ekim (6 aydan büyükse), saat = hatırlatma saati
    for c in flu {
        let mut after = today;
        while let Some(day) = next_flu_day(c.birth, after) {
            match fire_time(day, cfg.hour) {
                Some(at) if at > soon => {
                    let (title, body) = if cfg.hide_content {
                        (i18n::t(lang, "n.reminder", &[]), i18n::t(lang, "n.hidden_up", &[]))
                    } else {
                        (
                            i18n::t(lang, "n.flu_title", &[]),
                            truncate(i18n::t(lang, "n.flu_body", &[("name", &i18n::iso(lang, &c.name))])),
                        )
                    };
                    cands.push(Cand { at, key: (day, c.child_id, 3), title, body });
                    break;
                }
                // Bugün 1 Ekim ve saat geçtiyse bir sonraki yıla bak.
                _ => after = day + Duration::days(1),
            }
        }
    }

    cands.sort_by(|a, b| a.at.cmp(&b.at).then(a.key.cmp(&b.key)));
    cands.truncate(limit);
    let mut used = HashSet::new();
    cands
        .into_iter()
        .map(|c| PlannedNotification {
            id: make_id(c.key.1, c.key.0, c.key.2, &mut used),
            at: c.at,
            title: c.title,
            body: c.body,
        })
        .collect()
}

/// Takvim güncelleme bildiriminin sabit kimliği (sürüm başına tek bildirim).
const UPDATE_ID: i32 = 0x7FFF_F001;

/// "{çocuk} için {aşı} {doz} eklendi." / "{aşı} {doz} tarihi {tarih} oldu." (+ " (+N değişiklik)")
pub fn update_body(u: &reconcile::ScheduleUpdate, hide: bool, lang: Lang) -> String {
    if hide {
        return i18n::t(lang, "n.upd_hidden", &[]);
    }
    let label = |r: &reconcile::DoseRefInfo| {
        let name = i18n::vaccine_short(lang, &r.vaccine_code, calendar::short_name(&r.vaccine_code).unwrap_or(&r.vaccine_name));
        let translated = i18n::dose_label(lang, &r.dose_label);
        let mut l = translated.chars();
        let lower = match l.next() {
            Some(f) => f.to_lowercase().collect::<String>() + l.as_str(),
            None => String::new(),
        };
        format!("{} {lower}", i18n::iso(lang, &name))
    };
    let total: usize = u.changes.iter().map(|c| c.added.len() + c.moved.len()).sum();
    let first = u.changes.iter().find_map(|c| {
        let child = i18n::iso(lang, &c.child_name);
        c.added
            .first()
            .map(|a| i18n::t(lang, "n.upd_added", &[("child", &child), ("dose", &label(&a.dose))]))
            .or_else(|| {
                c.moved.first().map(|m| {
                    let to = NaiveDate::parse_from_str(&m.new_due, "%Y-%m-%d").map(|d| i18n::date_long(lang, d)).unwrap_or(m.new_due.clone());
                    i18n::t(lang, "n.upd_moved", &[("child", &child), ("dose", &label(&m.dose)), ("date", &to)])
                })
            })
    });
    let Some(first) = first else { return i18n::t(lang, "n.upd_hidden", &[]) };
    let mut body = i18n::t(lang, "n.upd_body", &[("first", &first)]);
    if total > 1 {
        body.push_str(&i18n::t(lang, "n.upd_extra", &[("n", &(total - 1).to_string())]));
    }
    body
}

/// Takvim güncellemesi bildirimi: özet kapatılmamış ve doz eklenmiş/taşınmışsa, sürüm başına BİR kez,
/// hatırlatma saatinin bir sonraki gelişinde (bugün, saat henüz geçmediyse). Zamanlama ilk planda
/// `takvim_bildirim_surum` ayarına yazılır; sonraki planlar aynı zamanı kullanır, geçtiyse eklemez.
fn update_notification(
    conn: &rusqlite::Connection,
    settings: &BTreeMap<String, String>,
    hour: u32,
    hide: bool,
    lang: Lang,
    now: DateTime<Local>,
) -> AppResult<Option<PlannedNotification>> {
    let Some(u) = reconcile::load_summary(conn)? else { return Ok(None) };
    if !u.notifiable() {
        return Ok(None);
    }
    let marker = settings.get("takvim_bildirim_surum").cloned().unwrap_or_default();
    let at = match marker.split_once('|') {
        Some((ver, ts)) if ver == u.to_version => match ts.parse::<i64>().ok().and_then(|t| Local.timestamp_opt(t, 0).single()) {
            Some(t) if t > now => t,
            _ => return Ok(None), // bildirildi (ya da zamanı geçti): tekrar yok
        },
        _ => {
            let today = now.date_naive();
            let fire = [today, today + Duration::days(1)]
                .into_iter()
                .filter_map(|d| fire_time(d, hour))
                .find(|t| *t > now);
            let Some(t) = fire else { return Ok(None) };
            store::set_setting(conn, "takvim_bildirim_surum", &format!("{}|{}", u.to_version, t.timestamp()))?;
            t
        }
    };
    Ok(Some(PlannedNotification { id: UPDATE_ID, at, title: i18n::t(lang, "n.upd_title", &[]), body: update_body(&u, hide, lang) }))
}

/// Veritabanı + ayarlardan plan üretir.
pub fn plan_from_db(
    conn: &rusqlite::Connection,
    now: DateTime<Local>,
) -> AppResult<Vec<PlannedNotification>> {
    let settings = store::get_settings(conn)?;
    let cfg = PlanConfig {
        days_before: settings["reminder_days_before"].parse().unwrap_or(3),
        hour: settings["reminder_hour"].parse().unwrap_or(10),
        overdue_repeat_days: settings["overdue_repeat_days"].parse().unwrap_or(7),
        hide_content: settings["notify_hide_content"] == "1",
        lang: Lang::from_code(&settings["dil"]),
    };
    let doses = store::pending_for_notifications(conn)?;
    let flu: Vec<FluChild> = if settings["grip_hatirlatma"] == "1" {
        let mut v = vec![];
        for c in store::list_children(conn)? {
            v.push(FluChild {
                child_id: c.id,
                name: c.name,
                birth: crate::validate::parse_date(&c.birth_date, "Doğum tarihi")?,
            });
        }
        v
    } else {
        vec![]
    };
    let upd = update_notification(conn, &settings, cfg.hour, cfg.hide_content, cfg.lang, now)?;
    let mut out = plan_with(&doses, &flu, cfg, now, MAX_SCHEDULED - usize::from(upd.is_some()));
    out.extend(upd);
    Ok(out)
}

#[cfg(mobile)]
pub fn apply<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    planned: &[PlannedNotification],
) -> AppResult<RescheduleReport> {
    use crate::error::AppError;
    use tauri::Manager;
    use tauri_plugin_notification::{NotificationExt, PermissionState, Schedule};

    let n = app.notification();
    let granted = matches!(n.permission_state(), Ok(PermissionState::Granted));
    note_permission(granted);
    if !granted {
        return Ok(RescheduleReport { supported: true, permission_granted: false, scheduled: 0 });
    }
    // `cancel_all()` kullanılmaz: eklenti (2.8.1) iOS'a argüman olarak null gönderiyor, Swift tarafı
    // çözemeyip hata veriyor ve hiçbir hatırlatma kurulmuyordu. `pending()` da iOS yanıtını
    // çözemiyor ("missing field schedule"). Bu yüzden kurulan kimlikler bir dosyada tutulur ve
    // sonraki yenilemede kimlikleriyle silinir; okunabilirse bekleyenler de eklenir.
    let ids_file = app.path().app_data_dir().ok().map(|d| d.join(SCHEDULED_IDS_FILE));
    let mut old: HashSet<i32> = ids_file.as_deref().map(read_ids).unwrap_or_default();
    if let Ok(list) = n.pending() {
        old.extend(list.iter().map(|p| p.id()));
    }
    if !old.is_empty() {
        n.cancel(old.into_iter().collect()).map_err(AppError::internal)?;
    }
    let mut scheduled = 0;
    for p in planned {
        let Ok(date) = time::OffsetDateTime::from_unix_timestamp(p.at.timestamp()) else { continue };
        let res = n
            .builder()
            .id(p.id)
            .title(&p.title)
            .body(&p.body)
            .schedule(Schedule::At { date, repeating: false, allow_while_idle: false })
            .show();
        match res {
            Ok(()) => scheduled += 1,
            Err(e) => eprintln!("[asi-takvimi] bildirim kurulamadı: {e}"),
        }
    }
    if let Some(f) = ids_file.as_deref() {
        let ids: Vec<i32> = planned.iter().map(|p| p.id).collect();
        if let Err(e) = write_ids(f, &ids) {
            eprintln!("[asi-takvimi] bildirim kimlikleri yazılamadı: {e}");
        }
    }
    Ok(RescheduleReport { supported: true, permission_granted: true, scheduled })
}

/// Son görülen bildirim izni: 0 bilinmiyor, 1 yok, 2 var.
#[cfg(mobile)]
static LAST_PERMISSION: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// İzin durumunu kaydeder. İzin daha önce biliniyorsa ve değiştiyse `true` döner. Böylece
/// uygulamaya her dönüşteki izin sorgusu, izin değişmediği sürece hatırlatmaları yeniden kurmaz.
#[cfg(mobile)]
pub fn note_permission(granted: bool) -> bool {
    let now = if granted { 2 } else { 1 };
    let prev = LAST_PERMISSION.swap(now, std::sync::atomic::Ordering::SeqCst);
    prev != 0 && prev != now
}

/// Kurulan bildirim kimlikleri (uygulama veri klasöründe). `cancel_all` yerine bunlar silinir.
#[cfg(mobile)]
const SCHEDULED_IDS_FILE: &str = "scheduled_notifications.json";

#[cfg(mobile)]
fn read_ids(path: &std::path::Path) -> HashSet<i32> {
    std::fs::read(path).ok().and_then(|b| serde_json::from_slice::<Vec<i32>>(&b).ok()).unwrap_or_default().into_iter().collect()
}

#[cfg(mobile)]
fn write_ids(path: &std::path::Path, ids: &[i32]) -> std::io::Result<()> {
    std::fs::write(path, serde_json::to_vec(ids).unwrap_or_default())
}

#[cfg(not(mobile))]
pub fn apply<R: tauri::Runtime>(
    _app: &tauri::AppHandle<R>,
    _planned: &[PlannedNotification],
) -> AppResult<RescheduleReport> {
    Ok(RescheduleReport { supported: false, permission_granted: false, scheduled: 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }
    fn nd(child: i64, name: &str, code: &str, label: &str, due: NaiveDate) -> NotifDose {
        NotifDose { child_id: child, child_name: name.into(), vaccine_code: code.into(), custom_name: None, dose_label: label.into(), due_date: due }
    }
    fn now() -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 3, 1, 8, 0, 0).unwrap()
    }
    fn cfg(days_before: i64, hour: u32) -> PlanConfig {
        PlanConfig { days_before, hour, overdue_repeat_days: 0, hide_content: false, lang: Lang::Tr }
    }

    fn flu_child(birth: NaiveDate) -> FluChild {
        FluChild { child_id: 1, name: "Defne".into(), birth }
    }

    #[test]
    fn flu_next_day_rules() {
        // 6 ayı doldurmuş: aynı yılın 1 Ekim'i
        assert_eq!(next_flu_day(d(2025, 1, 1), d(2026, 3, 1)), Some(d(2026, 10, 1)));
        // 1 Ekim günü dahil
        assert_eq!(next_flu_day(d(2025, 1, 1), d(2026, 10, 1)), Some(d(2026, 10, 1)));
        assert_eq!(next_flu_day(d(2025, 1, 1), d(2026, 10, 2)), Some(d(2027, 10, 1)));
        // 1 Ekim'de 6 aylık değil (2026-05-01 doğumlu: 6. ay = 1 Kas) -> gelecek yıl
        assert_eq!(next_flu_day(d(2026, 5, 1), d(2026, 6, 1)), Some(d(2027, 10, 1)));
        // tam 6 aylık: 2026-04-01 doğumlu, 6. ay = 1 Eki -> uygun
        assert_eq!(next_flu_day(d(2026, 4, 1), d(2026, 6, 1)), Some(d(2026, 10, 1)));
        assert_eq!(next_flu_day(d(2026, 4, 2), d(2026, 6, 1)), Some(d(2027, 10, 1)));
    }

    #[test]
    fn flu_notification_planned_and_hidden() {
        let flu = [flu_child(d(2025, 1, 1))];
        let p = plan_with(&[], &flu, cfg(1, 10), now(), 48);
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].title, "Grip aşısı zamanı");
        assert_eq!(p[0].at.date_naive(), d(2026, 10, 1));
        assert!(p[0].body.contains("Defne"));
        let hidden = PlanConfig { hide_content: true, ..cfg(1, 10) };
        let p = plan_with(&[], &flu, hidden, now(), 48);
        assert_eq!(p[0].title, "Aşı hatırlatması");
        assert!(!p[0].body.contains("Defne"));
        // ayar kapalı (liste boş)
        assert!(plan_with(&[], &[], cfg(1, 10), now(), 48).is_empty());
        // 1 Ekim günü saat geçmişse gelecek yıl
        let late = Local.with_ymd_and_hms(2026, 10, 1, 12, 0, 0).unwrap();
        let p = plan_with(&[], &flu, cfg(1, 10), late, 48);
        assert_eq!(p[0].at.date_naive(), d(2027, 10, 1));
        // 6 aydan küçük: yok bu yıl, gelecek yıl var
        let baby = [flu_child(d(2026, 5, 1))];
        assert_eq!(plan_with(&[], &baby, cfg(1, 10), now(), 48)[0].at.date_naive(), d(2027, 10, 1));
    }

    #[test]
    fn groups_same_day_and_skips_past() {
        let doses = vec![
            nd(1, "Defne", "KKK", "Ek doz", d(2026, 3, 10)),
            nd(1, "Defne", "SUCICEGI", "1. doz", d(2026, 3, 10)),
            nd(2, "Ali", "BCG", "1. doz", d(2026, 3, 10)),
            nd(1, "Defne", "HEPA", "1. doz", d(2026, 2, 1)), // geçmiş (geciken kapalı)
            nd(1, "Defne", "OPA", "1. doz", d(2026, 3, 2)),
        ];
        let p = plan(&doses, cfg(1, 10), now(), 48);
        let bodies: Vec<&str> = p.iter().map(|x| x.body.as_str()).collect();
        assert!(bodies.contains(&"Defne: KKK ek doz, Su çiçeği 1. doz yarın"));
        assert!(bodies.contains(&"Defne: KKK ek doz, Su çiçeği 1. doz bugün"));
        assert!(bodies.contains(&"Ali: BCG 1. doz yarın"));
        assert!(bodies.contains(&"Defne: OPA 1. doz yarın"));
        assert!(!bodies.iter().any(|b| b.contains("Hepatit A")));
        assert!(p.iter().all(|x| x.at > now()));
        assert!(p.windows(2).all(|w| w[0].at <= w[1].at));
    }

    #[test]
    fn past_hour_today_is_skipped() {
        let doses = vec![nd(1, "A", "BCG", "1. doz", d(2026, 3, 1))];
        assert_eq!(plan(&doses, cfg(0, 10), now(), 48).len(), 1);
        assert_eq!(plan(&doses, cfg(0, 7), now(), 48).len(), 0);
    }

    #[test]
    fn limit_nearest_and_deterministic_ids() {
        let doses: Vec<NotifDose> = (0..100)
            .map(|i| nd(1, "A", "BCG", "1. doz", d(2026, 4, 1) + Duration::days(i)))
            .collect();
        let p1 = plan(&doses, cfg(1, 10), now(), 48);
        let p2 = plan(&doses, cfg(1, 10), now(), 48);
        assert_eq!(p1.len(), 48);
        assert_eq!(p1, p2);
        let ids: HashSet<i32> = p1.iter().map(|x| x.id).collect();
        assert_eq!(ids.len(), 48);
        assert!(p1.iter().all(|x| x.id >= 0));
        assert_eq!(p1[0].at.date_naive(), d(2026, 3, 31));
    }

    #[test]
    fn zero_days_before_only_day_of() {
        let doses = vec![nd(1, "A", "BCG", "1. doz", d(2026, 3, 10))];
        let p = plan(&doses, cfg(0, 10), now(), 48);
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].title, "Aşı günü");
    }

    #[test]
    fn overdue_grouped_per_child_with_repeats() {
        let doses = vec![
            nd(1, "Ali Kerem", "KKK", "2. doz", d(2025, 11, 20)),
            nd(1, "Ali Kerem", "SUCICEGI", "2. doz", d(2025, 11, 20)),
            nd(1, "Ali Kerem", "TD", "Rapel", d(2026, 1, 5)),
            nd(2, "Defne", "BCG", "1. doz", d(2026, 2, 1)),
        ];
        let c = PlanConfig { days_before: 0, hour: 10, overdue_repeat_days: 7, hide_content: false, lang: Lang::Tr };
        let p = plan(&doses, c, now(), 48);
        assert_eq!(p.len(), 8); // 2 çocuk x 4 tekrar
        let ali: Vec<_> = p.iter().filter(|x| x.title.starts_with("Ali Kerem")).collect();
        assert_eq!(ali.len(), 4);
        assert_eq!(ali[0].title, "Ali Kerem'in 3 aşısı bekliyor");
        assert_eq!(
            ali[0].body,
            "KKK 2. doz, Su çiçeği 2. doz, Td rapel 20 Kasım'dan beri bekliyor. Yapıldıysa işaretleyin, değilse aile hekiminize danışın."
        );
        // en eski vade 20 Kasım: tekrarlar vadeden 7 günde bir (20 Kas + 105 gün = 5 Mart), saat 10:00
        assert_eq!(ali[0].at.date_naive(), d(2026, 3, 5));
        assert_eq!(ali[1].at.date_naive(), d(2026, 3, 12));
        assert_eq!(ali[3].at.date_naive(), d(2026, 3, 26));
        // Defne'nin 1 Şubat vadesi: 1 Şubat + 28 gün = bugün 10:00 (saat henüz geçmedi)
        let defne: Vec<_> = p.iter().filter(|x| x.title.starts_with("Defne")).collect();
        assert_eq!(defne[0].at.date_naive(), d(2026, 3, 1));
        let ids: HashSet<i32> = p.iter().map(|x| x.id).collect();
        assert_eq!(ids.len(), p.len());
        // kapalıyken hiç yok
        let off = PlanConfig { overdue_repeat_days: 0, ..c };
        assert!(plan(&doses, off, now(), 48).is_empty());
        // saat geçmişse ertesi gün başlar
        let late = Local.with_ymd_and_hms(2026, 3, 1, 11, 0, 0).unwrap();
        let p = plan(&doses, c, late, 48);
        assert_eq!(p[0].at.date_naive(), d(2026, 3, 5));
        // toplam limit
        assert_eq!(plan(&doses, c, now(), 5).len(), 5);
    }

    #[test]
    fn overdue_first_repeat_respects_interval() {
        let c = PlanConfig { days_before: 0, hour: 10, overdue_repeat_days: 7, hide_content: false, lang: Lang::Tr };
        // 3 gün önce vadesi geçti: ilk tekrar bugün/yarın değil, vade + 7 gün
        let p = plan(&[nd(1, "Defne", "BCG", "1. doz", d(2026, 2, 26))], c, now(), 48);
        let days: Vec<_> = p.iter().map(|x| x.at.date_naive()).collect();
        assert_eq!(days, vec![d(2026, 3, 5), d(2026, 3, 12), d(2026, 3, 19), d(2026, 3, 26)]);
        // dün vadesi geçti
        let p = plan(&[nd(1, "Defne", "BCG", "1. doz", d(2026, 2, 28))], c, now(), 48);
        assert_eq!(p[0].at.date_naive(), d(2026, 3, 7));
        // aralık 1 gün: yarın değil bugün 10:00 (vade + 2 gün = 1 Mart)
        let c1 = PlanConfig { overdue_repeat_days: 1, ..c };
        let p = plan(&[nd(1, "Defne", "BCG", "1. doz", d(2026, 2, 27))], c1, now(), 48);
        assert_eq!(p[0].at.date_naive(), d(2026, 3, 1));
        // her gün: bir hafta boyunca her sabah
        assert_eq!(p.len(), 7);
        assert_eq!(p[6].at.date_naive(), d(2026, 3, 7));
    }

    #[test]
    fn hide_content() {
        let doses = vec![
            nd(1, "Defne", "BCG", "1. doz", d(2026, 3, 10)),
            nd(1, "Defne", "OPA", "1. doz", d(2026, 2, 1)),
        ];
        let c = PlanConfig { days_before: 1, hour: 10, overdue_repeat_days: 7, hide_content: true, lang: Lang::Tr };
        let p = plan(&doses, c, now(), 48);
        assert!(!p.is_empty());
        for x in &p {
            assert_eq!(x.title, "Aşı hatırlatması");
            assert!(!x.body.contains("Defne") && !x.body.contains("BCG") && !x.body.contains("OPA"));
        }
        assert!(p.iter().any(|x| x.body == "Yaklaşan bir aşı var. Ayrıntılar için uygulamayı açın."));
        assert!(p.iter().any(|x| x.body == "Bekleyen bir aşı var. Ayrıntılar için uygulamayı açın."));
    }

    #[test]
    fn turkish_suffixes() {
        assert_eq!(genitive("Ali"), "Ali'nin");
        assert_eq!(genitive("Kerem"), "Kerem'in");
        assert_eq!(genitive("Okan"), "Okan'ın");
        assert_eq!(genitive("Defne"), "Defne'nin");
        assert_eq!(genitive("Yusuf"), "Yusuf'un");
        assert_eq!(genitive("Görkem"), "Görkem'in");
        assert_eq!(genitive("Ümit"), "Ümit'in");
        assert_eq!(date_from_text(d(2026, 11, 20)), "20 Kasım'dan");
        assert_eq!(date_from_text(d(2026, 1, 3)), "3 Ocak'tan");
    }

    // ---- Takvim güncelleme bildirimi ----

    fn upd(added: usize, moved: usize) -> reconcile::ScheduleUpdate {
        let r = |code: &str, name: &str, label: &str| reconcile::DoseRefInfo { vaccine_code: code.into(), vaccine_name: name.into(), dose_label: label.into() };
        reconcile::ScheduleUpdate {
            to_version: "2027-01".into(),
            date: "2026-12-04".into(),
            changes: vec![reconcile::ChildChanges {
                child_id: 1,
                child_name: "Defne".into(),
                added: (0..added).map(|_| reconcile::AddedDose { dose: r("KPA", "Konjuge Pnömokok Aşısı", "Rapel"), due_date: "2027-03-01".into() }).collect(),
                moved: (0..moved).map(|_| reconcile::MovedDose { dose: r("KKK", "Kızamık", "1. doz"), old_due: "2027-01-01".into(), new_due: "2027-03-12".into() }).collect(),
                ..Default::default()
            }],
            disclaimer: reconcile::DISCLAIMER.into(),
            kaynak: String::new(),
            kaynak_url: String::new(),
            surum_tarihi: "2027-01".into(),
        }
    }

    fn db_with(u: Option<&reconcile::ScheduleUpdate>) -> rusqlite::Connection {
        let c = crate::db::open_memory();
        if let Some(u) = u {
            store::set_setting(&c, "takvim_guncelleme_ozeti", &serde_json::to_string(u).unwrap()).unwrap();
        }
        c
    }

    fn upd_plan(c: &rusqlite::Connection, at: DateTime<Local>) -> Vec<PlannedNotification> {
        plan_from_db(c, at).unwrap().into_iter().filter(|p| p.id == UPDATE_ID).collect()
    }

    #[test]
    fn update_notification_once_per_version() {
        let c = db_with(Some(&upd(1, 0)));
        let t0 = Local.with_ymd_and_hms(2026, 12, 4, 8, 0, 0).unwrap(); // saat 10 henüz gelmedi
        let p = upd_plan(&c, t0);
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].at, Local.with_ymd_and_hms(2026, 12, 4, 10, 0, 0).unwrap());
        assert_eq!(p[0].title, "Aşı takvimi güncellendi");
        assert_eq!(
            p[0].body,
            "Sağlık Bakanlığı takvimi değişti: Defne için KPA rapel eklendi. Aile hekiminize danışın, aşıları geciktirmeyin."
        );
        // yeniden planlama aynı bildirimi (aynı zaman, aynı kimlik) verir; çift oluşmaz
        let p2 = upd_plan(&c, t0 + Duration::minutes(30));
        assert_eq!(p2, p);
        // zamanı geçtikten sonra aynı sürüm için bir daha eklenmez
        assert!(upd_plan(&c, Local.with_ymd_and_hms(2026, 12, 4, 11, 0, 0).unwrap()).is_empty());
        assert!(upd_plan(&c, Local.with_ymd_and_hms(2026, 12, 5, 8, 0, 0).unwrap()).is_empty());
    }

    #[test]
    fn update_notification_next_day_when_hour_passed() {
        let c = db_with(Some(&upd(0, 1)));
        let p = upd_plan(&c, Local.with_ymd_and_hms(2026, 12, 4, 15, 0, 0).unwrap());
        assert_eq!(p[0].at, Local.with_ymd_and_hms(2026, 12, 5, 10, 0, 0).unwrap());
        assert!(p[0].body.contains("KKK 1. doz tarihi 12 Mart 2027 oldu."), "{}", p[0].body);
    }

    #[test]
    fn update_notification_none_when_nothing_changed() {
        let t0 = Local.with_ymd_and_hms(2026, 12, 4, 8, 0, 0).unwrap();
        assert!(upd_plan(&db_with(None), t0).is_empty());
        // yalnızca yetim/kaldırılan: bildirim yok
        let mut u = upd(0, 0);
        u.changes[0].orphaned.push(reconcile::DoseRefInfo { vaccine_code: "KKK".into(), vaccine_name: "x".into(), dose_label: "y".into() });
        assert!(upd_plan(&db_with(Some(&u)), t0).is_empty());
    }

    #[test]
    fn update_notification_hidden_and_extra_count() {
        let c = db_with(Some(&upd(2, 1)));
        let t0 = Local.with_ymd_and_hms(2026, 12, 4, 8, 0, 0).unwrap();
        assert!(upd_plan(&c, t0)[0].body.ends_with("(+2 değişiklik)"));
        store::set_setting(&c, "notify_hide_content", "1").unwrap();
        assert_eq!(upd_plan(&c, t0)[0].body, "Aşı takviminde güncelleme var.");
    }

    // ---- Diller ----

    fn lang_cfg(lang: Lang) -> PlanConfig {
        PlanConfig { days_before: 1, hour: 10, overdue_repeat_days: 7, hide_content: false, lang }
    }

    #[test]
    fn notifications_in_english_and_arabic() {
        let doses = vec![nd(1, "Defne", "KKK", "1. doz", d(2026, 3, 2)), nd(1, "Defne", "BCG", "Rapel", d(2026, 2, 10))];
        let flu = vec![flu_child(d(2025, 1, 1))];
        let en = plan_with(&doses, &flu, lang_cfg(Lang::En), now(), 48);
        let texts: Vec<String> = en.iter().map(|p| format!("{} | {}", p.title, p.body)).collect();
        assert!(texts.iter().any(|t| t == "Vaccine day | Defne: KKK dose 1 today" || t == "Vaccine reminder | Defne: KKK dose 1 tomorrow"), "{texts:?}");
        assert!(texts.iter().any(|t| t.starts_with("1 vaccine(s) waiting for Defne | BCG booster waiting since 10 February 2026.")), "{texts:?}");
        assert!(texts.iter().any(|t| t.starts_with("Flu vaccine time | It is time for Defne's flu vaccine.")), "{texts:?}");
        assert!(!texts.iter().any(|t| t.contains("aşı") && !t.contains("Aşı")), "{texts:?}");
        let ar = plan_with(&doses, &flu, lang_cfg(Lang::Ar), now(), 48);
        let all: String = ar.iter().map(|p| format!("{} {}\n", p.title, p.body)).collect();
        assert!(all.contains("\u{2068}Defne\u{2069}") && all.contains("\u{2068}KKK\u{2069} الجرعة 1"), "{all}");
        assert!(all.contains("تذكير باللقاح") || all.contains("يوم اللقاح"));
        // gizli içerik: genel metin, ad yok
        let mut c = lang_cfg(Lang::En);
        c.hide_content = true;
        let hidden = plan_with(&doses, &flu, c, now(), 48);
        assert!(hidden.iter().all(|p| !p.body.contains("Defne") && !p.body.contains("KKK")));
        assert!(hidden.iter().any(|p| p.body == "A vaccine is coming up. Open the app for details."));
    }

    #[test]
    fn update_notification_texts_per_language() {
        let u = upd(2, 1);
        assert!(update_body(&u, false, Lang::En).starts_with("The Ministry of Health schedule has changed: KPA booster was added for Defne."));
        assert!(update_body(&u, false, Lang::En).ends_with("(+2 more changes)"));
        let moved = upd(0, 1);
        assert!(update_body(&moved, false, Lang::En).contains("KKK dose 1 date for Defne is now 12 March 2027."));
        let ar = update_body(&moved, false, Lang::Ar);
        assert!(ar.contains("12 مارس 2027") && ar.contains("\u{2068}Defne\u{2069}"), "{ar}");
        assert_eq!(update_body(&u, true, Lang::En), "There is an update to the vaccine schedule.");
        assert_eq!(update_body(&u, true, Lang::Ar), "هناك تحديث في جدول اللقاحات.");
    }

    #[test]
    fn update_notification_follows_the_dil_setting() {
        let c = db_with(Some(&upd(1, 0)));
        store::set_setting(&c, "dil", "en").unwrap();
        let p = upd_plan(&c, Local.with_ymd_and_hms(2026, 12, 4, 8, 0, 0).unwrap());
        assert_eq!(p[0].title, "Vaccine schedule updated");
        assert!(p[0].body.contains("KPA booster was added for Defne."));
        assert!(store::set_setting(&c, "dil", "de").is_err());
    }
}
