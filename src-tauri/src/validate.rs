//! Girdi doğrulama yardımcıları. Tüm komutlar ve yedek içe aktarma bunları kullanır.

use crate::error::{AppError, AppResult};
use chrono::{Datelike, NaiveDate};

pub const NAME_MAX: usize = 60;
pub const PLACE_MAX: usize = 100;
pub const LOT_MAX: usize = 50;
pub const NOTE_MAX: usize = 500;
pub const LABEL_MAX: usize = 40;
pub const MIN_YEAR: i32 = 1900;
pub const MAX_YEAR: i32 = 2200;
pub const STATUSES: [&str; 4] = ["planned", "done", "postponed", "skipped"];
pub const BULK_MAX: usize = 500;
pub const CONTACT_NAME_MAX: usize = 80;
pub const CONTACT_NOTE_MAX: usize = 200;
pub const EMAIL_MAX: usize = 254;
pub const ROLES: [&str; 3] = ["aile_hekimi", "cocuk_doktoru", "diger"];

/// Sıkı "YYYY-AA-GG" ayrıştırma; yıl 1900..=2200.
pub fn parse_date(s: &str, field: &str) -> AppResult<NaiveDate> {
    let d = NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .ok()
        .filter(|d| d.format("%Y-%m-%d").to_string() == s)
        .ok_or_else(|| AppError::validation(format!("{field}: geçerli bir tarih girin.")))?;
    if d.year() < MIN_YEAR || d.year() > MAX_YEAR {
        return Err(AppError::validation(format!(
            "{field}: tarih {MIN_YEAR}-{MAX_YEAR} aralığında olmalı."
        )));
    }
    Ok(d)
}

pub fn iso(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

fn has_bad_chars(s: &str, allow_newline: bool) -> bool {
    s.chars()
        .any(|c| c.is_control() && !(allow_newline && (c == '\n' || c == '\r' || c == '\t')))
}

/// Zorunlu kısa metin (1..=max karakter, kontrol karakteri yok), kırpılmış döner.
pub fn required_text(s: &str, field: &str, max: usize) -> AppResult<String> {
    let t = s.trim();
    let n = t.chars().count();
    if n == 0 || n > max || has_bad_chars(t, false) {
        return Err(AppError::validation(format!(
            "{field} 1-{max} karakter arasında olmalı."
        )));
    }
    Ok(t.to_string())
}

/// İsteğe bağlı metin; boş ise `None`.
pub fn optional_text(
    s: &Option<String>,
    field: &str,
    max: usize,
    multiline: bool,
) -> AppResult<Option<String>> {
    let Some(raw) = s else { return Ok(None) };
    let t = raw.trim();
    if t.is_empty() {
        return Ok(None);
    }
    if t.chars().count() > max || has_bad_chars(t, multiline) {
        return Err(AppError::validation(format!(
            "{field} en fazla {max} karakter olabilir."
        )));
    }
    Ok(Some(t.to_string()))
}

pub fn status(s: &str) -> AppResult<&'static str> {
    STATUSES
        .iter()
        .copied()
        .find(|k| *k == s)
        .ok_or_else(|| AppError::validation("Geçersiz aşı durumu."))
}

pub fn gender(g: &Option<String>) -> AppResult<Option<String>> {
    match g.as_deref() {
        None | Some("") => Ok(None),
        Some("k") => Ok(Some("k".into())),
        Some("e") => Ok(Some("e".into())),
        _ => Err(AppError::validation("Geçersiz cinsiyet değeri.")),
    }
}

pub fn color(c: i64) -> AppResult<i64> {
    if (0..=15).contains(&c) {
        Ok(c)
    } else {
        Err(AppError::validation("Geçersiz renk değeri."))
    }
}

pub fn birth_date(s: &str, today: NaiveDate) -> AppResult<NaiveDate> {
    let d = parse_date(s, "Doğum tarihi")?;
    if d > today {
        return Err(AppError::validation("Doğum tarihi gelecekte olamaz."));
    }
    Ok(d)
}

