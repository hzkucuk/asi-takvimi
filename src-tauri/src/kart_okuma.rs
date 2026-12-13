//! Kâğıt aşı kartının fotoğrafından yapılmış aşıları okuma.
//!
//! Yazı tanıma telefonda yapılır (Android ML Kit, iOS Vision); buraya yalnızca satırlar ve konumları gelir.
//! Hiçbir şey dışarı gitmez. Ayrıştırma iki düzeni tanır:
//! - aynı satırda ad ve tarih ("KKK 1. doz 12.03.2026"),
//! - tablo: solda aşı adı, aynı yükseklikte hücrelerde tarihler (Bakanlık kâğıt kartı).
//!
//! Okuma kusurlu olabilir (el yazısı): sonuç e-Nabız aktarmadaki önizlemeye gider, kullanıcı
//! düzeltip onaylamadan hiçbir şey yazılmaz.

use crate::enabiz::{fold, Card, CardEntry, Kind};
use chrono::{Datelike, NaiveDate};
use serde::Deserialize;

/// Yazı tanımadan gelen satır; konum görüntüye göre 0..1 (sol üst köken).
/// `x` ve `w` telefon tarafından gelir; eşleştirme şimdilik yalnız satır konumunu (`y`, `h`) kullanır.
#[derive(Debug, Clone, Deserialize)]
#[allow(dead_code)]
pub struct OcrLine {
    pub text: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub w: f64,
    #[serde(default)]
    pub h: f64,
}

/// En fazla bu kadar satır işlenir (kötü niyetli/bozuk girdiye karşı).
pub const MAX_LINES: usize = 2000;

/// (görünen ad, tanıyan anahtarlar, sıralı doz sayısı, rapel var mı). Sıra önemli: özgül olan önce.
const VACCINES: &[(&str, &[&str], u32, bool)] = &[
    ("DaBT-İPA-Hib", &["DABTIPAHIB", "ALTILI", "BESLI", "ALTILIKARMA", "BESLIKARMA"], 3, true),
    ("DaBT-İPA", &["DABTIPA", "DORTLU", "DORTLUKARMA"], 0, true),
    ("Hepatit B", &["HEPATITB", "HEPB"], 1, false),
    ("Hepatit A", &["HEPATITA", "HEPA"], 2, false),
    ("BCG", &["BCG", "VEREM"], 1, false),
    ("KPA", &["KPA", "PNOMOKOK", "KONJUGEPNOMOKOK"], 2, true),
    ("OPA", &["OPA", "OPV", "POLIO"], 2, false),
    ("KKK", &["KKK", "KIZAMIK"], 2, false),
    ("Suçiçeği", &["SUCICEGI", "VARISELLA"], 2, false),
    ("Td", &["TD", "TETANOSDIFTERI", "ERISKINTIPDIFTERI"], 0, true),
];

/// Latin harfe benzeyen Kiril ve Yunan harflerini Latin karşılığına çevirir: iOS Vision dil
/// düzeltmesi kapalıyken "KPA"yı "КРА" (Kiril) okuyabiliyor.
fn latin(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'А' | 'а' | 'Α' | 'α' => 'A',
            'В' | 'в' | 'Β' | 'β' => 'B',
            'С' | 'с' | 'ϲ' => 'C',
            'Е' | 'е' | 'Ε' | 'ε' => 'E',
            'Н' | 'н' | 'Η' => 'H',
            'І' | 'і' | 'Ι' => 'I',
            'К' | 'к' | 'Κ' | 'κ' => 'K',
            'М' | 'м' | 'Μ' => 'M',
            'О' | 'о' | 'Ο' | 'ο' => 'O',
            'Р' | 'р' | 'Ρ' | 'ρ' => 'P',
            'Т' | 'т' | 'Τ' | 'τ' => 'T',
            'Х' | 'х' | 'Χ' | 'χ' => 'X',
            'У' | 'у' | 'Υ' => 'Y',
            _ => c,
        })
        .collect()
}

