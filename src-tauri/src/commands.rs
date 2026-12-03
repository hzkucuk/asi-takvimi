//! Tauri komutları. Hepsi `async`: bildirim eklentisi çağrıları ana iş parçacığını bloklamasın,
//! dosya/diyalog işlemleri ise `spawn_blocking` içinde çalışsın.

use crate::alarm;
use crate::backup::{self, ImportSummary, DEFAULT_KDF, MAX_BACKUP_BYTES};
use crate::calendar::{self, Catalog};
use crate::db::Db;
use crate::error::{AppError, AppResult};
use crate::notify::{self, RescheduleReport};
use crate::report::{self, ReportOptions};
use crate::share::{self, ContactAction, ShareChannel};
use crate::store::{self, Child, ChildInput, Contact, ContactInput, CustomDoseInput, Dose, DoseUpdate, Summary};
use base64::{engine::general_purpose::STANDARD, Engine};
use zeroize::Zeroizing;
use std::collections::BTreeMap;
use std::io::{Read, Write};
use tauri::{AppHandle, Manager, Runtime, State};

/// Veri değiştikten sonra bildirimleri yeniden kurar; hata kullanıcı işlemini bozmaz.
pub fn resync<R: Runtime>(app: &AppHandle<R>) {
    if let Err(e) = reschedule(app) {
        eprintln!("[asi-takvimi] bildirimler yenilenemedi: {e}");
    }
    crate::voice::sync_shortcuts(app);
    crate::alarm::sync(app);
}

fn reschedule<R: Runtime>(app: &AppHandle<R>) -> AppResult<RescheduleReport> {
    let planned = {
        let db = app.state::<Db>();
        let conn = db.conn()?;
        notify::plan_from_db(&conn, chrono::Local::now())?
    };
    notify::apply(app, &planned)
}

#[tauri::command]
pub async fn get_catalog() -> Result<&'static Catalog, AppError> {
    Ok(calendar::catalog())
}

#[tauri::command]
pub async fn list_children(db: State<'_, Db>) -> Result<Vec<Child>, AppError> {
    store::list_children(&*db.conn()?)
}

#[tauri::command]
pub async fn add_child<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    input: ChildInput,
    mark_past_done: bool,
) -> Result<Child, AppError> {
    let child = store::add_child(&mut *db.conn()?, &input, mark_past_done, store::today())?;
    resync(&app);
    Ok(child)
}

#[tauri::command]
pub async fn update_child<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    id: i64,
    input: ChildInput,
) -> Result<Child, AppError> {
    let child = store::update_child(&mut *db.conn()?, id, &input, store::today())?;
    resync(&app);
    Ok(child)
}

#[tauri::command]
pub async fn delete_child<R: Runtime>(app: AppHandle<R>, db: State<'_, Db>, id: i64) -> Result<(), AppError> {
    store::delete_child(&*db.conn()?, id)?;
    resync(&app);
    Ok(())
}

#[tauri::command]
pub async fn list_doses(db: State<'_, Db>, child_id: i64) -> Result<Vec<Dose>, AppError> {
    store::list_doses(&*db.conn()?, child_id)
}

#[tauri::command]
pub async fn update_dose<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    id: i64,
    update: DoseUpdate,
) -> Result<Dose, AppError> {
    let d = store::update_dose(&mut *db.conn()?, id, &update, store::today())?;
    resync(&app);
    Ok(d)
}

#[tauri::command]
pub async fn bulk_mark_doses<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    ids: Vec<i64>,
    status: String,
    done_date: Option<String>,
) -> Result<usize, AppError> {
    let n = store::bulk_mark(&mut *db.conn()?, &ids, &status, done_date.as_deref(), store::today())?;
    resync(&app);
    Ok(n)
}

#[tauri::command]
pub async fn add_custom_dose<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    child_id: i64,
    input: CustomDoseInput,
) -> Result<Dose, AppError> {
    let d = store::add_custom_dose(&mut *db.conn()?, child_id, &input)?;
    resync(&app);
    Ok(d)
}

#[tauri::command]
pub async fn get_summary(db: State<'_, Db>, days: i64) -> Result<Summary, AppError> {
    store::summary(&*db.conn()?, days, store::today())
}

#[tauri::command]
pub async fn get_settings(db: State<'_, Db>) -> Result<BTreeMap<String, String>, AppError> {
    store::get_settings(&*db.conn()?)
}

