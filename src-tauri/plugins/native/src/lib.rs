//! Yerel köprü (yalnızca mobil):
//! - iOS AlarmKit: `alarm_status`, `alarm_request`, `sync_alarms` (iOS 26+; daha eskisinde "unsupported").
//! - Takvime ekle: Android `ACTION_INSERT` (izin yok), iOS `EKEventEditViewController` (iOS 17+ izin gerektirmez).
//!
//! Eklentinin JS'e açılan komutu yoktur; yalnızca Rust'tan çağrılır. Yük (başlık, tarih, açıklama)
//! tamamen Rust'ta veritabanından kurulur.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::{
    plugin::{Builder, TauriPlugin},
    AppHandle, Manager, Runtime,
};

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_asi_native);

#[cfg(target_os = "android")]
const PLUGIN_IDENTIFIER: &str = "com.zafersoftware.asitakvimi.calendar";

/// Yerel çağrı hatası. `NoCalendarApp`: cihazda etkinlik ekleyebilecek takvim uygulaması yok.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativeError {
    NoCalendarApp,
    Unsupported,
    Other(String),
}

pub struct Native<R: Runtime> {
    #[cfg(mobile)]
    handle: tauri::plugin::PluginHandle<R>,
    /// iOS: `.asitakvimi` dosyası açıldığında önbelleğe kopyalanan yol; JS `take_pending_sync_file` ile alır.
    #[cfg_attr(not(any(target_os = "ios", target_os = "macos")), allow(dead_code))]
    pending_sync: std::sync::Mutex<Option<String>>,
    #[cfg(not(mobile))]
    _marker: std::marker::PhantomData<fn() -> R>,
}

#[cfg(mobile)]
fn map_err(e: tauri::plugin::mobile::PluginInvokeError) -> NativeError {
    use tauri::plugin::mobile::PluginInvokeError;
    match e {
        PluginInvokeError::InvokeRejected(r) if r.code.as_deref() == Some("no_calendar") => NativeError::NoCalendarApp,
        other => NativeError::Other(other.to_string()),
    }
}

impl<R: Runtime> Native<R> {
    /// "unsupported" | "not_determined" | "authorized" | "denied". Yalnızca iOS 26+ destekler.
    pub fn alarm_status(&self) -> Result<String, NativeError> {
        self.alarm_call("alarmStatus", json!({}))
    }

    /// Yetki penceresini (gerekirse) açar; aynı dört değerden birini döner.
    pub fn alarm_request(&self) -> Result<String, NativeError> {
        self.alarm_call("alarmRequest", json!({}))
    }

    /// Uygulamanın daha önce kurduğu TÜM alarmları iptal edip `alarms` listesini kurar.
    /// Boş liste hepsini iptal eder. Yalnızca iOS.
    pub fn sync_alarms(&self, alarms: Value) -> Result<(), NativeError> {
        #[cfg(target_os = "ios")]
        {
            self.handle
                .run_mobile_plugin::<()>("syncAlarms", json!({ "alarms": alarms }))
                .map_err(map_err)
        }
        #[cfg(not(target_os = "ios"))]
        {
            let _ = alarms;
            Err(NativeError::Unsupported)
        }
    }

    /// Hazır kurulmuş takvim etkinliğini sistem takvim ekranında kullanıcıya gösterir.
    pub fn add_to_calendar(&self, event: Value) -> Result<(), NativeError> {
        #[cfg(mobile)]
        {
            self.handle.run_mobile_plugin::<()>("addToCalendar", event).map_err(map_err)
        }
        #[cfg(not(mobile))]
        {
            let _ = event;
            Err(NativeError::Unsupported)
        }
    }

    #[cfg(target_os = "ios")]
    fn alarm_call(&self, cmd: &str, args: Value) -> Result<String, NativeError> {
        let v = self.handle.run_mobile_plugin::<Value>(cmd, args).map_err(map_err)?;
        Ok(v.get("status").and_then(Value::as_str).unwrap_or("unsupported").to_string())
    }

    #[cfg(not(target_os = "ios"))]
    fn alarm_call(&self, _cmd: &str, _args: Value) -> Result<String, NativeError> {
        Ok("unsupported".to_string())
    }
}

// ---------- JS'e açılan komutlar ----------

