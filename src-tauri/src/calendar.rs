//! Resmi aşı takvimi kataloğu ve tarih hesabı.
//! Veri: Sağlık Bakanlığı HSGM aşı kartı (1 Eylül 2026 itibarıyla), `data/tr-takvim-2026-09.json`.

use chrono::{Months, NaiveDate};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// Üretilen dozlara yazılan takvim sürümü (`doses.schedule_version`).
pub const SCHEDULE_VERSION: &str = "2026-09";
/// Özel (kullanıcı eklemeli) dozların aşı kodu.
pub const CUSTOM_CODE: &str = "OZEL";
/// Rapor ve kullanıcıya gösterilen takvim kaynağı.
pub const SOURCE_LINE: &str = "Sağlık Bakanlığı Ulusal Çocukluk Dönemi Aşılama Takvimi (1 Eylül 2026)";

const RAW: &str = include_str!("../data/tr-takvim-2026-09.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoseDef {
    pub doz: i64,
    pub etiket: String,
    /// Doğumdan itibaren takvim ayı (0 = doğumda, 156 = 13 yaş).
    pub yas_ay: u32,
    pub yas_metin: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vaccine {
    pub kod: String,
    pub ad: String,
    pub kisa_ad: String,
    pub tam_ad: String,
    pub aciklama: String,
    pub dozlar: Vec<DoseDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Suggestion {
    pub ad: String,
    pub not: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalog {
    pub surum: String,
    pub kaynak_ozet: String,
    pub kaynak_url: String,
    pub asilar: Vec<Vaccine>,
    pub ozel_oneriler: Vec<Suggestion>,
}

pub fn catalog() -> &'static Catalog {
    static CAT: OnceLock<Catalog> = OnceLock::new();
    // Gömülü veri derleme zamanında sabit; testlerde doğrulanır.
    CAT.get_or_init(|| serde_json::from_str(RAW).expect("gömülü takvim verisi geçersiz"))
}

pub fn short_name(code: &str) -> Option<&'static str> {
    catalog()
        .asilar
        .iter()
        .find(|v| v.kod == code)
        .map(|v| v.kisa_ad.as_str())
}

/// Doğum tarihine takvim ayı ekler; hedef ayda gün yoksa ayın son gününe taşar
/// (31 Ocak + 1 ay = 28/29 Şubat). 13 yaş = 156 ay.
pub fn add_months(birth: NaiveDate, months: u32) -> NaiveDate {
    birth
        .checked_add_months(Months::new(months))
        .unwrap_or(NaiveDate::MAX)
}

/// Doğumdan `today`'e tam geçen takvim ayı (negatifse 0).
pub fn age_months(birth: NaiveDate, today: NaiveDate) -> u32 {
    use chrono::Datelike;
    let raw = (today.year() - birth.year()) * 12 + today.month() as i32 - birth.month() as i32;
    let mut m = raw.max(0) as u32;
    while m > 0 && add_months(birth, m) > today {
        m -= 1;
    }
    m
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedDose {
    pub vaccine_code: String,
    pub dose_label: String,
    pub due_date: NaiveDate,
}

/// Bir çocuk için katalogdaki tüm dozları (20 adet) vade tarihine göre sıralı üretir.
pub fn generate_doses(birth: NaiveDate) -> Vec<PlannedDose> {
    let mut v: Vec<PlannedDose> = catalog()
        .asilar
        .iter()
        .flat_map(|a| {
            a.dozlar.iter().map(move |d| PlannedDose {
                vaccine_code: a.kod.clone(),
                dose_label: d.etiket.clone(),
                due_date: add_months(birth, d.yas_ay),
            })
        })
        .collect();
    v.sort_by(|a, b| {
        a.due_date
            .cmp(&b.due_date)
            .then_with(|| a.vaccine_code.cmp(&b.vaccine_code))
    });
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn month_end_clamps() {
        assert_eq!(add_months(d(2023, 1, 31), 1), d(2023, 2, 28));
        assert_eq!(add_months(d(2024, 1, 31), 1), d(2024, 2, 29)); // artık yıl
        assert_eq!(add_months(d(2023, 8, 31), 4), d(2023, 12, 31));
        assert_eq!(add_months(d(2023, 10, 31), 4), d(2024, 2, 29));
        assert_eq!(add_months(d(2023, 5, 15), 0), d(2023, 5, 15));
    }

    #[test]
    fn age_in_months() {
        assert_eq!(age_months(d(2025, 3, 15), d(2026, 11, 20)), 20);
        assert_eq!(age_months(d(2025, 3, 15), d(2026, 11, 14)), 19);
        assert_eq!(age_months(d(2025, 1, 31), d(2025, 2, 28)), 1);
        assert_eq!(age_months(d(2026, 5, 1), d(2026, 5, 1)), 0);
    }

    #[test]
    fn thirteen_years() {
        assert_eq!(add_months(d(2020, 3, 10), 156), d(2033, 3, 10));
        assert_eq!(add_months(d(2016, 2, 29), 156), d(2029, 2, 28));
    }

    #[test]
    fn twenty_doses() {
        let doses = generate_doses(d(2025, 6, 15));
        assert_eq!(doses.len(), 20);
        assert_eq!(doses[0].vaccine_code, "HEPB");
        assert_eq!(doses[0].due_date, d(2025, 6, 15));
        let td = doses.iter().find(|x| x.vaccine_code == "TD").unwrap();
        assert_eq!(td.due_date, d(2038, 6, 15));
        let ek = doses
            .iter()
            .find(|x| x.vaccine_code == "KKK" && x.dose_label == "Ek doz")
            .unwrap();
        assert_eq!(ek.due_date, d(2026, 3, 15));
        // sıralı
        assert!(doses.windows(2).all(|w| w[0].due_date <= w[1].due_date));
    }

    #[test]
    fn catalog_integrity() {
        let c = catalog();
        assert_eq!(c.asilar.len(), 10);
        assert!(c.asilar.iter().all(|a| !a.dozlar.is_empty() && !a.kisa_ad.is_empty()));
        assert!(short_name("KKK").is_some());
    }
}