#[tauri::command]
pub async fn set_setting<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    key: String,
    value: String,
) -> Result<(), AppError> {
    if key == "alarm_enabled" && value.trim() == "1" && alarm::status(&app)? != "authorized" {
        // Yetki yokken alarm açılamaz; ayar kapalı kalır.
        store::set_setting(&*db.conn()?, &key, "0")?;
        return Err(AppError::validation(
            "Alarm izni verilmedi. Açmak için iPhone Ayarlar > Aşı Takvimi bölümünden alarm iznini verin.",
        ));
    }
    store::set_setting(&*db.conn()?, &key, &value)?;
    if key.starts_with("reminder_")
        || key.starts_with("overdue_")
        || key.starts_with("notify_")
        || key.starts_with("alarm_")
    {
        resync(&app);
    }
    Ok(())
}

// ---------- Kişiler (doktor / aile hekimi) ----------

#[tauri::command]
pub async fn list_contacts(db: State<'_, Db>) -> Result<Vec<Contact>, AppError> {
    store::list_contacts(&*db.conn()?)
}

#[tauri::command]
pub async fn add_contact(db: State<'_, Db>, input: ContactInput) -> Result<Contact, AppError> {
    store::add_contact(&mut *db.conn()?, &input)
}

#[tauri::command]
pub async fn update_contact(db: State<'_, Db>, id: i64, input: ContactInput) -> Result<Contact, AppError> {
    store::update_contact(&mut *db.conn()?, id, &input)
}

#[tauri::command]
pub async fn delete_contact(db: State<'_, Db>, id: i64) -> Result<(), AppError> {
    store::delete_contact(&*db.conn()?, id)
}

#[tauri::command]
pub async fn set_child_doctor(db: State<'_, Db>, child_id: i64, contact_id: Option<i64>) -> Result<(), AppError> {
    store::set_child_doctor(&*db.conn()?, child_id, contact_id)
}

// ---------- Rapor ve paylaşma ----------

/// Çocuğun raporunu veritabanından üretir (bugünün tarihi sunucuda alınır).
fn make_report(db: &Db, child_id: i64, options: ReportOptions) -> AppResult<(String, Child)> {
    let conn = db.conn()?;
    let child = store::get_child(&conn, child_id)?;
    let doses = store::list_doses(&conn, child_id)?;
    let doctor = match child.doctor_id {
        Some(id) => Some(store::get_contact(&conn, id)?),
        None => None,
    };
    let text = report::build_report(&child, doctor.as_ref(), &doses, options, store::today());
    Ok((text, child))
}

#[tauri::command]
pub async fn build_report(db: State<'_, Db>, child_id: i64, options: ReportOptions) -> Result<String, AppError> {
    Ok(make_report(&db, child_id, options)?.0)
}

/// Raporu seçilen kanalla açar. Alıcı yalnızca `contact_id` ile veritabanından okunur;
/// URL ve metin tamamen Rust'ta kurulur.
///
/// `system`: mobilde yerel paylaşım menüsü; MASAÜSTÜNDE desteklenmez ve Doğrulama hatası döner
/// (ön yüz bu durumda `build_report` metnini panoya kopyalamalıdır).
#[tauri::command]
pub async fn share_report<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    child_id: i64,
    options: ReportOptions,
    channel: ShareChannel,
    contact_id: Option<i64>,
) -> Result<(), AppError> {
    let (text, child) = make_report(&db, child_id, options)?;
    let contact = match contact_id {
        Some(id) => Some(store::get_contact(&*db.conn()?, id)?),
        None => None,
    };
    let subject = format!("Aşı Karnesi — {}", report::sanitize(&child.name, 60));
    let phone = contact.as_ref().and_then(|c| c.phone.as_deref());
    let email = contact.as_ref().and_then(|c| c.email.as_deref());
    match channel {
        ShareChannel::System => {
            #[cfg(mobile)]
            {
                use tauri_plugin_asi_share::ShareExt;
                app.share().share_text(&text).map_err(|e| {
                    eprintln!("[asi-takvimi] paylaşım menüsü açılamadı: {e}");
                    AppError::validation("Paylaşım menüsü açılamadı.")
                })
            }
            #[cfg(not(mobile))]
            {
                Err(AppError::validation(
                    "Bu cihazda sistem paylaşım menüsü yok. Raporu kopyalayıp istediğiniz uygulamaya yapıştırın.",
                ))
            }
        }
        ShareChannel::Whatsapp => share::open(&app, &share::whatsapp_url(phone, Some(&text))?),
        ShareChannel::Email => share::open(&app, &share::mailto_url(email, &subject, Some(&text))?),
        ShareChannel::Sms => share::open(&app, &share::sms_url(phone, &text, cfg!(target_os = "ios"))?),
    }
}

