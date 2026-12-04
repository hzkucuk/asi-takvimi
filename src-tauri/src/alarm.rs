//! iOS AlarmKit aşı günü alarmı: planlama (saf mantık) ve yerel eklentiyle senkron.
//!
//! Alarm isteğe bağlıdır (`alarm_enabled`, varsayılan kapalı). Plan Rust'ta kurulur; iOS eklentisi
//! uygulamanın daha önce kurduğu TÜM alarmları iptal edip bu listeyi yeniden kurar. Kimlikler
//! (çocuk + gün) üzerinden deterministik UUID'dir. Android ve masaüstünde işlem yoktur ("unsupported").

use crate::error::{AppError, AppResult};
use crate::i18n::{self, Lang};
use crate::notify::{dose_label_l, fire_time};
use crate::report::sanitize;
use crate::store::{self, NotifDose};
use chrono::{DateTime, Duration, Local, NaiveDate};
use std::collections::BTreeMap;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, Runtime};

/// En fazla kurulacak alarm sayısı.
pub const MAX_ALARMS: usize = 10;
/// Bugünden itibaren bakılan gün sayısı.
pub const HORIZON_DAYS: i64 = 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedAlarm {
    pub id: String,
    pub at: DateTime<Local>,
    pub title: String,
    /// Aşı kısa adları; "içeriği gizle" açıkken yok.
    pub body: Option<String>,
}

