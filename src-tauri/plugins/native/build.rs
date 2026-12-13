// Takvim/alarm çağrıları yalnızca Rust'tan yapılır. JS'e açılan komutlar (belge tarama, fotoğraf seçme,
// PDF, dosya paylaşma, eşitleme dosyası, widget): COMMANDS listesi; izinleri capabilities/default.json'da.
//
// Android notu: yerel (path) Android eklenti modülü, proje dizini NFD Unicode içerdiğinde ("AşıTakvimi")
// geçersiz Groovy üretir. Bu yüzden Kotlin sınıfı uygulama modülünde durur:
// gen/android/app/src/main/java/com/zafersoftware/asitakvimi/calendar/CalendarPlugin.kt
// iOS tarafı burada (ios/); yalnızca AlarmKit ve EventKitUI çağrılarını yapar. AlarmKit'in
// "secondary" düğme niyeti (App Intent) uygulama hedefinde durur (gen/apple/Sources/.../Intents/AlarmIntents.swift).
const COMMANDS: &[&str] = &[
    "scan_document",
    "recognize_text",
    "pick_image",
    "html_to_pdf",
    "share_file",
    "take_pending_sync_file",
    "widget_update",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).ios_path("ios").build();
}