/// Bir fotoğrafın iki JPEG'i: `main_path` (uzun kenar <= 1600 px, <= 3 MB) ve `sync_path` (<= 1200 px, <= 600 KB).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    pub main_path: String,
    pub sync_path: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Deserialize)]
struct Pages {
    pages: Vec<Page>,
}

const MAX_HTML_BYTES: usize = 6 * 1024 * 1024;

#[cfg(mobile)]
async fn call<R: Runtime, T: serde::de::DeserializeOwned>(app: &AppHandle<R>, cmd: &str, args: Value) -> Result<T, String> {
    app.native().handle.run_mobile_plugin_async::<T>(cmd, args).await.map_err(|e| e.to_string())
}

#[cfg(not(mobile))]
async fn call<R: Runtime, T: serde::de::DeserializeOwned>(_app: &AppHandle<R>, _cmd: &str, _args: Value) -> Result<T, String> {
    Err("unsupported: bu özellik yalnızca mobilde".to_string())
}

/// Belge tarayıcıyı açar (iOS VisionKit, Android ML Kit). İptal edilirse `None`.
/// Hata kodu "scanner_unavailable": cihazda tarayıcı yok (simülatör / Play hizmetleri); `pick_image` kullanılmalı.
#[tauri::command]
async fn scan_document<R: Runtime>(app: AppHandle<R>) -> Result<Option<Vec<Page>>, String> {
    let p: Pages = call(&app, "scanDocument", json!({})).await?;
    Ok(if p.pages.is_empty() { None } else { Some(p.pages) })
}

/// Sistem fotoğraf seçicisi (izin gerekmez). İptal edilirse `None`.
#[tauri::command]
async fn pick_image<R: Runtime>(app: AppHandle<R>) -> Result<Option<Page>, String> {
    let p: Pages = call(&app, "pickImage", json!({})).await?;
    Ok(p.pages.into_iter().next())
}

/// Kendi içinde tam HTML'i A4 PDF'e çevirir; önbellekteki dosya yolunu döner.
#[tauri::command]
async fn html_to_pdf<R: Runtime>(app: AppHandle<R>, html: String, file_name: String) -> Result<String, String> {
    if html.len() > MAX_HTML_BYTES {
        return Err("html çok büyük".to_string());
    }
    let name = sanitize_pdf_name(&file_name);
    #[derive(Deserialize)]
    struct Out {
        path: String,
    }
    let o: Out = call(&app, "htmlToPdf", json!({ "html": html, "fileName": name })).await?;
    Ok(o.path)
}

/// Önbellekteki bir dosyayı sistem paylaşım menüsüyle paylaşır (yol önbellek dışındaysa yerelde reddedilir).
#[tauri::command]
async fn share_file<R: Runtime>(app: AppHandle<R>, path: String, mime: String, title: String) -> Result<(), String> {
    call::<R, Value>(&app, "shareFile", json!({ "path": path, "mime": mime, "title": title })).await.map(|_| ())
}

/// Uygulama kapalıyken açılan `.asitakvimi` dosyasının önbellekteki yolu (varsa); okununca boşalır.
#[tauri::command]
async fn take_pending_sync_file<R: Runtime>(app: AppHandle<R>) -> Result<Option<String>, String> {
    #[cfg(target_os = "android")]
    {
        #[derive(Deserialize)]
        struct Out {
            path: Option<String>,
        }
        let o: Out = call(&app, "takePendingSyncFile", json!({})).await?;
        Ok(o.path)
    }
    #[cfg(not(target_os = "android"))]
    {
        Ok(app.native().pending_sync.lock().map_err(|_| "kilit bozuk".to_string())?.take())
    }
}

/// Widget verisini (JSON, bkz. native.ts WidgetData) yerele yazar ve widget'ları yeniler.
#[tauri::command]
async fn widget_update<R: Runtime>(app: AppHandle<R>, json: String) -> Result<(), String> {
    if json.len() > 64 * 1024 || serde_json::from_str::<Value>(&json).map(|v| !v.is_object()).unwrap_or(true) {
        return Err("geçersiz widget verisi".to_string());
    }
    call::<R, Value>(&app, "widgetUpdate", json!({ "json": json })).await.map(|_| ())
}

