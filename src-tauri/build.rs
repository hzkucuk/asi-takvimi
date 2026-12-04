fn main() {
    // Google Play, Android 15+ cihazlar için yerel kütüphanelerin 16 KB bellek
    // sayfasına hizalı olmasını ister; bağlayıcı varsayılanı 4 KB'dır.
    // .cargo/config.toml yerine burada: Tauri ortamdan RUSTFLAGS verdiğinde
    // config'deki rustflags yok sayılıyor.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rustc-cdylib-link-arg=-Wl,-z,max-page-size=16384");
    }
    tauri_build::build()
}
