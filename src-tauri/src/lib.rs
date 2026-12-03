mod alarm;
mod backup;
mod calendar;
mod commands;
mod db;
mod error;
#[cfg_attr(not(mobile), allow(dead_code))]
mod event;
mod notify;
mod report;
mod share;
mod store;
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
            let conn = db::open(&dir.join("asi_takvimi.db"))
                .map_err(|e| Box::<dyn std::error::Error>::from(e.to_string()))?;
            app.manage(db::Db(Mutex::new(conn)));
            voice::install(app.handle());
            // Her açılışta bildirimleri yeniden kur.
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move { commands::resync(&handle) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_catalog,
            commands::list_children,
            commands::add_child,
            commands::update_child,
            commands::delete_child,
            commands::list_doses,
            commands::update_dose,
            commands::bulk_mark_doses,
            commands::add_custom_dose,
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
            commands::build_report,
            commands::share_report,
            commands::contact_action,
            voice::take_voice_link,
        ])
        .run(tauri::generate_context!())
        .expect("Aşı Takvimi başlatılamadı");
}
