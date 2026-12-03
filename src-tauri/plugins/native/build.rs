// Eklentinin JS'e açılan komutu yoktur: yalnızca Rust tarafından çağrılır (izin gerekmez).
//
// Android notu: yerel (path) Android eklenti modülü, proje dizini NFD Unicode içerdiğinde ("AşıTakvimi")
// geçersiz Groovy üretir. Bu yüzden Kotlin sınıfı uygulama modülünde durur:
// gen/android/app/src/main/java/com/zafersoftware/asitakvimi/calendar/CalendarPlugin.kt
// iOS tarafı burada (ios/); yalnızca AlarmKit ve EventKitUI çağrılarını yapar. AlarmKit'in
// "secondary" düğme niyeti (App Intent) uygulama hedefinde durur (gen/apple/Sources/.../Intents/AlarmIntents.swift).
const COMMANDS: &[&str] = &[];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).ios_path("ios").build();
}