/// Yalnızca düz dosya adı: `^[a-z0-9_-]{1,64}\.(jpg|jpeg|png|webp)$`. Ayraç, `..`, mutlak yol yok.
pub fn photo_path(p: &Option<String>) -> AppResult<Option<String>> {
    let Some(s) = p else { return Ok(None) };
    if s.is_empty() {
        return Ok(None);
    }
    let ok = s.rsplit_once('.').is_some_and(|(stem, ext)| {
        (1..=64).contains(&stem.len())
            && stem.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-'))
            && matches!(ext, "jpg" | "jpeg" | "png" | "webp")
    });
    if ok {
        Ok(Some(s.clone()))
    } else {
        Err(AppError::validation("Geçersiz fotoğraf dosya adı."))
    }
}

pub fn role(s: &str) -> AppResult<&'static str> {
    ROLES
        .iter()
        .copied()
        .find(|k| *k == s)
        .ok_or_else(|| AppError::validation("Geçersiz kişi türü."))
}

/// Telefonu E.164 biçimine ("+905321234567") normalleştirir.
/// Boşluk, tire ve parantez temizlenir. Türkiye: "0532…", "532…", "+90…", "0090…".
/// Diğer ülkeler: "+" ile 8-15 rakam (ilk rakam 0 olamaz).
pub fn phone(raw: &str) -> AppResult<String> {
    let bad = || AppError::validation("Geçerli bir telefon numarası girin (ör. 0532 123 45 67 ya da +49 151 2345678).");
    let cleaned: String = raw
        .chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '-' | '(' | ')'))
        .collect();
    if cleaned.is_empty() || !cleaned.is_ascii() {
        return Err(bad());
    }
    let (plus, digits) = match cleaned.strip_prefix('+') {
        Some(rest) => (true, rest),
        None => match cleaned.strip_prefix("00") {
            Some(rest) => (true, rest),
            None => (false, cleaned.as_str()),
        },
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(bad());
    }
    let tr_national = |n: &str| -> AppResult<String> {
        // 10 haneli ulusal numara: cep (5xx) ve sabit hat alan kodları (2xx, 3xx, 4xx), 8xx.
        if n.len() == 10 && matches!(n.as_bytes()[0], b'2'..=b'5' | b'8') {
            Ok(format!("+90{n}"))
        } else {
            Err(bad())
        }
    };
    if plus {
        if let Some(rest) = digits.strip_prefix("90") {
            return tr_national(rest);
        }
        if (8..=15).contains(&digits.len()) && !digits.starts_with('0') {
            return Ok(format!("+{digits}"));
        }
        return Err(bad());
    }
    if let Some(rest) = digits.strip_prefix('0') {
        return tr_national(rest);
    }
    tr_national(digits)
}

/// İsteğe bağlı telefon: boş ise `None`, değilse E.164.
pub fn optional_phone(p: &Option<String>) -> AppResult<Option<String>> {
    match p.as_deref().map(str::trim) {
        None | Some("") => Ok(None),
        Some(s) => phone(s).map(Some),
    }
}

/// Sade e-posta doğrulaması: tek '@', yerel kısım ≤64, alan adında nokta, ≤254,
/// boşluk/kontrol karakteri yok, nokta ile başlayıp bitmeyen/ardışık noktasız alan adı.
pub fn email(raw: &str) -> AppResult<String> {
    let bad = || AppError::validation("Geçerli bir e-posta adresi girin.");
    let t = raw.trim();
    if t.is_empty() || t.chars().count() > EMAIL_MAX || t.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(bad());
    }
    if t.matches('@').count() != 1 {
        return Err(bad());
    }
    let (local, domain) = t.split_once('@').ok_or_else(bad)?;
    if local.is_empty() || local.chars().count() > 64 {
        return Err(bad());
    }
    if local.starts_with('.') || local.ends_with('.') || local.contains("..") {
        return Err(bad());
    }
    if !domain.contains('.') || domain.split('.').any(str::is_empty) || domain.starts_with('-') {
        return Err(bad());
    }
    // mailto/URL ayraçlarını kötüye kullanacak karakterler adreste yer almaz.
    if t.chars().any(|c| matches!(c, '<' | '>' | ',' | ';' | ':' | '"' | '\\' | '?' | '#' | '%' | '&')) {
        return Err(bad());
    }
    Ok(t.to_string())
}

