//! Hata kaydı: beklenmeyen hatalar, çökmeler ve eşitleme olayları telefonda küçük bir metin dosyasına
//! yazılır. Dosya telefondan kendiliğinden çıkmaz; kullanıcı Ayarlar › Hata kaydı ekranından görür ve
//! isterse paylaşır. Çocuk adı, not gibi kişisel veri YAZILMAZ: yalnızca hata ayrıntısı ve sayılar.
//! Boyut sınırlıdır: `MAX_BYTES` aşılınca en eski satırlar atılır.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

pub const FILE: &str = "hata-kaydi.log";
const MAX_BYTES: usize = 64 * 1024;
const KEEP_BYTES: usize = 48 * 1024;
const MAX_LINE: usize = 600;

static PATH: OnceLock<PathBuf> = OnceLock::new();
static LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Copy)]
pub enum Level {
    Info,
    Warn,
    Error,
}

impl Level {
    fn tag(self) -> &'static str {
        match self {
            Level::Info => "BILGI",
            Level::Warn => "UYARI",
            Level::Error => "HATA",
        }
    }
}

/// Uygulama açılışında bir kez: kayıt dosyasının yeri ve çökme yakalayıcı.
pub fn init(dir: &Path) {
    let _ = PATH.set(dir.join(FILE));
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let loc = info.location().map(|l| format!(" ({}:{})", l.file(), l.line())).unwrap_or_default();
        let msg = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "bilinmeyen".into());
        write(Level::Error, &format!("çökme: {msg}{loc}"));
        prev(info);
    }));
}

fn clean(msg: &str) -> String {
    let one: String = msg.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    if one.chars().count() > MAX_LINE {
        one.chars().take(MAX_LINE).collect::<String>() + "…"
    } else {
        one
    }
}

fn line(level: Level, msg: &str, now: chrono::DateTime<chrono::Local>) -> String {
    format!("{} {} v{} {}\n", now.format("%Y-%m-%d %H:%M:%S"), level.tag(), env!("CARGO_PKG_VERSION"), clean(msg))
}

/// Dosyaya ekler, gerekirse baştan kırpar. Kayıt yazılamazsa sessizce geçer (kayıt, uygulamayı bozmamalı).
fn append_to(path: &Path, text: &str) {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let size = std::fs::metadata(path).map(|m| m.len() as usize).unwrap_or(0);
    if size + text.len() > MAX_BYTES {
        if let Ok(old) = std::fs::read_to_string(path) {
            let keep_from = old.len().saturating_sub(KEEP_BYTES);
            // satır başından kes
            let cut = old[keep_from..].find('\n').map(|i| keep_from + i + 1).unwrap_or(old.len());
            let _ = std::fs::write(path, format!("{}{text}", &old[cut..]));
            return;
        }
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(text.as_bytes());
    }
}

pub fn write(level: Level, msg: &str) {
    eprintln!("[asi-takvimi] {}: {msg}", level.tag());
    if let Some(p) = PATH.get() {
        append_to(p, &line(level, msg, chrono::Local::now()));
    }
}

pub fn info(msg: &str) {
    write(Level::Info, msg);
}
pub fn warn(msg: &str) {
    write(Level::Warn, msg);
}
pub fn error(msg: &str) {
    write(Level::Error, msg);
}

pub fn read() -> String {
    PATH.get().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default()
}

pub fn clear() {
    if let Some(p) = PATH.get() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _ = std::fs::remove_file(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_is_single_and_bounded() {
        let now = chrono::Local::now();
        let l = line(Level::Error, "a\nb\tc", now);
        assert_eq!(l.matches('\n').count(), 1);
        assert!(l.contains(" HATA v") && l.ends_with("a b c\n"), "{l}");
        let long = line(Level::Info, &"x".repeat(5000), now);
        assert!(long.chars().count() < MAX_LINE + 60);
    }

    #[test]
    fn file_is_capped_from_the_start() {
        let p = std::env::temp_dir().join(format!("asi-gunluk-{}.log", std::process::id()));
        let _ = std::fs::remove_file(&p);
        for i in 0..3000 {
            append_to(&p, &format!("satır {i:05} {}\n", "y".repeat(40)));
        }
        let s = std::fs::read_to_string(&p).unwrap();
        assert!(s.len() <= MAX_BYTES, "{}", s.len());
        assert!(s.starts_with("satır "), "kırpma satır başından olmalı");
        assert!(s.trim_end().ends_with(&"y".repeat(40)));
        assert!(s.contains("satır 02999"));
        assert!(!s.contains("satır 00000"));
        let _ = std::fs::remove_file(&p);
    }
}
