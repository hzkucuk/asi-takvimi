//! e-Nabız "Elektronik Aşı Kartı" PDF'inden yapılmış aşıları içe aktarma.
//!
//! PDF cihazda okunur, hiçbir yere gönderilmez. Kartın biçimi belgelenmemiştir; ayrıştırıcı metin
//! katmanındaki sıraya dayanır: `Aşı adı  ✓ 1.Doz  GG.AA.YYYY  ✓ 2.Doz  GG.AA.YYYY ...`
//! (✓ yapıldı, ! bekliyor). Sonuç kullanıcıya önizleme olarak gösterilir, onaysız yazılmaz.
//! Belge doğrulanmaz: kayıtlara "doğrulandı" değil "e-Nabız kartından aktarıldı" denir.

use crate::error::{AppError, AppResult};
use crate::store::{self, Dose};
use crate::validate as v;
use chrono::NaiveDate;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

/// Kabul edilen en büyük PDF (e-Nabız kartı ~200 KB).
pub const MAX_PDF_BYTES: usize = 10 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    Nth(u32),
    Booster,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardEntry {
    /// Karttaki aşı adı ("Hep-B", "DaBT-İPA-HİB").
    pub name: String,
    pub kind: Kind,
    /// Yalnızca ✓ işaretli satırlar yapılmış sayılır.
    pub done: bool,
    pub date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Default)]
pub struct Card {
    pub person: Option<String>,
    pub birth: Option<NaiveDate>,
    pub entries: Vec<CardEntry>,
}

const NOT_A_CARD: &str = "Bu dosyada aşı kaydı bulunamadı. e-Nabız'dan indirdiğiniz Elektronik Aşı Kartı PDF'ini seçin.";
const UNREADABLE: &str = "PDF okunamadı. e-Nabız'dan indirdiğiniz dosyayı değiştirmeden seçin.";

/// PDF baytlarından metin çıkarır. Bozuk/kötü niyetli dosyada kütüphane panik atarsa hata döner.
pub fn pdf_text(bytes: &[u8]) -> AppResult<String> {
    if bytes.len() > MAX_PDF_BYTES || !bytes.starts_with(b"%PDF") {
        return Err(AppError::validation(UNREADABLE));
    }
    let owned = bytes.to_vec();
    std::panic::catch_unwind(move || pdf_extract::extract_text_from_mem(&owned))
        .map_err(|_| AppError::validation(UNREADABLE))?
        .map_err(|_| AppError::validation(UNREADABLE))
}

fn parse_date(tok: &str) -> Option<NaiveDate> {
    let t = tok.trim_matches(|c: char| !c.is_ascii_digit());
    if t.len() != 10 {
        return None;
    }
    NaiveDate::parse_from_str(t, "%d.%m.%Y").ok()
}

/// "1.Doz" → Nth(1), "6.Rapel" → Booster.
fn parse_kind(tok: &str) -> Option<Kind> {
    let (n, word) = tok.split_once('.')?;
    let n: u32 = n.parse().ok()?;
    match fold(word).as_str() {
        "DOZ" if (1..=20).contains(&n) => Some(Kind::Nth(n)),
        "RAPEL" => Some(Kind::Booster),
        _ => None,
    }
}

fn is_marker(tok: &str) -> bool {
    let mut c = tok.chars();
    matches!((c.next(), c.next()), (Some(ch), None) if !ch.is_alphanumeric())
}

fn is_done_marker(tok: &str) -> bool {
    matches!(tok, "✓" | "✔" | "☑")
}

/// Türkçe harfleri ASCII büyük harfe indirger, harf/rakam dışını atar: "DaBT-İPA-HİB" → "DABTIPAHIB".
pub fn fold(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'ı' | 'İ' | 'i' => 'I',
            'ş' | 'Ş' => 'S',
            'ğ' | 'Ğ' => 'G',
            'ü' | 'Ü' => 'U',
            'ö' | 'Ö' => 'O',
            'ç' | 'Ç' => 'C',
            c => c.to_ascii_uppercase(),
        })
        .filter(|c| c.is_ascii_alphanumeric())
        .collect()
}

/// Tablo başlığındaki sütun sözcükleri: ad biriktirmeyi sıfırlar.
fn is_header_word(f: &str) -> bool {
    matches!(f, "YAS" | "SONU" | "DOGUMDA" | "ASILAR")
}