/// Dosya adını güvenli bir PDF adına indirger (yol ayırıcı yok, `.pdf` uzantılı, en çok 80 karakter).
fn sanitize_pdf_name(name: &str) -> String {
    let stem: String = name
        .trim_end_matches(".pdf")
        .chars()
        .map(|c| if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') { '_' } else { c })
        .take(80)
        .collect();
    let stem = stem.trim_matches(|c: char| c == '.' || c == ' ').to_string();
    format!("{}.pdf", if stem.is_empty() { "asi-karti" } else { &stem })
}

/// iOS: açılan dosya URL'si -> önbellek kopyası -> bekleyen yol + ön yüze olay.
#[cfg(any(target_os = "ios", target_os = "macos"))]
mod sync_file {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use url::Url;

    /// Rust tarafındaki `sync::MAX_FILE_BYTES` ile aynı (50 MB).
    const MAX_SYNC_BYTES: u64 = 50 * 1024 * 1024;
    static SEQ: AtomicU64 = AtomicU64::new(0);

    pub fn on_opened<R: Runtime>(app: &AppHandle<R>, urls: &[Url]) {
        for u in urls.iter().filter(|u| u.scheme() == "file") {
            let Ok(src) = u.to_file_path() else { continue };
            let ext_ok = src.extension().and_then(|e| e.to_str()).map(|e| e.eq_ignore_ascii_case("asitakvimi")).unwrap_or(false);
            if !ext_ok {
                continue;
            }
            match copy_in(app, &src) {
                Ok(dest) => {
                    if let Ok(mut slot) = app.native().pending_sync.lock() {
                        *slot = Some(dest.clone());
                    }
                    if let Some(w) = app.get_webview_window("main") {
                        let payload = serde_json::to_string(&json!({ "path": dest })).unwrap_or_default();
                        let _ = w.eval(format!("window.dispatchEvent(new CustomEvent('sync-file-opened',{{detail:{payload}}}))"));
                    }
                }
                Err(e) => eprintln!("[asi-takvimi] eşitleme dosyası alınamadı: {e}"),
            }
            return;
        }
    }

    fn copy_in<R: Runtime>(app: &AppHandle<R>, src: &std::path::Path) -> Result<String, String> {
        let len = std::fs::metadata(src).map_err(|e| e.to_string())?.len();
        if len > MAX_SYNC_BYTES {
            return Err("dosya çok büyük".into());
        }
        let dir = app.path().app_cache_dir().map_err(|e| e.to_string())?.join("sync-in");
        // Eski kopyalar (başka bir açılıştan kalan) temizlenir.
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let dest = dir.join(format!("gelen-{stamp}-{n}.asitakvimi"));
        std::fs::copy(src, &dest).map_err(|e| e.to_string())?;
        // Inbox kopyası (LSSupportsOpeningDocumentsInPlace=NO) artık gerekmez.
        if src.components().any(|c| c.as_os_str() == "Inbox") {
            let _ = std::fs::remove_file(src);
        }
        Ok(dest.to_string_lossy().into_owned())
    }
}

pub trait NativeExt<R: Runtime> {
    fn native(&self) -> &Native<R>;
}

impl<R: Runtime, T: Manager<R>> NativeExt<R> for T {
    fn native(&self) -> &Native<R> {
        self.state::<Native<R>>().inner()
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("asi-native")
        .invoke_handler(tauri::generate_handler![
            scan_document,
            pick_image,
            html_to_pdf,
            share_file,
            take_pending_sync_file,
            widget_update
        ])
        .on_event(|_app, _event| {
            // iOS: `.asitakvimi` dosyası (Dosyalar/Mesajlar/AirDrop) deep-link ile aynı yoldan `Opened` olarak gelir.
            #[cfg(any(target_os = "ios", target_os = "macos"))]
            if let tauri::RunEvent::Opened { urls } = _event {
                sync_file::on_opened(_app, urls);
            }
        })
        .setup(|app, _api| {
            #[cfg(target_os = "android")]
            let handle = _api.register_android_plugin(PLUGIN_IDENTIFIER, "CalendarPlugin")?;
            #[cfg(target_os = "ios")]
            let handle = _api.register_ios_plugin(init_plugin_asi_native)?;
            app.manage(Native::<R> {
                #[cfg(mobile)]
                handle,
                pending_sync: std::sync::Mutex::new(None),
                #[cfg(not(mobile))]
                _marker: std::marker::PhantomData,
            });
            Ok(())
        })
        .build()
}