/// Kayıtlı kişiyi arar / WhatsApp sohbeti açar / boş e-posta başlatır.
#[tauri::command]
pub async fn contact_action<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    contact_id: i64,
    action: ContactAction,
) -> Result<(), AppError> {
    let c = store::get_contact(&*db.conn()?, contact_id)?;
    let url = match action {
        ContactAction::Call => share::tel_url(c.phone.as_deref().ok_or_else(no_phone)?)?,
        ContactAction::Whatsapp => share::whatsapp_url(Some(c.phone.as_deref().ok_or_else(no_phone)?), None)?,
        ContactAction::Email => share::mailto_url(
            Some(c.email.as_deref().ok_or_else(|| AppError::validation("Bu kişi için e-posta adresi kayıtlı değil."))?),
            "",
            None,
        )?,
    };
    share::open(&app, &url)
}

fn no_phone() -> AppError {
    AppError::validation("Bu kişi için telefon numarası kayıtlı değil.")
}

// ---------- Bildirimler ----------

#[tauri::command]
pub async fn reschedule_notifications<R: Runtime>(app: AppHandle<R>) -> Result<RescheduleReport, AppError> {
    reschedule(&app)
}

/// "granted" | "denied" | "prompt" | "unsupported". `request=true` ise sistem izin penceresini açar.
#[tauri::command]
pub async fn notification_permission<R: Runtime>(app: AppHandle<R>, request: bool) -> Result<String, AppError> {
    #[cfg(mobile)]
    {
        use tauri_plugin_notification::{NotificationExt, PermissionState};
        let n = app.notification();
        let st = if request { n.request_permission() } else { n.permission_state() }
            .map_err(AppError::internal)?;
        if matches!(st, PermissionState::Granted) {
            resync(&app);
        }
        Ok(match st {
            PermissionState::Granted => "granted",
            PermissionState::Denied => "denied",
            _ => "prompt",
        }
        .to_string())
    }
    #[cfg(not(mobile))]
    {
        let _ = (app, request);
        Ok("unsupported".to_string())
    }
}

// ---------- Alarm (iOS AlarmKit) ----------

/// "unsupported" | "not_determined" | "authorized" | "denied". Android ve masaüstünde "unsupported".
#[tauri::command]
pub async fn alarm_status<R: Runtime>(app: AppHandle<R>) -> Result<String, AppError> {
    alarm::status(&app)
}

/// Gerekirse sistem yetki penceresini açar; sonuç `alarm_status` ile aynı değerlerdir.
/// Reddedilmişse açık olan `alarm_enabled` ayarı kapatılır.
#[tauri::command]
pub async fn alarm_request<R: Runtime>(app: AppHandle<R>, db: State<'_, Db>) -> Result<String, AppError> {
    let st = alarm::request(&app)?;
    if st == "denied" {
        store::set_setting(&*db.conn()?, "alarm_enabled", "0")?;
    }
    resync(&app);
    Ok(st)
}

// ---------- Takvime ekle ----------

/// Dozu takvime ekleme ekranını açar. Başlık/tarih/açıklama burada veritabanından kurulur.
#[tauri::command]
pub async fn add_dose_to_calendar<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    dose_id: i64,
) -> Result<(), AppError> {
    #[cfg(not(mobile))]
    {
        let _ = (&app, &db, dose_id);
        Err(AppError::validation("Bu cihazda takvim entegrasyonu yok."))
    }
    #[cfg(mobile)]
    {
        use tauri_plugin_asi_native::{NativeError, NativeExt};
        let event = {
            let conn = db.conn()?;
            let dose = store::get_dose(&conn, dose_id)?;
            if !matches!(dose.status.as_str(), "planned" | "postponed") {
                return Err(AppError::validation("Bu doz zaten kaydedilmiş; takvime eklenecek bir şey yok."));
            }
            let date = crate::validate::parse_date(&dose.due_date, "Vade tarihi")?;
            let now = chrono::Local::now();
            if date < now.date_naive() {
                return Err(AppError::validation("Geçmiş tarihli doz takvime eklenemez."));
            }
            let child = store::get_child(&conn, dose.child_id)?;
            let settings = store::get_settings(&conn)?;
            let label = |d: &store::Dose| {
                let name = if d.is_custom {
                    d.vaccine_name.clone()
                } else {
                    calendar::short_name(&d.vaccine_code).unwrap_or(&d.vaccine_name).to_string()
                };
                format!("{name} {}", d.dose_label)
            };
            // İstenen doz önce; aynı gün aynı çocuğun bekleyen diğer dozları (toplam en çok 4).
            let mut labels = vec![label(&dose)];
            for d in store::list_doses(&conn, dose.child_id)? {
                if d.id != dose.id && d.due_date == dose.due_date && matches!(d.status.as_str(), "planned" | "postponed") {
                    labels.push(label(&d));
                }
            }
            crate::event::build(
                &child.name,
                &labels,
                date,
                settings["notify_hide_content"] == "1",
                settings["reminder_hour"].parse().unwrap_or(10),
                now,
            )
        };
        app.native().add_to_calendar(event.payload()).map_err(|e| match e {
            NativeError::NoCalendarApp => {
                AppError::validation("Bu cihazda takvim uygulaması bulunamadı. Bir takvim uygulaması kurup tekrar deneyin.")
            }
            NativeError::Unsupported => AppError::validation("Bu cihazda takvim entegrasyonu yok."),
            NativeError::Other(d) => AppError::internal(d),
        })
    }
}

