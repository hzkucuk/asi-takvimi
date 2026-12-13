//! Paylaşma/arama bağlantılarının kurulması ve güvenli açılması.
//!
//! GÜVENLİK: URL'ler yalnızca Rust'ta, veritabanından okunmuş ve doğrulanmış alanlardan
//! (E.164 telefon, doğrulanmış e-posta, Rust'ta üretilen rapor metni) kurulur. Ön yüzden URL ya da
//! serbest metin alınmaz. Açmadan önce `is_allowed_url` beyaz listesi uygulanır. Ön yüze
//! opener eklentisi izni verilmez (capabilities boştur).

use crate::error::{AppError, AppResult};
use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use serde::Deserialize;

/// RFC 3986 "unreserved" dışındaki her şey yüzde-kodlanır (boşluk -> %20, `+` -> %2B).
const COMPONENT: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'.').remove(b'_').remove(b'~');
/// E-posta adresinde `@` olduğu gibi kalır.
const ADDRESS: &AsciiSet = &COMPONENT.remove(b'@');

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShareChannel {
    System,
    Whatsapp,
    Email,
    Sms,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ContactAction {
    Call,
    Whatsapp,
    Email,
}

/// Uygulamadaki tıbbi bilginin resmî kaynakları (App Store yönergesi 1.4.1: kaynak bağlantıları).
/// Ön yüz yalnızca kimliği gönderir; adres burada sabittir, başka bir adres açılamaz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceLink {
    /// Sağlık Bakanlığı Aşı Portalı: Ulusal Çocukluk Dönemi Aşılama Takvimi.
    Schedule,
    /// HSGM 2026 aşı kartı (PDF): takvimin resmî kart hâli.
    Card,
    /// Aşı Portalı: takvimdeki son güncellemeler.
    Updates,
    /// Aşı Portalı: erişkin ve gebelikte aşılama.
    Adult,
    /// Dünya Sağlık Örgütü Çocuk Büyüme Standartları.
    WhoGrowth,
}

impl SourceLink {
    pub fn url(self) -> &'static str {
        match self {
            Self::Schedule => "https://asi.saglik.gov.tr/bagisiklama-programi-ve-asi-takvimi/asi-takvimi.html",
            Self::Card => "https://hsgm.saglik.gov.tr/depo/birimler/asi-ile-onlenebilir-hastaliklar-db/dokumanlar/asi_karti_2026.pdf",
            Self::Updates => "https://asi.saglik.gov.tr/bagisiklama-programi-ve-asi-takvimi/asi-takvimindeki-son-guencellemeler.html",
            Self::Adult => "https://asi.saglik.gov.tr/kimlere-asi-yapilir/eriskin-asilama.html",
            Self::WhoGrowth => "https://www.who.int/tools/child-growth-standards/standards",
        }
    }
}

/// Sabit kaynak adresini sistem tarayıcısında açar.
pub fn open_source<R: tauri::Runtime>(app: &tauri::AppHandle<R>, link: SourceLink) -> AppResult<()> {
    use tauri_plugin_opener::OpenerExt;
    app.opener().open_url(link.url(), None::<&str>).map_err(|e| {
        eprintln!("[asi-takvimi] kaynak açılamadı: {e}");
        AppError::validation("Bağlantı açılamadı.")
    })
}

/// Ülke takviminin resmî kaynağını açar. Adres gömülü katalogdan gelir (dışarıdan adres alınmaz).
pub fn open_country_source<R: tauri::Runtime>(app: &tauri::AppHandle<R>, country: &str) -> AppResult<()> {
    use tauri_plugin_opener::OpenerExt;
    let c = crate::calendar::catalog()
        .country(country)
        .ok_or_else(|| AppError::validation("Bu ülkenin aşı takvimi uygulamada yok."))?;
    if !c.kaynak_url.starts_with("https://") {
        return Err(AppError::internal("kaynak adresi https değil"));
    }
    app.opener().open_url(&c.kaynak_url, None::<&str>).map_err(|e| {
        crate::gunluk::warn(&format!("ülke kaynağı açılamadı: {e}"));
        AppError::validation("Bağlantı açılamadı.")
    })
}

