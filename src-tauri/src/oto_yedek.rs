//! Eşitleme öncesi otomatik yedek. Gelen eşitleme dosyası uygulanmadan hemen önce (ve bir otomatik yedek
//! geri yüklenmeden önce) mevcut veri, elle alınan yedekle aynı şifreli biçimde uygulama veri dizinine yazılır.
//! Son `KEEP` yedek tutulur. Anahtar cihaza özgü rastgele bir değerdir ve yedeklerin yanında, uygulamanın
//! kendi alanında durur: veritabanının kendisiyle aynı koruma düzeyi. Yedekler telefondan çıkmaz.

use crate::backup::{self, ImportSummary, KdfParams};
use crate::error::{AppError, AppResult};
use rusqlite::Connection;
use serde::Serialize;
use std::path::Path;

pub const DIR: &str = "oto-yedek";
const KEEP: usize = 3;
/// Anahtar 256 bit rastgele olduğundan parola türetmesi hafif tutulur (yedek alma eşitlemeyi geciktirmesin).
const KDF: KdfParams = KdfParams { m_kib: 1024, t: 1, p: 1 };
const KEY_FILE: &str = "anahtar";
const EXT: &str = ".asib";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Gelen eşitleme dosyası uygulanmadan önce.
    Sync,
    /// Otomatik yedek geri yüklenmeden önce (geri yüklemeyi geri almak için).
    Restore,
}

impl Kind {
    fn prefix(self) -> &'static str {
        match self {
            Kind::Sync => "esitleme-oncesi-",
            Kind::Restore => "geri-yukleme-oncesi-",
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct AutoBackup {
    pub name: String,
    pub kind: Kind,
    /// Yerel saat, `YYYY-MM-DDTHH:MM:SS`.
    pub created: String,
    pub bytes: u64,
}

fn key(dir: &Path) -> AppResult<String> {
    let p = dir.join(KEY_FILE);
    if let Ok(s) = std::fs::read_to_string(&p) {
        let s = s.trim();
        if s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Ok(s.to_string());
        }
    }
    let mut b = [0u8; 32];
    getrandom::fill(&mut b).map_err(AppError::internal)?;
    let s = crate::sync::hex(&b);
    std::fs::write(&p, &s)?;
    Ok(s)
}

/// Dosya adından türü ve zamanı çıkarır; bizim biçimimizde değilse `None`.
fn parse_name(name: &str) -> Option<(Kind, String)> {
    let stem = name.strip_suffix(EXT)?;
    let (kind, ts) = [Kind::Sync, Kind::Restore].into_iter().find_map(|k| stem.strip_prefix(k.prefix()).map(|t| (k, t)))?;
    // 20261212-210812-345
    let b = ts.as_bytes();
    if b.len() != 19 || b[8] != b'-' || b[15] != b'-' || !ts.bytes().all(|c| c.is_ascii_digit() || c == b'-') {
        return None;
    }
    let created = format!("{}-{}-{}T{}:{}:{}", &ts[0..4], &ts[4..6], &ts[6..8], &ts[9..11], &ts[11..13], &ts[13..15]);
    Some((kind, created))
}

/// Mevcut veriyi yedekler; en eski yedekleri `KEEP`'e kadar siler.
pub fn save(conn: &Connection, dir: &Path, photos_dir: &Path, kind: Kind, now: chrono::NaiveDateTime) -> AppResult<AutoBackup> {
    std::fs::create_dir_all(dir)?;
    let k = key(dir)?;
    let bytes = backup::export(conn, &k, KDF, photos_dir)?;
    let mut name = format!("{}{}{EXT}", kind.prefix(), now.format("%Y%m%d-%H%M%S-%3f"));
    // Aynı milisaniyede ikinci yedek (sınamalarda) öncekini ezmesin.
    let mut n = 0;
    while dir.join(&name).exists() && n < 999 {
        n += 1;
        let ms = (now.and_utc().timestamp_subsec_millis() + n) % 1000;
        name = format!("{}{}-{ms:03}{EXT}", kind.prefix(), now.format("%Y%m%d-%H%M%S"));
    }
    let tmp = dir.join(format!("{name}.tmp"));
    std::fs::write(&tmp, &bytes)?;
    std::fs::rename(&tmp, dir.join(&name))?;
    prune(dir)?;
    let (_, created) = parse_name(&name).ok_or_else(|| AppError::internal("yedek adı çözülemedi"))?;
    Ok(AutoBackup { name, kind, created, bytes: bytes.len() as u64 })
}

/// Yeniden eskiye.
pub fn list(dir: &Path) -> AppResult<Vec<AutoBackup>> {
    let mut out = vec![];
    let Ok(rd) = std::fs::read_dir(dir) else { return Ok(out) };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let Some((kind, created)) = parse_name(&name) else { continue };
        let bytes = e.metadata().map(|m| m.len()).unwrap_or(0);
        out.push(AutoBackup { name, kind, created, bytes });
    }
    out.sort_by(|a, b| (&b.created, &b.name).cmp(&(&a.created, &a.name)));
    Ok(out)
}