fn fnv64(s: &str, seed: u64) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ seed;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// (çocuk, gün) -> deterministik UUID (sürüm 5 biçiminde, küçük harf).
pub fn alarm_uuid(child_id: i64, date: NaiveDate) -> String {
    let key = format!("asi-alarm|{child_id}|{date}");
    let mut b = [0u8; 16];
    b[..8].copy_from_slice(&fnv64(&key, 0).to_be_bytes());
    b[8..].copy_from_slice(&fnv64(&key, 0x9e37_79b9_7f4a_7c15).to_be_bytes());
    b[6] = (b[6] & 0x0f) | 0x50;
    b[8] = (b[8] & 0x3f) | 0x80;
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

/// Saf planlama. Yalnızca bugün ve sonraki `HORIZON_DAYS` gün içindeki dozlar; geçmiş (saati geçmiş dahil)
/// elenir; (çocuk, gün) gruplanır; en erken `MAX_ALARMS` alarm.
#[cfg(test)]
pub fn plan(doses: &[NotifDose], hour: u32, hide_content: bool, now: DateTime<Local>) -> Vec<PlannedAlarm> {
    plan_l(doses, hour, hide_content, Lang::Tr, now)
}

pub fn plan_l(doses: &[NotifDose], hour: u32, hide_content: bool, lang: Lang, now: DateTime<Local>) -> Vec<PlannedAlarm> {
    let today = now.date_naive();
    let last = today + Duration::days(HORIZON_DAYS);
    let soon = now + Duration::minutes(1);
    let mut groups: BTreeMap<(NaiveDate, i64), (String, Vec<String>)> = BTreeMap::new();
    for d in doses.iter().filter(|d| d.due_date >= today && d.due_date <= last) {
        groups
            .entry((d.due_date, d.child_id))
            .or_insert_with(|| (d.child_name.clone(), vec![]))
            .1
            .push(dose_label_l(lang, d));
    }
    let mut out = vec![];
    for ((date, child_id), (name, labels)) in groups {
        let Some(at) = fire_time(date, hour) else { continue };
        if at <= soon {
            continue;
        }
        let (title, body) = if hide_content {
            (i18n::t(lang, "e.hidden", &[]), None)
        } else {
            (
                format!("{}: {}", i18n::t(lang, "n.day", &[]), i18n::iso(lang, &sanitize(&name, 60))),
                Some(sanitize(&i18n::join(lang, &labels), 200)),
            )
        };
        out.push(PlannedAlarm { id: alarm_uuid(child_id, date), at, title, body });
    }
    out.sort_by(|a, b| a.at.cmp(&b.at).then(a.id.cmp(&b.id)));
    out.truncate(MAX_ALARMS);
    out
}

/// Eklentiye giden JSON; aynı zamanda "değişti mi" imzasıdır.
fn payload(alarms: &[PlannedAlarm]) -> serde_json::Value {
    serde_json::Value::Array(
        alarms
            .iter()
            .map(|a| serde_json::json!({ "id": a.id, "at": a.at.timestamp(), "title": a.title, "body": a.body }))
            .collect(),
    )
}

/// Son gönderilen alarm listesi imzası; değişmediyse yerel çağrı yapılmaz.
#[derive(Default)]
pub struct AlarmSig(Mutex<Option<String>>);

/// "unsupported" | "not_determined" | "authorized" | "denied"
pub fn status<R: Runtime>(app: &AppHandle<R>) -> AppResult<String> {
    use tauri_plugin_asi_native::NativeExt;
    app.native().alarm_status().map_err(|e| AppError::internal(format!("{e:?}")))
}

pub fn request<R: Runtime>(app: &AppHandle<R>) -> AppResult<String> {
    use tauri_plugin_asi_native::NativeExt;
    app.native().alarm_request().map_err(|e| AppError::internal(format!("{e:?}")))
}

/// Ayara göre alarmları senkronlar. Yetki yokken açık ayar kapatılır. Hata kullanıcı işlemini bozmaz.
pub fn sync<R: Runtime>(app: &AppHandle<R>) {
    // Yalnızca iOS'ta anlamlı.
    if !cfg!(target_os = "ios") {
        return;
    }
    let planned = {
        let db = app.state::<crate::db::Db>();
        let Ok(conn) = db.conn() else { return };
        let Ok(settings) = store::get_settings(&conn) else { return };
        if settings["alarm_enabled"] != "1" {
            vec![]
        } else if !matches!(status(app).as_deref(), Ok("authorized")) {
            // İzin geri alınmış/reddedilmiş: ayar kapatılır, ön yüz bir sonraki açılışta kapalı görür.
            let _ = store::set_setting(&conn, "alarm_enabled", "0");
            vec![]
        } else {
            let hour = settings["reminder_hour"].parse().unwrap_or(10);
            let hide = settings["notify_hide_content"] == "1";
            match store::pending_for_notifications(&conn) {
                Ok(doses) => plan_l(&doses, hour, hide, Lang::from_code(&settings["dil"]), Local::now()),
                Err(_) => return,
            }
        }
    };
    let value = payload(&planned);
    let sig = value.to_string();
    {
        let state = app.state::<AlarmSig>();
        let Ok(mut last) = state.0.lock() else { return };
        if last.as_deref() == Some(sig.as_str()) {
            return;
        }
        *last = Some(sig);
    }
    use tauri_plugin_asi_native::NativeExt;
    if let Err(e) = app.native().sync_alarms(value) {
        eprintln!("[asi-takvimi] alarmlar güncellenemedi: {e:?}");
        // Başarısızsa bir sonraki çağrıda yeniden denensin.
        if let Ok(mut last) = app.state::<AlarmSig>().0.lock() {
            *last = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }
    fn nd(child: i64, name: &str, code: &str, label: &str, due: NaiveDate) -> NotifDose {
        NotifDose { child_id: child, child_name: name.into(), vaccine_code: code.into(), custom_name: None, dose_label: label.into(), due_date: due }
    }
    fn now() -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 3, 1, 8, 0, 0).unwrap()
    }

    #[test]
    fn groups_by_child_and_day() {
        let doses = vec![
            nd(1, "Ali", "KKK", "1. doz", d(2026, 3, 5)),
            nd(1, "Ali", "HEPB", "2. doz", d(2026, 3, 5)),
            nd(2, "Ayşe", "KKK", "1. doz", d(2026, 3, 5)),
        ];
        let p = plan(&doses, 10, false, now());
        assert_eq!(p.len(), 2);
        assert_eq!(p[0].title, "Aşı günü: Ali");
        assert!(p[0].body.as_deref().unwrap().contains(", "));
        assert_eq!(p[1].title, "Aşı günü: Ayşe");
        assert_ne!(p[0].id, p[1].id);
    }

    #[test]
    fn excludes_past_and_beyond_sixty_days() {
        let doses = vec![
            nd(1, "Ali", "KKK", "1. doz", d(2026, 2, 28)),
            nd(1, "Ali", "KKK", "2. doz", d(2026, 4, 30)), // 60. gün
            nd(1, "Ali", "KKK", "3. doz", d(2026, 5, 1)),  // 61. gün
        ];
        let p = plan(&doses, 10, false, now());
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].at.date_naive(), d(2026, 4, 30));
    }

    #[test]
    fn today_only_if_hour_not_passed() {
        let doses = vec![nd(1, "Ali", "KKK", "1. doz", d(2026, 3, 1))];
        assert_eq!(plan(&doses, 10, false, now()).len(), 1);
        assert!(plan(&doses, 8, false, now()).is_empty());
        assert!(plan(&doses, 7, false, now()).is_empty());
    }

    #[test]
    fn at_most_ten_earliest() {
        let doses: Vec<_> = (0..15).map(|i| nd(1, "Ali", "KKK", "1. doz", d(2026, 3, 2) + Duration::days(i))).collect();
        let p = plan(&doses, 10, false, now());
        assert_eq!(p.len(), MAX_ALARMS);
        assert_eq!(p[9].at.date_naive(), d(2026, 3, 11));
    }

    #[test]
    fn hidden_content_has_no_name_or_vaccine() {
        let doses = vec![nd(1, "Ali", "KKK", "1. doz", d(2026, 3, 5))];
        let p = plan(&doses, 10, true, now());
        assert_eq!(p[0].title, "Aşı randevusu");
        assert!(p[0].body.is_none());
        let json = payload(&p).to_string();
        assert!(!json.contains("Ali") && !json.contains("KKK"));
    }

    #[test]
    fn uuid_is_deterministic_and_valid() {
        let a = alarm_uuid(1, d(2026, 3, 5));
        assert_eq!(a, alarm_uuid(1, d(2026, 3, 5)));
        assert_ne!(a, alarm_uuid(2, d(2026, 3, 5)));
        assert_ne!(a, alarm_uuid(1, d(2026, 3, 6)));
        assert_eq!(a.len(), 36);
        assert_eq!(&a[14..15], "5");
    }
}
