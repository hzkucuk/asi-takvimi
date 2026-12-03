//! Bildirim planlama (saf mantık) ve tauri-plugin-notification ile uygulama.
//!
//! Yaklaşım: her seferinde bekleyen tüm zamanlanmış bildirimler iptal edilir, sonra planned/postponed
//! dozlardan en yakın en fazla `MAX_SCHEDULED` bildirim yeniden kurulur. Kimlikler (child, tarih, tür)
//! üzerinden deterministiktir. Zamanlama yalnızca mobilde yapılır; masaüstünde atlanır.

use crate::calendar;
use crate::error::AppResult;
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

pub(crate) fn dose_label(d: &NotifDose) -> String {
    let name = match &d.custom_name {
        Some(n) => n.clone(),
        None => calendar::short_name(&d.vaccine_code)
            .unwrap_or(&d.vaccine_code)
            .to_string(),
    };
    let mut label = d.dose_label.chars();
    let lower = match label.next() {
        Some(f) => f.to_lowercase().collect::<String>() + label.as_str(),
        None => String::new(),
    };
    format!("{name} {lower}")
}

fn when_text(days_before: i64) -> String {
    match days_before {
        0 => "bugün".to_string(),
        1 => "yarın".to_string(),
        n => format!("{n} gün sonra"),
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
const HIDDEN_BODY_UPCOMING: &str = "Yaklaşan bir aşı var. Ayrıntılar için uygulamayı açın.";
const HIDDEN_BODY_OVERDUE: &str = "Bekleyen bir aşı var. Ayrıntılar için uygulamayı açın.";

#[derive(Debug, Clone, Copy)]
pub struct PlanConfig {
    pub days_before: i64,
    pub hour: u32,
    /// 0 = geciken hatırlatması kapalı.
    pub overdue_repeat_days: i64,
    pub hide_content: bool,
}

fn truncate(mut body: String) -> String {
    if body.chars().count() > 240 {
        body = body.chars().take(237).collect::<String>() + "...";
    }
    body
}

/// Saf planlama: hangi bildirimler kurulmalı. `now` geçmişi elemek için kullanılır.
/// Tür (kind): 0 = X gün önce, 1 = aşı günü, 2 = geciken.
pub fn plan(
    doses: &[NotifDose],
    cfg: PlanConfig,
    now: DateTime<Local>,
    limit: usize,
) -> Vec<PlannedNotification> {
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
                .push(dose_label(d));
        }
    }
    for (key, (name, labels, off)) in groups {
        let Some(at) = fire_time(key.0, cfg.hour) else { continue };
        if at <= soon {
            continue;
        }
        let (title, body) = if cfg.hide_content {
            ("Aşı hatırlatması".to_string(), HIDDEN_BODY_UPCOMING.to_string())
        } else {
            (
                if off == 0 { "Aşı günü" } else { "Aşı hatırlatması" }.to_string(),
                truncate(format!("{name}: {} {}", labels.join(", "), when_text(off))),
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
                ("Aşı hatırlatması".to_string(), HIDDEN_BODY_OVERDUE.to_string())
            } else {
                let mut labels: Vec<String> = list.iter().take(3).map(|d| dose_label(d)).collect();
                if n > 3 {
                    labels.push(format!("ve {} aşı daha", n - 3));
                }
                (
                    format!("{} {n} aşısı bekliyor", genitive(&name)),
                    truncate(format!(
                        "{} {} beri bekliyor. Yapıldıysa işaretleyin, değilse aile hekiminize danışın.",
                        labels.join(", "),
                        date_from_text(earliest)
                    )),
                )
            };
            for k in 0..OVERDUE_MAX_REPEATS {
                let day = start_day + Duration::days(k * cfg.overdue_repeat_days);
                let Some(at) = fire_time(day, cfg.hour) else { continue };
                cands.push(Cand { at, key: (day, child_id, 2), title: title.clone(), body: body.clone() });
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
    };
    let doses = store::pending_for_notifications(conn)?;
    Ok(plan(&doses, cfg, now, MAX_SCHEDULED))
}

#[cfg(mobile)]
pub fn apply<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    planned: &[PlannedNotification],
) -> AppResult<RescheduleReport> {
    use crate::error::AppError;
    use tauri_plugin_notification::{NotificationExt, PermissionState, Schedule};

    let n = app.notification();
    let granted = matches!(n.permission_state(), Ok(PermissionState::Granted));
    if !granted {
        return Ok(RescheduleReport { supported: true, permission_granted: false, scheduled: 0 });
    }
    n.cancel_all().map_err(AppError::internal)?;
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
    Ok(RescheduleReport { supported: true, permission_granted: true, scheduled })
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
        PlanConfig { days_before, hour, overdue_repeat_days: 0, hide_content: false }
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
        let c = PlanConfig { days_before: 0, hour: 10, overdue_repeat_days: 7, hide_content: false };
        let p = plan(&doses, c, now(), 48);
        assert_eq!(p.len(), 8); // 2 çocuk x 4 tekrar
        let ali: Vec<_> = p.iter().filter(|x| x.title.starts_with("Ali Kerem")).collect();
        assert_eq!(ali.len(), 4);
        assert_eq!(ali[0].title, "Ali Kerem'in 3 aşısı bekliyor");
        assert_eq!(
            ali[0].body,
            "KKK 2. doz, Su çiçeği 2. doz, Td rapel 20 Kasım'dan beri bekliyor. Yapıldıysa işaretleyin, değilse aile hekiminize danışın."
        );
        // şimdi 08:00 -> ilk uygun saat bugün 10:00, sonra 7 günde bir
        assert_eq!(ali[0].at.date_naive(), d(2026, 3, 1));
        assert_eq!(ali[1].at.date_naive(), d(2026, 3, 8));
        assert_eq!(ali[3].at.date_naive(), d(2026, 3, 22));
        let ids: HashSet<i32> = p.iter().map(|x| x.id).collect();
        assert_eq!(ids.len(), p.len());
        // kapalıyken hiç yok
        let off = PlanConfig { overdue_repeat_days: 0, ..c };
        assert!(plan(&doses, off, now(), 48).is_empty());
        // saat geçmişse ertesi gün başlar
        let late = Local.with_ymd_and_hms(2026, 3, 1, 11, 0, 0).unwrap();
        let p = plan(&doses, c, late, 48);
        assert_eq!(p[0].at.date_naive(), d(2026, 3, 2));
        // toplam limit
        assert_eq!(plan(&doses, c, now(), 5).len(), 5);
    }

    #[test]
    fn hide_content() {
        let doses = vec![
            nd(1, "Defne", "BCG", "1. doz", d(2026, 3, 10)),
            nd(1, "Defne", "OPA", "1. doz", d(2026, 2, 1)),
        ];
        let c = PlanConfig { days_before: 1, hour: 10, overdue_repeat_days: 7, hide_content: true };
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
}