pub fn parse_text(text: &str) -> Card {
    let toks: Vec<&str> = text.split_whitespace().collect();
    let mut card = Card::default();

    // Kişi ve doğum tarihi: "Adı Soyadı: X Y Doğum Tarihi: GG.AA.YYYY"
    for (i, t) in toks.iter().enumerate() {
        let f = fold(t);
        if f == "SOYADI" && card.person.is_none() {
            let name: Vec<&str> = toks[i + 1..]
                .iter()
                .take_while(|w| fold(w) != "DOGUM" && parse_date(w).is_none())
                .take(8)
                .copied()
                .collect();
            if !name.is_empty() {
                card.person = Some(name.join(" "));
            }
        }
        if f == "DOGUM" && toks.get(i + 1).map(|n| fold(n)) == Some("TARIHI".into()) && card.birth.is_none() {
            card.birth = toks[i + 2..].iter().take(3).find_map(|w| parse_date(w));
        }
    }

    let mut acc: Vec<&str> = vec![];
    let mut current: Option<String> = None;
    let mut marker: Option<&str> = None;
    let mut i = 0;
    while i < toks.len() {
        let t = toks[i];
        if let Some(kind) = parse_kind(t) {
            if !acc.is_empty() {
                current = Some(acc.join(" "));
                acc.clear();
            }
            let date = toks.get(i + 1).and_then(|n| parse_date(n));
            if date.is_some() {
                i += 1;
            }
            if let Some(name) = &current {
                card.entries.push(CardEntry {
                    name: name.clone(),
                    kind,
                    done: marker.is_some_and(is_done_marker),
                    date,
                });
            }
            marker = None;
        } else if is_marker(t) {
            marker = Some(t);
        } else if parse_date(t).is_some() || t.ends_with(':') || is_header_word(&fold(t)) {
            acc.clear();
            marker = None;
        } else {
            acc.push(t);
            marker = None;
        }
        i += 1;
    }
    card
}

/// Karttaki aşıyı uygulama kataloğundaki (kod, etiket) yuvasına eşler. Eski takvimler (beşli karma,
/// üç doz Hepatit B, dört doz KPA) bugünkü katalogda yuvası olmayan dozlar üretir: onlar `None`
/// döner ve özel aşı olarak eklenir.
pub fn catalog_slot(name: &str, kind: &Kind) -> Option<(&'static str, String)> {
    let f = fold(name);
    let nth = |max: u32| match kind {
        Kind::Nth(n) if *n <= max => Some(format!("{n}. doz")),
        _ => None,
    };
    let booster = || matches!(kind, Kind::Booster).then(|| "Rapel".to_string());
    let code: &'static str;
    let label = if f == "HEPB" || f == "HEPATITB" {
        code = "HEPB";
        nth(1)
    } else if f == "BCG" {
        code = "BCG";
        nth(1)
    } else if f.starts_with("KPA") {
        code = "KPA";
        nth(2).or_else(booster)
    } else if f.starts_with("DABT") && f.contains("HIB") {
        // Beşli (DaBT-İPA-HİB) ve altılı (…-HepB) karma: aynı yuvalar.
        code = "ALTILI";
        nth(3).or_else(booster)
    } else if f == "DABTIPA" {
        code = "DABTIPA";
        booster()
    } else if f == "OPA" {
        code = "OPA";
        nth(2)
    } else if f == "KKK" {
        code = "KKK";
        nth(2)
    } else if f == "SUCICEGI" {
        code = "SUCICEGI";
        nth(2)
    } else if f == "HEPATITA" || f == "HEPA" {
        code = "HEPA";
        nth(2)
    } else if f == "TD" {
        code = "TD";
        booster()
    } else {
        return None;
    };
    label.map(|l| (code, l))
}