fn enc(s: &str) -> String {
    utf8_percent_encode(s, COMPONENT).to_string()
}

/// E.164 ("+905321234567") -> yalnızca rakamlar. Beklenmeyen karakter varsa hata.
fn digits_only(e164: &str) -> AppResult<&str> {
    let d = e164.strip_prefix('+').unwrap_or(e164);
    if (8..=15).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_digit()) {
        Ok(d)
    } else {
        Err(AppError::validation("Kayıtlı telefon numarası geçersiz."))
    }
}

/// `phone` doğrulanmış E.164 olmalıdır; kontrol burada tekrarlanır (savunma amaçlı).
pub fn whatsapp_url(phone: Option<&str>, text: Option<&str>) -> AppResult<String> {
    let mut u = String::from("https://wa.me/");
    if let Some(p) = phone {
        u.push_str(digits_only(p)?);
    }
    if let Some(t) = text {
        u.push_str("?text=");
        u.push_str(&enc(t));
    }
    Ok(u)
}

pub fn mailto_url(email: Option<&str>, subject: &str, body: Option<&str>) -> AppResult<String> {
    let mut u = String::from("mailto:");
    if let Some(e) = email {
        // Doğrulanmış adres; yine de ayraçlar yüzde-kodlanır.
        u.push_str(&utf8_percent_encode(e, ADDRESS).to_string());
    }
    u.push_str("?subject=");
    u.push_str(&enc(subject));
    if let Some(b) = body {
        // RFC 6068: satır sonu CRLF (%0D%0A).
        let crlf = b.replace("\r\n", "\n").replace('\n', "\r\n");
        u.push_str("&body=");
        u.push_str(&enc(&crlf));
    }
    Ok(u)
}

/// Android: `sms:{tel}?body=…`, iOS: `sms:{tel}&body=…`.
pub fn sms_url(phone: Option<&str>, body: &str, ios: bool) -> AppResult<String> {
    let mut u = String::from("sms:");
    if let Some(p) = phone {
        u.push('+');
        u.push_str(digits_only(p)?);
    }
    u.push(if ios { '&' } else { '?' });
    u.push_str("body=");
    u.push_str(&enc(body));
    Ok(u)
}

pub fn tel_url(phone: &str) -> AppResult<String> {
    Ok(format!("tel:+{}", digits_only(phone)?))
}

/// Yalnızca https://wa.me/, mailto:, sms:, tel: şemaları. Boşluk/kontrol/ASCII-dışı karakter yok.
pub fn is_allowed_url(url: &str) -> bool {
    if url.len() > 32_000 || !url.bytes().all(|b| b.is_ascii_graphic()) {
        return false;
    }
    ["https://wa.me/", "mailto:", "sms:", "tel:"]
        .iter()
        .any(|p| url.starts_with(p))
}