pub fn optional_email(e: &Option<String>) -> AppResult<Option<String>> {
    match e.as_deref().map(str::trim) {
        None | Some("") => Ok(None),
        Some(s) => email(s).map(Some),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_dates() {
        assert!(parse_date("2020-02-29", "x").is_ok());
        assert!(parse_date("2021-02-29", "x").is_err());
        assert!(parse_date("2020-2-9", "x").is_err());
        assert!(parse_date("1899-12-31", "x").is_err());
        assert!(parse_date("abc", "x").is_err());
    }

    #[test]
    fn photo_names() {
        for ok in ["a.jpg", "foto_1-2.webp", "x.jpeg", "p.png"] {
            assert!(photo_path(&Some(ok.into())).is_ok(), "{ok}");
        }
        for bad in ["../a.jpg", "/etc/a.jpg", "a/b.jpg", "A.jpg", "a.gif", ".jpg", "a..jpg", "a.jpg ", "a\\b.png"] {
            assert!(photo_path(&Some(bad.into())).is_err(), "{bad}");
        }
        assert!(photo_path(&Some("a".repeat(65) + ".jpg")).is_err());
        assert_eq!(photo_path(&None).unwrap(), None);
    }

    #[test]
    fn texts() {
        assert!(required_text("  ", "İsim", 60).is_err());
        assert!(required_text(&"a".repeat(61), "İsim", 60).is_err());
        assert_eq!(required_text(" Defne ", "İsim", 60).unwrap(), "Defne");
        assert!(required_text("a\u{0}b", "İsim", 60).is_err());
        assert!(status("done").is_ok());
        assert!(status("DROP").is_err());
    }

    #[test]
    fn phone_table() {
        let ok = [
            ("0532 123 45 67", "+905321234567"),
            ("5321234567", "+905321234567"),
            ("(532) 123-45-67", "+905321234567"),
            ("+90 532 123 45 67", "+905321234567"),
            ("+905321234567", "+905321234567"),
            ("0090 532 123 45 67", "+905321234567"),
            ("0 (212) 123 45 67", "+902121234567"),
            ("+49 151 23456789", "+4915123456789"),
            ("+1 (415) 555-2671", "+14155552671"),
            ("004915123456789", "+4915123456789"),
        ];
        for (inp, want) in &ok {
            assert_eq!(phone(inp).unwrap(), *want, "{inp}");
        }
        for bad in [
            "", "   ", "abc", "0532 123 45 6", "05321234567 8", "+90 532 123 45", "+90 032 123 45 67",
            "+1234567", "+1234567890123456", "+0123456789", "0532-123-45-6a", "532123456", "1234567890",
            "++905321234567", "+٩٠٥٣٢١٢٣٤٥٦٧", "05321234567; DROP",
        ] {
            assert!(phone(bad).is_err(), "{bad}");
        }
        assert_eq!(optional_phone(&None).unwrap(), None);
        assert_eq!(optional_phone(&Some("  ".into())).unwrap(), None);
        assert_eq!(optional_phone(&Some("0532 123 45 67".into())).unwrap().as_deref(), Some("+905321234567"));
    }

    #[test]
    fn email_rules() {
        for ok in ["a@b.co", "ayse.yilmaz+asi@hastane.gov.tr", " x@y.com "] {
            assert!(email(ok).is_ok(), "{ok}");
        }
        for bad in [
            "", "a", "a@b", "@b.com", "a@", "a@@b.com", "a@b@c.com", "a b@c.com", "a@b .com", "a@b..com",
            "a@.com", "a@com.", ".a@b.com", "a..b@c.com", "a@b.com\nx", "a@b.com,c@d.com", "a@b.com?x=1",
            "a<b>@c.com", "a@-b.com",
        ] {
            assert!(email(bad).is_err(), "{bad:?}");
        }
        assert!(email(&format!("{}@b.com", "a".repeat(65))).is_err());
        assert!(email(&format!("a@{}.com", "b".repeat(250))).is_err());
        assert_eq!(email(" x@y.com ").unwrap(), "x@y.com");
        assert_eq!(optional_email(&Some("".into())).unwrap(), None);
    }

    #[test]
    fn roles() {
        assert!(role("aile_hekimi").is_ok());
        assert!(role("admin").is_err());
    }
}