/// Satırdaki aşı (VACCINES indeksi). Sözcükler tek tek ve bitişik ikili olarak denenir
/// ("Hepatit B" iki sözcük, "DaBT-İPA-Hib" tek sözcük).
fn vaccine_of(text: &str) -> Option<usize> {
    let text = latin(text);
    let words: Vec<String> = text.split_whitespace().map(fold).filter(|w| !w.is_empty()).collect();
    let mut cands: Vec<String> = words.clone();
    for p in words.windows(2) {
        cands.push(format!("{}{}", p[0], p[1]));
    }
    for (i, (_, keys, _, _)) in VACCINES.iter().enumerate() {
        if cands.iter().any(|c| keys.iter().any(|k| c == k || (k.len() >= 6 && c.starts_with(k)))) {
            return Some(i);
        }
    }
    None
}

/// Satırdaki tarihler: GG.AA.YYYY, GG/AA/YY, GG-AA-YYYY (iki haneli yıl 2000'li sayılır, bugünden
/// sonrası 1900'lü). Geçersiz gün/ay atılır.
fn dates_in(text: &str, today: NaiveDate) -> Vec<NaiveDate> {
    let mut out = vec![];
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_ascii_digit() || (i > 0 && chars[i - 1].is_ascii_digit()) {
            i += 1;
            continue;
        }
        let mut parts: Vec<String> = vec![String::new()];
        let mut j = i;
        while j < chars.len() && parts.len() <= 3 {
            let c = chars[j];
            if c.is_ascii_digit() {
                parts.last_mut().unwrap().push(c);
            } else if matches!(c, '.' | '/' | '-' | ',') && parts.len() < 3 && !parts.last().unwrap().is_empty() {
                parts.push(String::new());
            } else {
                break;
            }
            j += 1;
        }
        if parts.len() == 3 {
            let (d, m, y) = (&parts[0], &parts[1], &parts[2]);
            if (1..=2).contains(&d.len()) && (1..=2).contains(&m.len()) && (y.len() == 2 || y.len() == 4) {
                let mut yy: i32 = y.parse().unwrap_or(0);
                if y.len() == 2 {
                    yy += 2000;
                    if yy > today.year() {
                        yy -= 100;
                    }
                }
                if let Some(dt) = NaiveDate::from_ymd_opt(yy, m.parse().unwrap_or(0), d.parse().unwrap_or(0)) {
                    out.push(dt);
                }
            }
            i = j;
        } else {
            i = j.max(i + 1);
        }
    }
    out
}