fn custom_label(kind: &Kind) -> String {
    match kind {
        Kind::Nth(n) => format!("{n}. doz"),
        Kind::Booster => "Rapel".to_string(),
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PreviewItem {
    /// Karttaki aşı adı.
    pub name: String,
    /// Uygulamadaki doz etiketi ("1. doz", "Rapel").
    pub label: String,
    pub date: String,
    /// Eşleşen doz (katalog yuvası ya da daha önce aktarılmış özel doz).
    pub dose_id: Option<i64>,
    /// Hedef aşı kodu; yuva yoksa `OZEL`.
    pub vaccine_code: String,
    /// `mark` (işaretlenecek), `custom` (özel doz eklenecek), `same` (zaten aynı tarihle kayıtlı),
    /// `differs` (kayıtlı ama tarih farklı), `invalid` (tarih doğumdan önce/gelecekte).
    pub action: String,
    pub existing_date: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PendingItem {
    pub name: String,
    pub label: String,
    pub date: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Preview {
    pub person: Option<String>,
    pub birth_date: Option<String>,
    /// Karttaki doğum tarihi çocuğunkiyle aynı mı (kart başka çocuğun olabilir).
    pub birth_matches: bool,
    pub items: Vec<PreviewItem>,
    /// Kartta bekleyen (✓ olmayan) dozlar: yalnızca bilgi.
    pub pending: Vec<PendingItem>,
}

pub fn preview(card: &Card, child_birth: NaiveDate, doses: &[Dose], today: NaiveDate) -> AppResult<Preview> {
    if card.entries.is_empty() {
        return Err(AppError::validation(NOT_A_CARD));
    }
    let mut used: Vec<i64> = vec![];
    let mut items = vec![];
    let mut pending = vec![];
    for e in &card.entries {
        let Some(date) = e.date.filter(|_| e.done) else {
            pending.push(PendingItem {
                name: e.name.clone(),
                label: custom_label(&e.kind),
                date: e.date.map(v::iso),
            });
            continue;
        };
        let iso = v::iso(date);
        let slot = catalog_slot(&e.name, &e.kind).and_then(|(code, label)| {
            doses
                .iter()
                .find(|d| !d.is_custom && d.vaccine_code == code && d.dose_label == label && !used.contains(&d.id))
                .map(|d| (code, label, d))
        });
        let (code, label, found) = match slot {
            Some((code, label, d)) => (code.to_string(), label, Some(d)),
            None => {
                let label = custom_label(&e.kind);
                let d = doses.iter().find(|d| {
                    d.is_custom && !used.contains(&d.id) && fold(&d.vaccine_name) == fold(&e.name) && d.dose_label == label
                });
                (crate::calendar::CUSTOM_CODE.to_string(), label, d)
            }
        };
        if let Some(d) = found {
            used.push(d.id);
        }
        let existing_date = found.and_then(|d| (d.status == "done").then(|| d.done_date.clone()).flatten());
        let action = if date > today || date < child_birth {
            "invalid"
        } else if let Some(ex) = &existing_date {
            if *ex == iso { "same" } else { "differs" }
        } else if found.is_some() {
            "mark"
        } else {
            "custom"
        };
        items.push(PreviewItem {
            name: e.name.clone(),
            label,
            date: iso,
            dose_id: found.map(|d| d.id),
            vaccine_code: code,
            action: action.to_string(),
            existing_date,
        });
    }
    Ok(Preview {
        person: card.person.clone(),
        birth_date: card.birth.map(v::iso),
        birth_matches: card.birth == Some(child_birth),
        items,
        pending,
    })
}

#[derive(Debug, Clone, Deserialize)]
pub struct ImportItem {
    /// Var olan doz; yoksa özel doz eklenir.
    pub dose_id: Option<i64>,
    pub name: String,
    pub label: String,
    pub date: String,
}

/// Seçilen satırları tek işlemde yazar: var olan dozlar "yapıldı" (karttaki tarihle), yuvası olmayanlar
/// yapılmış özel doz olarak eklenir. Boş not alanına `note` yazılır. Yazılan doz sayısını döner.
pub fn apply(conn: &mut Connection, child_id: i64, items: &[ImportItem], note: Option<&str>, today: NaiveDate) -> AppResult<usize> {
    if items.is_empty() || items.len() > v::BULK_MAX {
        return Err(AppError::validation(format!("Bir seferde 1-{} doz işaretlenebilir.", v::BULK_MAX)));
    }
    let note = v::optional_text(&note.map(String::from), "Not", v::NOTE_MAX, true)?;
    store::import_done(conn, child_id, items, note.as_deref(), today)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gerçek bir kartın `pdf-extract` çıktısı (kişi bilgisi değiştirildi).
    const SAMPLE: &str = "T.C .  S A ĞL IK  BA KANL IĞI\nELEKTRONİK AŞI KARTI\n\nAdı Soyadı:  ÖRNEK ÇOCUK ADI\nDoğum Tarihi:  28.11.2012 Oluşturma Tarihi: 04.12.2026\n\nAşılar Doğumda 1.\nAyın Sonu 2.\nAyın Sonu 4.\nAyın Sonu 6.\nAyın Sonu 12.\nAyın Sonu 18.\nAyın Sonu 24.\nAyın Sonu 48.\nAyın Sonu 13\nYaş\n\nTd ! 6.Rapel\n\n25.11.2025\n\nHep-B ✓ 1.Doz\n\n28.11.2012\n ✓ 2.Doz\n\n28.12.2012\n ✓ 3.Doz\n\n13.06.2013\n\nBCG ✓ 1.Doz\n\n27.01.2013\n\nKPA ✓ 1.Doz\n\n27.01.2013\n ✓ 2.Doz\n\n01.04.2013\n ✓ 3.Doz\n\n13.06.2013\n ✓ 6.Rapel\n\n03.12.2013\n\nDaBT-İPA-HİB ✓ 1.Doz\n\n27.01.2013\n ✓ 2.Doz\n\n01.04.2013\n ✓ 3.Doz\n\n13.06.2013\n ✓ 6.Rapel\n\n26.05.2014\n\nOPA ✓ 1.Doz\n\n13.06.2013\n ✓ 2.Doz\n\n26.05.2014\n\nKKK ✓ 1.Doz\n\n03.12.2013\n ✓ 2.Doz\n\n20.01.2020\n\nSuçiçeği ✓ 1.Doz\n\n03.12.2013\n\nHepatit A ✓ 1.Doz\n\n26.05.2014\n ✓ 2.Doz\n\n19.12.2014\n\nDaBT-İPA ✓ 6.Rapel\n\n20.01.2020\n\n\n\nTd: Erişkin Tipi Difteri-Tetanoz Aşısı Hep-B: Hepatit B Aşısı Pediatrik\nBCG: BCG Aşısı KPA: Konjuge Pnömokok Aşı\nDaBT-İPA-HİB: Difteri, Aselüler Boğmaca, Tetanoz, İnaktif Polio, Hemofilus Influenza Tip B Aşısı\nOPA: Oral Polio Aşısı\nKKK: Kızamık, Kızamıkçık, Kabakulak Aşısı Suçiçeği: Suçiçeği Aşısı\nHepatit A: Hepatit A Aşısı Pediatrik DaBT-İPA: Difteri, Aselüler Boğmaca, Tetanoz, İnaktif Polio\nBu belge e-Nabız üzerinden alınmıştır. Tarih: 04.12.2026 12:53\n";

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn parses_header_and_all_rows() {
        let c = parse_text(SAMPLE);
        assert_eq!(c.person.as_deref(), Some("ÖRNEK ÇOCUK ADI"));
        assert_eq!(c.birth, Some(d("2012-11-28")));
        assert_eq!(c.entries.len(), 21);
        let td = &c.entries[0];
        assert_eq!((td.name.as_str(), &td.kind, td.done, td.date), ("Td", &Kind::Booster, false, Some(d("2025-11-25"))));
        let hep: Vec<_> = c.entries.iter().filter(|e| e.name == "Hep-B").collect();
        assert_eq!(hep.len(), 3);
        assert!(hep.iter().all(|e| e.done));
        assert_eq!(hep[2].kind, Kind::Nth(3));
        assert_eq!(hep[2].date, Some(d("2013-06-13")));
        let ha: Vec<_> = c.entries.iter().filter(|e| e.name == "Hepatit A").collect();
        assert_eq!(ha.len(), 2);
        let last = c.entries.last().unwrap();
        assert_eq!((last.name.as_str(), &last.kind, last.date), ("DaBT-İPA", &Kind::Booster, Some(d("2020-01-20"))));
        assert_eq!(c.entries.iter().filter(|e| e.done).count(), 20);
    }

    #[test]
    fn maps_old_and_new_names_to_catalog_slots() {
        assert_eq!(catalog_slot("Hep-B", &Kind::Nth(1)), Some(("HEPB", "1. doz".into())));
        assert_eq!(catalog_slot("Hep-B", &Kind::Nth(2)), None);
        assert_eq!(catalog_slot("KPA", &Kind::Nth(3)), None);
        assert_eq!(catalog_slot("KPA", &Kind::Booster), Some(("KPA", "Rapel".into())));
        assert_eq!(catalog_slot("DaBT-İPA-HİB", &Kind::Nth(2)), Some(("ALTILI", "2. doz".into())));
        assert_eq!(catalog_slot("DaBT-İPA-HİB-HepB", &Kind::Booster), Some(("ALTILI", "Rapel".into())));
        assert_eq!(catalog_slot("DaBT-İPA", &Kind::Booster), Some(("DABTIPA", "Rapel".into())));
        assert_eq!(catalog_slot("Suçiçeği", &Kind::Nth(1)), Some(("SUCICEGI", "1. doz".into())));
        assert_eq!(catalog_slot("Hepatit A", &Kind::Nth(2)), Some(("HEPA", "2. doz".into())));
        assert_eq!(catalog_slot("Td", &Kind::Booster), Some(("TD", "Rapel".into())));
        assert_eq!(catalog_slot("Rota", &Kind::Nth(1)), None);
    }

    /// Gerçek bir kartla deneme (dosya depoda yok, kişisel veri): `ENABIZ_PDF=/yol/kart.pdf cargo test enabiz`.
    #[test]
    fn preview_apply_and_reimport_end_to_end() {
        let mut conn = crate::db::open_memory();
        let today = d("2026-12-04");
        let child = crate::store::add_child(
            &mut conn,
            &crate::store::ChildInput { name: "Örnek".into(), birth_date: "2012-11-28".into(), gender: Some("e".into()), color: 0, photo_path: None, country: None },
            false,
            today,
        )
        .unwrap();
        let card = parse_text(SAMPLE);
        let doses = crate::store::list_doses(&conn, child.id).unwrap();
        let p = preview(&card, d("2012-11-28"), &doses, today).unwrap();
        assert!(p.birth_matches);
        assert_eq!(p.pending.len(), 1, "Td rapeli bekliyor");
        assert!(p.items.iter().all(|i| i.action == "mark" || i.action == "custom"), "{:?}", p.items);
        // Yuvası olmayanlar (Hep-B 2-3, KPA 3) özel doz olur.
        let custom: Vec<_> = p.items.iter().filter(|i| i.action == "custom").map(|i| (i.name.as_str(), i.label.as_str())).collect();
        assert_eq!(custom, vec![("Hep-B", "2. doz"), ("Hep-B", "3. doz"), ("KPA", "3. doz")]);

        let items: Vec<ImportItem> = p
            .items
            .iter()
            .map(|i| ImportItem { dose_id: i.dose_id, name: i.name.clone(), label: i.label.clone(), date: i.date.clone() })
            .collect();
        let n = apply(&mut conn, child.id, &items, Some("e-Nabız"), today).unwrap();
        assert_eq!(n, items.len());

        // İkinci aktarma: hepsi aynı tarihle kayıtlı, yeni özel doz eklenmez.
        let doses = crate::store::list_doses(&conn, child.id).unwrap();
        let again = preview(&card, d("2012-11-28"), &doses, today).unwrap();
        assert!(again.items.iter().all(|i| i.action == "same"), "{:?}", again.items);
        assert_eq!(doses.iter().filter(|x| x.is_custom).count(), 3);
        let kkk2 = doses.iter().find(|x| x.vaccine_code == "KKK" && x.dose_label == "2. doz").unwrap();
        assert_eq!((kkk2.status.as_str(), kkk2.done_date.as_deref()), ("done", Some("2020-01-20")));
    }

    #[test]
    fn real_pdf_from_env() {
        let Ok(path) = std::env::var("ENABIZ_PDF") else { return };
        let card = parse_text(&pdf_text(&std::fs::read(path).unwrap()).unwrap());
        assert!(card.birth.is_some());
        assert!(!card.entries.is_empty());
        for e in &card.entries {
            println!("{:<14} {:?} done={} {:?} -> {:?}", e.name, e.kind, e.done, e.date, catalog_slot(&e.name, &e.kind));
        }
    }

    #[test]
    fn rejects_non_card_text_and_garbage_bytes() {
        let c = parse_text("Merhaba dünya 12.03.2019 rastgele metin");
        assert!(c.entries.is_empty());
        assert!(preview(&c, d("2019-01-01"), &[], d("2025-12-04")).is_err());
        assert!(pdf_text(b"not a pdf").is_err());
        assert!(pdf_text(b"%PDF-1.4 bozuk").is_err());
    }
}
