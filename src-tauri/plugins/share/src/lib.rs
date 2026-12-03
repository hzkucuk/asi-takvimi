//! Yerel sistem paylaşım menüsü (yalnızca mobil).
//! Android: `ACTION_SEND` (text/plain) chooser. iOS: `UIActivityViewController`.
//! Eklentinin JS'e açılan komutu yoktur; yalnızca Rust'tan `ShareExt::share()` ile çağrılır.

use tauri::{
    plugin::{Builder, TauriPlugin},
    Manager, Runtime,
};

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_asi_share);

#[cfg(target_os = "android")]
const PLUGIN_IDENTIFIER: &str = "com.zafersoftware.asitakvimi.share";

pub struct Share<R: Runtime> {
    #[cfg(mobile)]
    handle: tauri::plugin::PluginHandle<R>,
    #[cfg(not(mobile))]
    _marker: std::marker::PhantomData<fn() -> R>,
}

impl<R: Runtime> Share<R> {
    /// Sistem paylaşım menüsünü açar. Masaüstünde desteklenmez (`Err`).
    #[cfg(mobile)]
    pub fn share_text(&self, text: &str) -> Result<(), String> {
        self.handle
            .run_mobile_plugin::<()>("shareText", serde_json::json!({ "text": text }))
            .map_err(|e| e.to_string())
    }

    #[cfg(not(mobile))]
    pub fn share_text(&self, _text: &str) -> Result<(), String> {
        Err("sistem paylaşımı bu platformda yok".to_string())
    }
}

pub trait ShareExt<R: Runtime> {
    fn share(&self) -> &Share<R>;
}

impl<R: Runtime, T: Manager<R>> ShareExt<R> for T {
    fn share(&self) -> &Share<R> {
        self.state::<Share<R>>().inner()
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("asi-share")
        .setup(|app, _api| {
            #[cfg(target_os = "android")]
            let handle = _api.register_android_plugin(PLUGIN_IDENTIFIER, "SharePlugin")?;
            #[cfg(target_os = "ios")]
            let handle = _api.register_ios_plugin(init_plugin_asi_share)?;
            app.manage(Share::<R> {
                #[cfg(mobile)]
                handle,
                #[cfg(not(mobile))]
                _marker: std::marker::PhantomData,
            });
            Ok(())
        })
        .build()
}
