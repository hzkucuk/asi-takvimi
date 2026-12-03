// Eklentinin JS'e açılan komutu yoktur: yalnızca Rust tarafından çağrılır (izin gerekmez).
//
// Android notu: tauri-cli, yerel (path) Android eklentisinin Gradle yolunu yazarken proje dizini
// birleşik olmayan (NFD) Unicode karakter içeriyorsa ("AşıTakvimi") geçersiz Groovy üretir
// (`\u{327}`). Bu yüzden Android sınıfı eklenti modülü yerine uygulama modülünde durur:
// gen/android/app/src/main/java/com/zafersoftware/asitakvimi/share/SharePlugin.kt
// (Rust tarafı `register_android_plugin` ile aynı sınıfı yükler). iOS Swift paketi burada (ios/).
const COMMANDS: &[&str] = &[];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).ios_path("ios").build();
}
