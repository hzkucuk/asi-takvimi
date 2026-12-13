mod alarm;
mod backup;
mod calendar;
mod commands;
mod db;
mod demo;
mod enabiz;
mod error;
mod growth;
mod gunluk;
mod kart_okuma;
mod i18n;
#[cfg_attr(not(mobile), allow(dead_code))]
mod event;
mod notify;
mod oto_yedek;
mod reconcile;
mod photos;
mod report;
mod share;
mod store;
mod sync;
mod validate;
mod voice;

use std::sync::Mutex;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        // Opener yalnızca Rust'tan (share.rs) kullanılır; JS tıklama betiği kapalı, capabilities boş.
        .plugin(tauri_plugin_opener::Builder::new().open_js_links_on_click(false).build())
        .plugin(tauri_plugin_asi_share::init())
        // AlarmKit alarmı + takvime ekle: yalnızca Rust'tan çağrılır, JS'e komut/izin açılmaz.
        .plugin(tauri_plugin_asi_native::init())
        .manage(alarm::AlarmSig::default())
        // Derin bağlantı: JS'e izin verilmez; URL yalnızca Rust'ta (voice.rs) alınıp doğrulanır.
        .plugin(tauri_plugin_deep_link::init())
        .plugin(voice::plugin())
        .setup(|app| {
            // Veritabanı her zaman uygulama veri dizininde (paket dizininde değil).
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            gunluk::init(&dir);
            let conn = db::open(&dir.join("asi_takvimi.db"))
                .map_err(|e| Box::<dyn std::error::Error>::from(e.to_string()))?;
            // Takvim sürümü yükseltmesi: yeni katalogdaki değişiklikleri mevcut çocuklara uygula.
            let mut conn = conn;
            if let Err(e) = reconcile::reconcile_schedule(&mut conn, store::today(), calendar::catalog(), calendar::SCHEDULE_VERSION) {
                gunluk::error(&format!("takvim güncellemesi uygulanamadı: {e}"));
            }
            // Eşitlemede reddedilen/bekleyen satırları (yeni katalog, geç gelen ebeveyn) yeniden dene.
            if sync::in_family(&conn) {
                if let Err(e) = sync::apply::retry_pending(&mut conn, &dir.join(photos::PHOTO_DIR), store::today()) {
                    gunluk::error(&format!("bekleyen eşitleme satırları işlenemedi: {e}"));
                }
            }
            i18n::set_current(i18n::from_db(&conn));
            app.manage(db::Db(Mutex::new(conn)));
            voice::install(app.handle());
            // Her açılışta bildirimleri yeniden kur.
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move { commands::resync(&handle) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_catalog,
            commands::auto_backups,
            commands::auto_backup_restore,
            commands::error_log_read,
            commands::error_log_clear,
            commands::error_log_client,
            commands::error_log_share,
            commands::list_children,
            commands::add_child,
            commands::update_child,
            commands::delete_child,
            commands::list_doses,
            commands::update_dose,
            commands::bulk_mark_doses,
            commands::add_custom_dose,
            commands::enabiz_pick,
            commands::debug_boot,
            commands::enabiz_apply,
            commands::card_ocr_preview,
            commands::get_summary,
            commands::get_settings,
            commands::set_setting,
            commands::reschedule_notifications,
            commands::notification_permission,
            commands::alarm_status,
            commands::alarm_request,
            commands::add_dose_to_calendar,
            commands::export_backup,
            commands::import_backup,
            commands::save_backup_file,
            commands::load_backup_file,
            commands::list_contacts,
            commands::add_contact,
            commands::update_contact,
            commands::delete_contact,
            commands::set_child_doctor,
            commands::list_growth,
            commands::add_growth,
            commands::update_growth,
            commands::delete_growth,
            commands::growth_percentiles,
            commands::growth_curves,
            commands::list_reactions,
            commands::add_reaction,
            commands::update_reaction,
            commands::delete_reaction,
            commands::photo_import,
            commands::photo_list,
            commands::photo_update,
            commands::photo_delete,
            commands::photo_data,
            commands::family_create,
            commands::family_invite,
            commands::family_join_preview,
            commands::family_join,
            commands::family_status,
            commands::family_leave,
            commands::family_remove_peer,
            commands::sync_export,
            commands::sync_preview,
            commands::sync_apply,
            commands::sync_discard,
            commands::sync_confirm_match,
            commands::schedule_update_summary,
            commands::schedule_update_dismiss,
            commands::build_report,
            commands::share_report,
            commands::contact_action,
            commands::open_source,
            commands::open_country_source,
            voice::take_voice_link,
        ])
        .run(tauri::generate_context!())
        .expect("Aşı Takvimi başlatılamadı");
}