fn prune(dir: &Path) -> AppResult<()> {
    for old in list(dir)?.into_iter().skip(KEEP) {
        let _ = std::fs::remove_file(dir.join(old.name));
    }
    // yarım kalmış yazımlar
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            if e.file_name().to_string_lossy().ends_with(".tmp") {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    Ok(())
}

/// Otomatik yedeği geri yükler. Önce mevcut durum da yedeklenir (geri yükleme de geri alınabilsin).
pub fn restore(
    conn: &mut Connection,
    dir: &Path,
    name: &str,
    photos_dir: &Path,
    today: chrono::NaiveDate,
    now: chrono::NaiveDateTime,
) -> AppResult<ImportSummary> {
    if parse_name(name).is_none() || name.contains(['/', '\\']) {
        return Err(AppError::validation("Yedek bulunamadı."));
    }
    let path = dir.join(name);
    let bytes = std::fs::read(&path).map_err(|_| AppError::validation("Yedek bulunamadı."))?;
    let k = key(dir)?;
    // Önce dosyayı doğrula: bozuksa mevcut veriye dokunmadan dön.
    backup::parse_and_validate(&bytes, &k, today)?;
    save(conn, dir, photos_dir, Kind::Restore, now)?;
    backup::import(conn, &bytes, &k, today, photos_dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_memory;
    use crate::store::{self, ChildInput};
    use chrono::NaiveDate;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 6, 1).unwrap()
    }
    fn at(s: u32) -> chrono::NaiveDateTime {
        today().and_hms_opt(10, 0, s).unwrap()
    }
    fn tmp(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("asi-oto-yedek-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }
    fn child(c: &mut Connection, name: &str) {
        let i = ChildInput { name: name.into(), birth_date: "2025-06-15".into(), gender: Some("k".into()), color: 1, photo_path: None, country: None };
        store::add_child(c, &i, true, today()).unwrap();
    }

    #[test]
    fn save_list_prune_and_restore() {
        let dir = tmp("a");
        let pd = dir.join("photos");
        let mut c = open_memory();
        child(&mut c, "Defne");
        for s in 0..5 {
            save(&c, &dir, &pd, Kind::Sync, at(s)).unwrap();
        }
        let l = list(&dir).unwrap();
        assert_eq!(l.len(), KEEP, "{l:?}");
        assert_eq!(l[0].created, "2026-06-01T10:00:04");
        assert!(l.iter().all(|b| b.kind == Kind::Sync && b.bytes > 0));
        // eşitleme sonrası veri değişti
        child(&mut c, "Ali");
        assert_eq!(store::list_children(&c).unwrap().len(), 2);
        let s = restore(&mut c, &dir, &l[0].name, &pd, today(), at(30)).unwrap();
        assert_eq!(s.children, 1);
        assert_eq!(store::list_children(&c).unwrap().len(), 1);
        // geri yükleme öncesi durum da yedeklendi: geri yükleme geri alınabilir
        let l2 = list(&dir).unwrap();
        assert_eq!(l2[0].kind, Kind::Restore);
        restore(&mut c, &dir, &l2[0].name, &pd, today(), at(40)).unwrap();
        assert_eq!(store::list_children(&c).unwrap().len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_bad_names_and_corrupt_files() {
        let dir = tmp("b");
        let pd = dir.join("photos");
        let mut c = open_memory();
        child(&mut c, "Defne");
        for bad in ["../asi_takvimi.db", "anahtar", "esitleme-oncesi-x.asib", "esitleme-oncesi-20260601-100000-000.asib/../x"] {
            assert!(restore(&mut c, &dir, bad, &pd, today(), at(1)).is_err(), "{bad}");
        }
        let b = save(&c, &dir, &pd, Kind::Sync, at(2)).unwrap();
        let p = dir.join(&b.name);
        let mut bytes = std::fs::read(&p).unwrap();
        let n = bytes.len();
        bytes[n - 1] ^= 1;
        std::fs::write(&p, &bytes).unwrap();
        child(&mut c, "Ali");
        assert!(restore(&mut c, &dir, &b.name, &pd, today(), at(3)).is_err());
        // bozuk dosya veriye dokunmadı, gereksiz "geri yükleme öncesi" yedeği de alınmadı
        assert_eq!(store::list_children(&c).unwrap().len(), 2);
        assert!(list(&dir).unwrap().iter().all(|x| x.kind == Kind::Sync));
        // anahtar dosyası dışarıdan değişmişse (bozuk) yeni anahtar üretilir, eski yedek açılamaz ama uygulama çökmez
        std::fs::write(dir.join(KEY_FILE), "kisa").unwrap();
        assert!(save(&c, &dir, &pd, Kind::Sync, at(4)).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