// ---------- Yedek ----------

fn check_b64_len(s: &str) -> AppResult<()> {
    if s.len() > MAX_BACKUP_BYTES / 3 * 4 + 8 {
        return Err(AppError::backup("Yedek dosyası çok büyük (en fazla 10 MB)."));
    }
    Ok(())
}

/// Parola ile şifrelenmiş yedeği base64 metin olarak döndürür.
#[tauri::command]
pub async fn export_backup(db: State<'_, Db>, password: String) -> Result<String, AppError> {
    let password = Zeroizing::new(password);
    let bytes = backup::export(&*db.conn()?, &password, DEFAULT_KDF)?;
    Ok(STANDARD.encode(bytes))
}

#[tauri::command]
pub async fn import_backup<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    data_base64: String,
    password: String,
) -> Result<ImportSummary, AppError> {
    let password = Zeroizing::new(password);
    check_b64_len(&data_base64)?;
    let bytes = STANDARD
        .decode(data_base64.trim())
        .map_err(|_| AppError::backup("Yedek dosyası geçersiz."))?;
    let s = backup::import(&mut *db.conn()?, &bytes, &password, store::today())?;
    resync(&app);
    Ok(s)
}

/// Sistem "kaydet" penceresini açıp yedeği dosyaya yazar. İptal edilirse `None`, başarıda dosya adı/URI.
/// Yazma Rust tarafında (tauri-plugin-fs `open`) yapılır: Android content:// ve iOS URL'leri çalışır,
/// ön yüze dosya sistemi izni verilmez.
#[tauri::command]
pub async fn save_backup_file<R: Runtime>(
    app: AppHandle<R>,
    password: String,
) -> Result<Option<String>, AppError> {
    let password = Zeroizing::new(password);
    use tauri_plugin_dialog::DialogExt;
    use tauri_plugin_fs::{FsExt, OpenOptions};
    tauri::async_runtime::spawn_blocking(move || -> AppResult<Option<String>> {
        let bytes = {
            let db = app.state::<Db>();
            let conn = db.conn()?;
            backup::export(&conn, &password, DEFAULT_KDF)?
        };
        let name = format!("asi-takvimi-yedek-{}.asitakvimi", chrono::Local::now().format("%Y-%m-%d"));
        let Some(path) = app
            .dialog()
            .file()
            .set_file_name(name)
            .add_filter("Aşı Takvimi yedeği", &["asitakvimi"])
            .blocking_save_file()
        else {
            return Ok(None);
        };
        let shown = path.to_string();
        let mut opts = OpenOptions::new();
        opts.write(true).truncate(true).create(true);
        let mut f = app.fs().open(path, opts).map_err(AppError::internal)?;
        f.write_all(&bytes).map_err(AppError::internal)?;
        f.flush().map_err(AppError::internal)?;
        Ok(Some(shown))
    })
    .await
    .map_err(AppError::internal)?
}

/// Sistem "aç" penceresiyle yedek seçtirir ve içe aktarır. İptalde `None`.
/// Dosya boyutu 10 MB + 1 bayta kadar okunur; fazlası reddedilir.
#[tauri::command]
pub async fn load_backup_file<R: Runtime>(
    app: AppHandle<R>,
    password: String,
) -> Result<Option<ImportSummary>, AppError> {
    let password = Zeroizing::new(password);
    use tauri_plugin_dialog::DialogExt;
    use tauri_plugin_fs::{FsExt, OpenOptions};
    let res = tauri::async_runtime::spawn_blocking(move || -> AppResult<Option<ImportSummary>> {
        let Some(path) = app.dialog().file().blocking_pick_file() else {
            return Ok(None);
        };
        let mut opts = OpenOptions::new();
        opts.read(true);
        let f = app.fs().open(path, opts).map_err(AppError::internal)?;
        let mut buf = Vec::new();
        f.take(MAX_BACKUP_BYTES as u64 + 1)
            .read_to_end(&mut buf)
            .map_err(AppError::internal)?;
        let db = app.state::<Db>();
        let s = backup::import(&mut *db.conn()?, &buf, &password, store::today())?;
        resync(&app);
        Ok(Some(s))
    })
    .await
    .map_err(AppError::internal)?;
    res
}