/// Satırlardan kart: her aşı için tarihler artan sırada dozlara dağıtılır
/// (1. doz, 2. doz, ... sonra rapel). Doğum tarihi "Doğum" yazan satırdan alınır.
pub fn card_from_lines(lines: &[OcrLine], today: NaiveDate) -> Card {
    let lines = &lines[..lines.len().min(MAX_LINES)];
    let mut card = Card::default();
    // Etiket satırları: (aşı, dikey merkez, yükseklik)
    let labels: Vec<(usize, f64, f64)> = lines
        .iter()
        .filter_map(|l| vaccine_of(&l.text).map(|v| (v, l.y + l.h / 2.0, l.h.max(0.005))))
        .collect();
    let mut per: Vec<Vec<NaiveDate>> = vec![vec![]; VACCINES.len()];
    for l in lines {
        let ds: Vec<NaiveDate> = dates_in(&l.text, today).into_iter().filter(|d| *d <= today).collect();
        if ds.is_empty() {
            continue;
        }
        let f = fold(&l.text);
        if f.contains("DOGUM") && !f.contains("DOGUMDA") && card.birth.is_none() {
            card.birth = ds.first().copied();
            continue;
        }
        let target = vaccine_of(&l.text).or_else(|| {
            // Tablo hücresi: aynı yükseklikteki en yakın etiket (bir satır yüksekliği payıyla).
            let cy = l.y + l.h / 2.0;
            labels
                .iter()
                .map(|(v, ly, lh)| (*v, (cy - ly).abs(), lh.max(l.h)))
                .filter(|(_, dy, tol)| *dy <= tol * 0.9)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(v, _, _)| v)
        });
        if let Some(v) = target {
            per[v].extend(ds);
        }
    }
    if let Some(b) = card.birth {
        for list in &mut per {
            list.retain(|d| *d >= b);
        }
    }
    for (v, mut ds) in per.into_iter().enumerate() {
        ds.sort();
        ds.dedup();
        let (name, _, nth, booster) = VACCINES[v];
        for (i, date) in ds.into_iter().enumerate() {
            let n = i as u32 + 1;
            let kind = if n <= nth || !booster {
                Kind::Nth(n)
            } else {
                Kind::Booster
            };
            // Rapelden sonra gelen fazladan tarih ikinci rapel değildir: özel doz olarak önizlemede görünür.
            let kind = if booster && n > nth + 1 { Kind::Nth(n) } else { kind };
            card.entries.push(CardEntry { name: name.to_string(), kind, done: true, date: Some(date) });
        }
    }
    card
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enabiz::catalog_slot;

    fn d(y: i32, m: u32, dd: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, dd).unwrap()
    }
    fn l(text: &str, x: f64, y: f64) -> OcrLine {
        OcrLine { text: text.into(), x, y, w: 0.1, h: 0.02 }
    }
    fn today() -> NaiveDate {
        d(2026, 12, 13)
    }

    #[test]
    fn dates_in_various_forms() {
        let t = today();
        assert_eq!(dates_in("12.03.2026", t), vec![d(2026, 3, 12)]);
        assert_eq!(dates_in("1/2/26 ve 05-11-2025", t), vec![d(2026, 2, 1), d(2025, 11, 5)]);
        assert_eq!(dates_in("31.02.2026", t), vec![]);
        assert_eq!(dates_in("2.ay sonu", t), vec![]);
        // iki haneli yıl gelecekteyse geçen yüzyıl
        assert_eq!(dates_in("01.01.99", t), vec![d(1999, 1, 1)]);
        assert_eq!(dates_in("tel 0532 123 45 67", t), vec![]);
    }

    #[test]
    fn vaccine_names() {
        let n = |s: &str| vaccine_of(s).map(|i| VACCINES[i].0);
        assert_eq!(n("DaBT-İPA-Hib-HepB"), Some("DaBT-İPA-Hib"));
        assert_eq!(n("DaBT-İPA"), Some("DaBT-İPA"));
        // iOS Vision: Kiril harflerle okunmuş "KPA" ve "BCG"
        assert_eq!(n("КРА"), Some("KPA"));
        assert_eq!(n("ВСG"), Some("BCG"));
        assert_eq!(n("Hepatit B"), Some("Hepatit B"));
        assert_eq!(n("HEPATİT A"), Some("Hepatit A"));
        assert_eq!(n("Kızamık Kızamıkçık Kabakulak (KKK)"), Some("KKK"));
        assert_eq!(n("Suçiçeği"), Some("Suçiçeği"));
        assert_eq!(n("Td"), Some("Td"));
        assert_eq!(n("Tarih"), None);
        assert_eq!(n("Doğumda"), None);
        // her görünen ad e-Nabız eşlemesinde bir katalog yuvasına düşer
        for (name, _, nth, booster) in VACCINES {
            let k = if *nth > 0 { Kind::Nth(1) } else { Kind::Booster };
            assert!(catalog_slot(name, &k).is_some(), "{name}");
            if *booster && *nth > 0 {
                assert!(catalog_slot(name, &Kind::Booster).is_some(), "{name} rapel");
            }
        }
    }

    #[test]
    fn same_line_layout() {
        let lines = vec![
            l("Doğum tarihi: 15.06.2025", 0.1, 0.05),
            l("Hepatit B 15.06.2025", 0.1, 0.2),
            l("KKK 1. doz 15.06.2026", 0.1, 0.3),
            l("BCG 20.08.2025", 0.1, 0.4),
        ];
        let c = card_from_lines(&lines, today());
        assert_eq!(c.birth, Some(d(2025, 6, 15)));
        assert_eq!(c.entries.len(), 3);
        assert!(c.entries.iter().all(|e| e.done));
        let kkk = c.entries.iter().find(|e| e.name == "KKK").unwrap();
        assert_eq!(kkk.kind, Kind::Nth(1));
        assert_eq!(kkk.date, Some(d(2026, 6, 15)));
    }

    #[test]
    fn table_layout_rows_and_order() {
        // Bakanlık kartı gibi: solda ad, sağda hücrelerde tarihler (karışık sırayla okunmuş)
        let lines = vec![
            l("DaBT-İPA-Hib-HepB", 0.05, 0.30),
            l("15.12.2025", 0.60, 0.305),
            l("15.08.2025", 0.30, 0.298),
            l("15.10.2025", 0.45, 0.301),
            l("KPA", 0.05, 0.40),
            l("15.08.2025", 0.30, 0.402),
            l("16.10.2025", 0.45, 0.399),
            l("BCG", 0.05, 0.50),
            l("2.ay sonu", 0.30, 0.10),
            l("15.09.2026", 0.60, 0.70), // hiçbir satıra yakın değil: atılır
        ];
        let c = card_from_lines(&lines, today());
        let alt: Vec<_> = c.entries.iter().filter(|e| e.name == "DaBT-İPA-Hib").collect();
        assert_eq!(alt.len(), 3);
        assert_eq!(alt[0].date, Some(d(2025, 8, 15)));
        assert_eq!(alt[0].kind, Kind::Nth(1));
        assert_eq!(alt[2].date, Some(d(2025, 12, 15)));
        let kpa: Vec<_> = c.entries.iter().filter(|e| e.name == "KPA").collect();
        assert_eq!(kpa.len(), 2);
        assert_eq!(c.entries.len(), 5);
        // önizleme e-Nabız eşlemesiyle aynı yuvaları bulur
        assert_eq!(catalog_slot(&alt[2].name, &alt[2].kind), Some(("ALTILI", "3. doz".into())));
    }

    #[test]
    fn boosters_and_future_and_before_birth() {
        let lines = vec![
            l("Doğum Tarihi 01.01.2022", 0.1, 0.02),
            l("KPA 01.03.2022 01.05.2022 01.01.2023", 0.1, 0.2),
            l("Td 01.01.2030", 0.1, 0.3),       // gelecek: atılır
            l("BCG 01.01.2020", 0.1, 0.4),      // doğumdan önce: atılır
        ];
        let c = card_from_lines(&lines, today());
        let kinds: Vec<_> = c.entries.iter().map(|e| (e.name.as_str(), e.kind.clone())).collect();
        assert_eq!(kinds, vec![("KPA", Kind::Nth(1)), ("KPA", Kind::Nth(2)), ("KPA", Kind::Booster)]);
    }

    #[test]
    fn noise_only_gives_empty_card() {
        let lines = vec![l("T.C. SAĞLIK BAKANLIĞI", 0.1, 0.1), l("AŞI KARTI", 0.1, 0.2), l("Ad Soyad", 0.1, 0.3)];
        assert!(card_from_lines(&lines, today()).entries.is_empty());
        let many: Vec<OcrLine> = (0..5000).map(|i| l("KKK 01.01.2026", 0.1, i as f64 / 5000.0)).collect();
        assert!(card_from_lines(&many, today()).entries.len() <= 2);
    }

    #[test]
    fn ios_vision_reading_of_test_card() {
        // Deneme kartının macOS/iOS Vision çıktısı (accurate, dil düzeltmesi kapalı): KPA Kiril okunmuş.
        let lines = vec![
            OcrLine { text: "T.C. SAĞLIK BAKANLIĞI AŞI KARTI".into(), x: 0.2485, y: 0.0233, w: 0.3605, h: 0.0467 },
            OcrLine { text: "Adı Soyadı: Defne Deneme Doğum Tarihi: 28.02.2014".into(), x: 0.0349, y: 0.0953, w: 0.4244, h: 0.0372 },
            OcrLine { text: "Doğumda".into(), x: 0.2917, y: 0.1667, w: 0.0833, h: 0.0467 },
            OcrLine { text: "28.02.2014".into(), x: 0.2965, y: 0.2394, w: 0.0960, h: 0.0375 },
            OcrLine { text: "2. ay sonu".into(), x: 0.4344, y: 0.1639, w: 0.0760, h: 0.0373 },
            OcrLine { text: "4. ay sonu".into(), x: 0.5741, y: 0.1649, w: 0.0742, h: 0.0329 },
            OcrLine { text: "Hepatit B".into(), x: 0.0363, y: 0.2345, w: 0.0859, h: 0.0427 },
            OcrLine { text: "BCG".into(), x: 0.0349, y: 0.3465, w: 0.0451, h: 0.0395 },
            OcrLine { text: "КРА".into(), x: 0.0334, y: 0.4535, w: 0.0436, h: 0.0395 },
            OcrLine { text: "DaBT-İPA-Hib-HepB".into(), x: 0.0349, y: 0.5651, w: 0.1846, h: 0.0395 },
            OcrLine { text: "OPA".into(), x: 0.0363, y: 0.6767, w: 0.0422, h: 0.0372 },
            OcrLine { text: "KKK".into(), x: 0.0378, y: 0.7884, w: 0.0407, h: 0.0302 },
            OcrLine { text: "30.04.2014".into(), x: 0.4331, y: 0.3483, w: 0.0975, h: 0.0382 },
            OcrLine { text: "29.04.2014".into(), x: 0.4331, y: 0.4581, w: 0.0974, h: 0.0419 },
            OcrLine { text: "29.04.2014".into(), x: 0.4345, y: 0.5691, w: 0.0961, h: 0.0386 },
            OcrLine { text: "02.07.2014".into(), x: 0.5725, y: 0.4573, w: 0.0933, h: 0.0412 },
            OcrLine { text: "02.07.2014".into(), x: 0.5725, y: 0.5704, w: 0.0934, h: 0.0366 },
            OcrLine { text: "6. ay sonu".into(), x: 0.7105, y: 0.1655, w: 0.0760, h: 0.0335 },
            OcrLine { text: "05.09.2014".into(), x: 0.7091, y: 0.5687, w: 0.0977, h: 0.0393 },
            OcrLine { text: "05.09.2014".into(), x: 0.7077, y: 0.6780, w: 0.0977, h: 0.0417 },
            OcrLine { text: "18. ay sonu".into(), x: 0.8459, y: 0.1628, w: 0.0843, h: 0.0349 },
            OcrLine { text: "10.09.2015".into(), x: 0.8459, y: 0.5698, w: 0.0945, h: 0.0372 },
            OcrLine { text: "10.09.2015".into(), x: 0.8459, y: 0.6791, w: 0.0945, h: 0.0372 },
        ];
        let c = card_from_lines(&lines, today());
        assert_eq!(c.birth, Some(d(2014, 2, 28)));
        let n = |name: &str| c.entries.iter().filter(|e| e.name == name).count();
        assert_eq!((n("DaBT-İPA-Hib"), n("Hepatit B"), n("BCG"), n("KPA"), n("OPA")), (4, 1, 1, 2, 2));
        assert_eq!(c.entries.len(), 10);
        let alt: Vec<_> = c.entries.iter().filter(|e| e.name == "DaBT-İPA-Hib").collect();
        assert_eq!((alt[3].kind.clone(), alt[3].date), (Kind::Booster, Some(d(2015, 9, 10))));
    }
}