/// Beyaz listeden geçen URL'yi sistem varsayılan uygulamasıyla açar (Rust tarafı opener).
pub fn open<R: tauri::Runtime>(app: &tauri::AppHandle<R>, url: &str) -> AppResult<()> {
    use tauri_plugin_opener::OpenerExt;
    if !is_allowed_url(url) {
        return Err(AppError::internal("izin verilmeyen bağlantı engellendi"));
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| {
        eprintln!("[asi-takvimi] bağlantı açılamadı: {e}");
        AppError::validation("Bağlantı açılamadı. İlgili uygulama (WhatsApp, e-posta, mesajlar) kurulu olmayabilir.")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whatsapp() {
        assert_eq!(
            whatsapp_url(Some("+905321234567"), Some("*Aşı* Karnesi\n1+1&x=y#z")).unwrap(),
            "https://wa.me/905321234567?text=%2AA%C5%9F%C4%B1%2A%20Karnesi%0A1%2B1%26x%3Dy%23z"
        );
        assert_eq!(whatsapp_url(None, Some("a b")).unwrap(), "https://wa.me/?text=a%20b");
        assert!(whatsapp_url(Some("+90abc"), Some("x")).is_err());
        assert!(whatsapp_url(Some("+90532/../x"), Some("x")).is_err());
    }

    #[test]
    fn mailto() {
        assert_eq!(
            mailto_url(Some("ayse+x@hastane.com"), "Aşı Karnesi — Defne", Some("a\nb")).unwrap(),
            "mailto:ayse%2Bx@hastane.com?subject=A%C5%9F%C4%B1%20Karnesi%20%E2%80%94%20Defne&body=a%0D%0Ab"
        );
        assert_eq!(mailto_url(None, "S", None).unwrap(), "mailto:?subject=S");
        // adresteki ayraçlar kodlanır
        let u = mailto_url(Some("a@b.com?bcc=evil@x.com"), "S", None).unwrap();
        assert!(u.starts_with("mailto:a@b.com%3Fbcc%3Devil@x.com?subject="), "{u}");
    }

    #[test]
    fn sms_and_tel() {
        assert_eq!(sms_url(Some("+905321234567"), "a b", false).unwrap(), "sms:+905321234567?body=a%20b");
        assert_eq!(sms_url(Some("+905321234567"), "a b", true).unwrap(), "sms:+905321234567&body=a%20b");
        assert_eq!(sms_url(None, "x", false).unwrap(), "sms:?body=x");
        assert_eq!(sms_url(None, "x", true).unwrap(), "sms:&body=x");
        assert_eq!(tel_url("+905321234567").unwrap(), "tel:+905321234567");
        assert!(tel_url("+90;rm").is_err());
        assert!(tel_url("+123").is_err());
    }

    #[test]
    fn no_plus_or_raw_space_in_encoded_text() {
        let u = whatsapp_url(None, Some("a b+c")).unwrap();
        assert!(!u.contains(' ') && !u.contains("a+b") && u.contains("a%20b%2Bc"));
    }

    #[test]
    fn allow_list() {
        for ok in [
            "https://wa.me/905321234567?text=a%20b",
            "https://wa.me/?text=x",
            "mailto:a@b.com?subject=x",
            "mailto:?subject=x",
            "sms:+905321234567?body=x",
            "sms:&body=x",
            "tel:+905321234567",
        ] {
            assert!(is_allowed_url(ok), "{ok}");
        }
        for bad in [
            "http://wa.me/1",
            "https://wa.me.evil.com/1",
            "https://evil.com/https://wa.me/",
            "https://wa.me@evil.com/",
            "https://example.com",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "intent://x#Intent;end",
            "content://x",
            "data:text/html,x",
            "HTTPS://wa.me/1",
            "tel :+90",
            "tel:+90 532",
            "mailto:a@b.com\nBcc: x",
            "sms:+90ç",
            "",
            " https://wa.me/1",
        ] {
            assert!(!is_allowed_url(bad), "{bad:?}");
        }
        assert!(!is_allowed_url(&format!("https://wa.me/?text={}", "a".repeat(33_000))));
    }

    #[test]
    fn channel_deserialize() {
        assert_eq!(serde_json::from_str::<ShareChannel>("\"whatsapp\"").unwrap(), ShareChannel::Whatsapp);
        assert_eq!(serde_json::from_str::<ShareChannel>("\"system\"").unwrap(), ShareChannel::System);
        assert!(serde_json::from_str::<ShareChannel>("\"fax\"").is_err());
        assert_eq!(serde_json::from_str::<ContactAction>("\"call\"").unwrap(), ContactAction::Call);
        assert!(serde_json::from_str::<ContactAction>("\"sms\"").is_err());
    }
}
