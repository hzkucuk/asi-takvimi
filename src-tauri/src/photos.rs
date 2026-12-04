//! Fotoğraf dosyaları: uygulama veri dizini/photos altında rastgele adlarla saklanan JPEG'ler.
//! Çözme/küçültme yerel katmanda yapılır; Rust'a iki JPEG gelir: ana (en çok 1600 px, <= 3 MB)
//! ve eşitleme kopyası (en çok 1200 px, <= 600 KB). Burada yalnızca doğrulama, kopyalama,
//! sha256 ve silme yapılır. Fotoğraflar DEĞİŞMEZ: dosya içeriği hiç güncellenmez.

use crate::db::new_uid;
use crate::error::{AppError, AppResult};
use crate::validate as v;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub const PHOTO_DIR: &str = "photos";

// ---------- SHA-256 (FIPS 180-4); yeni bağımlılık eklememek için elle ----------

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for (i, b) in chunk.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut a = h;
        for i in 0..64 {
            let s1 = a[4].rotate_right(6) ^ a[4].rotate_right(11) ^ a[4].rotate_right(25);
            let ch = (a[4] & a[5]) ^ (!a[4] & a[6]);
            let t1 = a[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a[0].rotate_right(2) ^ a[0].rotate_right(13) ^ a[0].rotate_right(22);
            let maj = (a[0] & a[1]) ^ (a[0] & a[2]) ^ (a[1] & a[2]);
            let t2 = s0.wrapping_add(maj);
            a = [t1.wrapping_add(t2), a[0], a[1], a[2], a[3].wrapping_add(t1), a[4], a[5], a[6]];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(a[i]);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

// ---------- Dosya işlemleri ----------

pub fn random_name() -> String {
    format!("{}.jpg", new_uid())
}

/// Kaynak dosyayı okur: düz dosya olmalı (sembolik bağ değil), `max` baytı aşamaz, JPEG olmalı.
pub fn read_source(path: &str, max: usize, what: &str) -> AppResult<Vec<u8>> {
    let p = Path::new(path);
    let meta = std::fs::symlink_metadata(p).map_err(|_| AppError::validation(format!("{what} okunamadı.")))?;
    if !meta.is_file() {
        return Err(AppError::validation(format!("{what} okunamadı.")));
    }
    if meta.len() as usize > max {
        return Err(AppError::validation(format!("{what} çok büyük (en fazla {} KB).", max / 1024)));
    }
    let mut buf = Vec::new();
    std::fs::File::open(p)
        .map_err(|_| AppError::validation(format!("{what} okunamadı.")))?
        .take(max as u64 + 1)
        .read_to_end(&mut buf)?;
    v::jpeg_bytes(&buf, max, what)?;
    Ok(buf)
}

/// `dir` içine rastgele adla yazar (`create_new`: var olanı ezmez); dosya adını döner.
pub fn write_new(dir: &Path, bytes: &[u8]) -> AppResult<String> {
    std::fs::create_dir_all(dir)?;
    let name = random_name();
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(dir.join(&name))?;
    f.write_all(bytes)?;
    f.flush()?;
    Ok(name)
}

fn safe_path(dir: &Path, name: &str) -> AppResult<PathBuf> {
    Ok(dir.join(v::photo_file_name(name)?))
}

/// Dosyaları siler; yoksa ya da silinemezse sessizce geçer (günlüğe yazar).
pub fn remove_files(dir: &Path, names: &[String]) {
    for n in names {
        match safe_path(dir, n) {
            Ok(p) => {
                if let Err(e) = std::fs::remove_file(&p) {
                    if e.kind() != std::io::ErrorKind::NotFound {
                        eprintln!("[asi-takvimi] fotoğraf silinemedi: {e}");
                    }
                }
            }
            Err(_) => eprintln!("[asi-takvimi] geçersiz fotoğraf adı atlandı"),
        }
    }
}

pub fn read_file(dir: &Path, name: &str) -> AppResult<Vec<u8>> {
    std::fs::read(safe_path(dir, name)?).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            AppError::NotFound
        } else {
            AppError::internal(e)
        }
    })
}

/// Veritabanında kaydı olmayan dosyaları siler (yedek içe aktarma sonrası artıklar için).
pub fn sweep_orphans(dir: &Path, keep: &std::collections::HashSet<String>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if v::photo_file_name(&name).is_ok() && !keep.contains(&name) {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_known_vectors() {
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        // çok bloklu
        assert_eq!(sha256_hex(&vec![b'a'; 1_000_000]), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
    }

    #[test]
    fn file_roundtrip_and_guards() {
        let dir = std::env::temp_dir().join(format!("asi-photos-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let src = dir.join("kaynak.bin");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&src, [0xFF, 0xD8, 0xFF, 0xE0, 9, 9]).unwrap();
        let b = read_source(src.to_str().unwrap(), 100, "Ana fotoğraf").unwrap();
        let name = write_new(&dir.join(PHOTO_DIR), &b).unwrap();
        assert_eq!(read_file(&dir.join(PHOTO_DIR), &name).unwrap(), b);
        assert!(read_file(&dir.join(PHOTO_DIR), "../kaynak.bin").is_err());
        // PNG reddedilir, büyük dosya reddedilir, dizin reddedilir
        std::fs::write(&src, [0x89, b'P', b'N', b'G', 1]).unwrap();
        assert!(read_source(src.to_str().unwrap(), 100, "x").is_err());
        std::fs::write(&src, [0xFF, 0xD8, 0xFF, 0xE0, 9, 9]).unwrap();
        assert!(read_source(src.to_str().unwrap(), 5, "x").is_err());
        assert!(read_source(dir.to_str().unwrap(), 100, "x").is_err());
        assert!(read_source("/yok/yok.jpg", 100, "x").is_err());
        // süpürme
        let other = write_new(&dir.join(PHOTO_DIR), &b).unwrap();
        let keep: std::collections::HashSet<String> = [name.clone()].into();
        sweep_orphans(&dir.join(PHOTO_DIR), &keep);
        assert!(read_file(&dir.join(PHOTO_DIR), &name).is_ok());
        assert!(read_file(&dir.join(PHOTO_DIR), &other).is_err());
        remove_files(&dir.join(PHOTO_DIR), std::slice::from_ref(&name));
        assert!(read_file(&dir.join(PHOTO_DIR), &name).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
