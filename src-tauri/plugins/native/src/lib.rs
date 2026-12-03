//! Yerel köprü (yalnızca mobil):
//! - iOS AlarmKit: `alarm_status`, `alarm_request`, `sync_alarms` (iOS 26+; daha eskisinde "unsupported").
//! - Takvime ekle: Android `ACTION_INSERT` (izin yok), iOS `EKEventEditViewController` (iOS 17+ izin gerektirmez).
//!
//! Eklentinin JS'e açılan komutu yoktur; yalnızca Rust'tan çağrılır. Yük (başlık, tarih, açıklama)
//! tamamen Rust'ta veritabanından kurulur.

use serde_json::{json, Value};
use tauri::{
    plugin::{Builder, TauriPlugin},
    Manager, Runtime,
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
        .setup(|app, _api| {
            #[cfg(target_os = "android")]
            let handle = _api.register_android_plugin(PLUGIN_IDENTIFIER, "CalendarPlugin")?;
            #[cfg(target_os = "ios")]
            let handle = _api.register_ios_plugin(init_plugin_asi_native)?;
            app.manage(Native::<R> {
                #[cfg(mobile)]
                handle,
                #[cfg(not(mobile))]
                _marker: std::marker::PhantomData,
            });
            Ok(())
        })
        .build()
}
