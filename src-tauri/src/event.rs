//! "Takvime ekle": etkinlik başlığı/açıklaması/zamanı Rust'ta veritabanındaki dozlardan kurulur.
//! Ön yüzden yalnızca `dose_id` gelir; yerel köprüye (Android `ACTION_INSERT`, iOS EventKitUI) hazır
//! etkinlik verilir ve kullanıcı takvim ekranında onaylar.

use crate::i18n::{self, Lang};
use crate::notify::fire_time;
use crate::report::sanitize;
use chrono::{DateTime, Local, NaiveDate};
use serde_json::{json, Value};

/// Aynı gün başlığa/açıklamaya eklenecek en fazla doz.
pub const MAX_DOSES: usize = 4;
const TITLE_MAX: usize = 120;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarEvent {
    pub date: NaiveDate,
    pub title: String,
    pub description: String,
    /// Aşı günü sabah `reminder_hour` için etkinlik alarmı (Unix saniye); saat geçmişse yok.
    pub alarm_at: Option<i64>,
}

/// `labels`: "KKK 1. doz" biçiminde, ilk eleman istenen doz. En fazla `MAX_DOSES` kullanılır.
pub fn build(child_name: &str, labels: &[String], date: NaiveDate, hide: bool, hour: u32, lang: Lang, now: DateTime<Local>) -> CalendarEvent {
    let labels: Vec<String> = labels.iter().take(MAX_DOSES).map(|l| sanitize(l, 60)).collect();
    let (title, description) = if hide {
        (i18n::t(lang, "e.hidden", &[]), i18n::t(lang, "e.note", &[]))
    } else {
        let joined = i18n::join(lang, &labels);
        (
            sanitize(
                &i18n::t(lang, "e.title", &[("name", &i18n::iso(lang, &sanitize(child_name, 60))), ("labels", &joined)]),
                TITLE_MAX,
            ),
            i18n::t(lang, "e.desc", &[("labels", &joined), ("note", &i18n::t(lang, "e.note", &[]))]),
        )
    };
    let alarm_at = fire_time(date, hour).filter(|t| *t > now).map(|t| t.timestamp());
    CalendarEvent { date, title, description, alarm_at }
}

impl CalendarEvent {
    /// Yerel köprü yükü. `beginMs/endMs`: tüm gün etkinliği için UTC gece yarısı (Android).
    pub fn payload(&self) -> Value {
        let begin = self.date.and_hms_opt(0, 0, 0).map(|t| t.and_utc().timestamp() * 1000).unwrap_or(0);
        json!({
            "date": self.date.format("%Y-%m-%d").to_string(),
            "title": self.title,
            "description": self.description,
            "alarmAt": self.alarm_at,
            "beginMs": begin,
            "endMs": begin + 86_400_000,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn d(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 3, day).unwrap()
    }
    fn now() -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 3, 1, 8, 0, 0).unwrap()
    }

    #[test]
    fn builds_title_and_description() {
        let e = build("Ali", &["KKK 1. doz".into(), "Hepatit B 2. doz".into()], d(5), false, 10, Lang::Tr, now());
        assert_eq!(e.title, "Aşı: Ali — KKK 1. doz, Hepatit B 2. doz");
        assert!(e.description.contains("Resmi kayıt için e-Nabız / aile hekimi."));
        assert!(e.alarm_at.is_some());
    }

    #[test]
    fn hidden_has_no_names() {
        let e = build("Ali", &["KKK 1. doz".into()], d(5), true, 10, Lang::Tr, now());
        assert_eq!(e.title, "Aşı randevusu");
        assert!(!e.description.contains("Ali") && !e.description.contains("KKK"));
    }

    #[test]
    fn at_most_four_doses_and_no_past_alarm() {
        let labels: Vec<String> = (1..=6).map(|i| format!("A{i} 1. doz")).collect();
        let e = build("Ali", &labels, d(1), false, 7, Lang::Tr, now());
        assert!(e.title.contains("A4") && !e.title.contains("A5"));
        assert_eq!(e.alarm_at, None);
    }

    #[test]
    fn payload_all_day_bounds() {
        let p = build("Ali", &["KKK 1. doz".into()], d(5), false, 10, Lang::Tr, now()).payload();
        assert_eq!(p["date"], "2026-03-05");
        assert_eq!(p["endMs"].as_i64().unwrap() - p["beginMs"].as_i64().unwrap(), 86_400_000);
    }

    #[test]
    fn event_in_english_and_arabic() {
        let l = vec!["KKK dose 1".to_string()];
        let en = build("Ali", &l, d(5), false, 10, Lang::En, now());
        assert_eq!(en.title, "Vaccine: Ali — KKK dose 1");
        assert!(en.description.starts_with("Vaccines: KKK dose 1\n\nAdded from the Aşı Takvimi app."));
        assert_eq!(build("Ali", &l, d(5), true, 10, Lang::En, now()).title, "Vaccine appointment");
        let ar = build("Ali", &l, d(5), false, 10, Lang::Ar, now());
        assert!(ar.title.starts_with("اللقاح: \u{2068}Ali\u{2069}"), "{}", ar.title);
    }
}
