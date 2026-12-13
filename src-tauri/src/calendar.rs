//! Resmi aşı takvimi kataloğu ve tarih hesabı.
//! Veri: Sağlık Bakanlığı HSGM aşı kartı (1 Eylül 2026 itibarıyla), `data/tr-takvim-2026-09.json`.

use chrono::{Months, NaiveDate};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// Üretilen dozlara yazılan takvim sürümü (`doses.schedule_version`).
///
/// ".1": doğum kohortu kuralları (`dogum_en_erken`, `baslangic`, `yas_ust_ay`) eklendi; mevcut
/// çocuklar açılışta `reconcile_schedule` ile düzeltilir.
pub const SCHEDULE_VERSION: &str = "2026-09.1";
/// Özel (kullanıcı eklemeli) dozların aşı kodu.
pub const CUSTOM_CODE: &str = "OZEL";

const RAW: &str = include_str!("../data/tr-takvim-2026-09.json");

/// Varsayılan ülke (eski kayıtlar ve ülke seçilmemiş çocuklar).
pub const DEFAULT_COUNTRY: &str = "TR";

/// Diğer ülkelerin takvimleri (`data/ulkeler/*.json`). Aşı kodları ülke önekli ve tekildir
/// (ör. `DE_MMR`), böylece birleşik katalogda kodla arama değişmeden çalışır.
const COUNTRY_RAW: &[&str] = &[
    // ULKELER-BASLA (betikle güncellenir)
    include_str!("../data/ulkeler/ae.json"),
    include_str!("../data/ulkeler/at.json"),
    include_str!("../data/ulkeler/au.json"),
    include_str!("../data/ulkeler/az.json"),
    include_str!("../data/ulkeler/be.json"),
    include_str!("../data/ulkeler/ca.json"),
    include_str!("../data/ulkeler/ch.json"),
    include_str!("../data/ulkeler/de.json"),
    include_str!("../data/ulkeler/dk.json"),
    include_str!("../data/ulkeler/eg.json"),
    include_str!("../data/ulkeler/es.json"),
    include_str!("../data/ulkeler/fr.json"),
    include_str!("../data/ulkeler/gb.json"),
    include_str!("../data/ulkeler/iq.json"),
    include_str!("../data/ulkeler/it.json"),
    include_str!("../data/ulkeler/jo.json"),
    include_str!("../data/ulkeler/kw.json"),
    include_str!("../data/ulkeler/kz.json"),
    include_str!("../data/ulkeler/nl.json"),
    include_str!("../data/ulkeler/no.json"),
    include_str!("../data/ulkeler/qa.json"),
    include_str!("../data/ulkeler/sa.json"),
    include_str!("../data/ulkeler/se.json"),
    include_str!("../data/ulkeler/us.json"),
    include_str!("../data/ulkeler/uz.json"),
    include_str!("../data/ulkeler/who.json"),
    // ULKELER-BITIR
];

fn default_country() -> String {
    DEFAULT_COUNTRY.to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoseDef {
    pub doz: i64,
    pub etiket: String,
    /// Doğumdan itibaren takvim ayı (0 = doğumda, 156 = 13 yaş).
    pub yas_ay: u32,
    pub yas_metin: String,
    /// Önceki dozdan en az kaç gün sonra yapılabilir (telafi/geç doz kuralı). İlk dozlarda yok.
    /// Kaynak: CDC "Catch-up immunization schedule" (bkz. JSON `min_ara_kaynak`).
    #[serde(default)]
    pub min_ara_gun: Option<u32>,
    #[serde(default)]
    pub min_ara_not: Option<String>,
    /// Aralığın ölçüleceği önceki doz (başka aşıdan olabilir); yoksa aynı aşının bir önceki dozu.
    #[serde(default)]
    pub onceki: Option<DoseRef>,
    /// "YYYY-AA-GG": doz yalnızca bu tarihte ya da sonrasında doğan çocuklar için üretilir.
    #[serde(default)]
    pub dogum_en_erken: Option<String>,
    /// "YYYY-AA-GG": programın başlangıç tarihi; vade `max(doğum + yas_ay, baslangic)` olur.
    #[serde(default)]
    pub baslangic: Option<String>,
    /// `baslangic` tarihinde çocuk bu aydan büyük/eşitse (doğum + yas_ust_ay <= baslangic) doz üretilmez.
    #[serde(default)]
    pub yas_ust_ay: Option<u32>,
    #[serde(default)]
    pub kaynak_not: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DoseRef {
    pub kod: String,
    pub etiket: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VaccineText {
    pub ad: String,
    pub kisa_ad: String,
    pub tam_ad: String,
    pub aciklama: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vaccine {
    /// Takvimin ülkesi (ISO 3166-1 alfa-2, büyük harf; DSÖ için "WHO").
    #[serde(default = "default_country")]
    pub ulke: String,
    pub kod: String,
    pub ad: String,
    pub kisa_ad: String,
    pub tam_ad: String,
    /// Aşının koruduğu hastalıklar (ör. "difteri", "polio", "hepb"); ülke takvimlerini Türkiye'ninkiyle
    /// karşılaştırmak için. Karma aşılarda birden çok.
    #[serde(default)]
    pub hastaliklar: Vec<String>,
    pub aciklama: String,
    pub dozlar: Vec<DoseDef>,
    /// Ülke takvimlerinde metinlerin çevirisi ("en", "ar"); Türkiye kataloğunun çevirisi ön yüzdedir.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ceviri: Option<std::collections::BTreeMap<String, VaccineText>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Suggestion {
    #[serde(default = "default_country")]
    pub ulke: String,
    pub ad: String,
    pub not: String,
}

/// Bir ülkenin takvim bilgisi (seçim listesi ve kaynak satırı).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Country {
    pub ulke: String,
    /// "tr", "en", "ar" adları.
    pub ulke_ad: std::collections::BTreeMap<String, String>,
    pub bolge: String,
    pub surum: String,
    pub kaynak_ozet: String,
    pub kaynak_url: String,
    /// Kaynak satırının üstünde gösterilecek kısa not ("tr", "en", "ar"); ör. takvim değişikliğinin durumu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duyuru: Option<std::collections::BTreeMap<String, String>>,
}

/// Bir ülke dosyasının biçimi (TR kataloğu + ülke alanları).
#[derive(Debug, Clone, Deserialize)]
struct CountryFile {
    ulke: String,
    ulke_ad: std::collections::BTreeMap<String, String>,
    bolge: String,
    surum: String,
    kaynak_ozet: String,
    kaynak_url: String,
    #[serde(default)]
    duyuru: Option<std::collections::BTreeMap<String, String>>,
    asilar: Vec<Vaccine>,
    #[serde(default)]
    ozel_oneriler: Vec<Suggestion>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalog {
    pub surum: String,
    pub kaynak_ozet: String,
    pub kaynak_url: String,
    #[serde(default)]
    pub min_ara_kaynak: String,
    pub asilar: Vec<Vaccine>,
    pub ozel_oneriler: Vec<Suggestion>,
    /// Seçilebilir ülkeler; ilki Türkiye. `surum`/`kaynak_*` alanları Türkiye kataloğunundur.
    #[serde(default)]
    pub ulkeler: Vec<Country>,
}

impl Catalog {
    /// Ülkenin aşıları (birleşik katalogdan süzülür).
    pub fn of<'a>(&'a self, country: &'a str) -> impl Iterator<Item = &'a Vaccine> + 'a {
        self.asilar.iter().filter(move |a| a.ulke == country)
    }
    pub fn country(&self, code: &str) -> Option<&Country> {
        self.ulkeler.iter().find(|c| c.ulke == code)
    }
}

/// Türkiye kataloğu + ülke dosyaları tek katalogda. Ülke kodu ve aşı kodları tekil olmalı.
pub fn build_catalog(tr: &str, countries: &[&str]) -> Result<Catalog, String> {
    let mut cat: Catalog = serde_json::from_str(tr).map_err(|e| format!("TR: {e}"))?;
    let mut tr_name = std::collections::BTreeMap::new();
    for (k, v) in [("tr", "Türkiye"), ("en", "Türkiye"), ("ar", "تركيا")] {
        tr_name.insert(k.to_string(), v.to_string());
    }
    cat.ulkeler = vec![Country {
        ulke: DEFAULT_COUNTRY.into(),
        ulke_ad: tr_name,
        bolge: "turkiye".into(),
        surum: cat.surum.clone(),
        kaynak_ozet: cat.kaynak_ozet.clone(),
        kaynak_url: cat.kaynak_url.clone(),
        duyuru: None,
    }];
    for raw in countries {
        let f: CountryFile = serde_json::from_str(raw).map_err(|e| format!("ülke dosyası: {e}"))?;
        if cat.ulkeler.iter().any(|c| c.ulke == f.ulke) {
            return Err(format!("{}: ülke iki kez", f.ulke));
        }
        for mut a in f.asilar {
            if !a.kod.starts_with(&format!("{}_", f.ulke)) {
                return Err(format!("{}: kod öneksiz", a.kod));
            }
            if cat.asilar.iter().any(|x| x.kod == a.kod) {
                return Err(format!("{}: kod iki kez", a.kod));
            }
            a.ulke = f.ulke.clone();
            cat.asilar.push(a);
        }
        for mut s in f.ozel_oneriler {
            s.ulke = f.ulke.clone();
            cat.ozel_oneriler.push(s);
        }
        cat.ulkeler.push(Country {
            ulke: f.ulke, ulke_ad: f.ulke_ad, bolge: f.bolge, surum: f.surum, kaynak_ozet: f.kaynak_ozet, kaynak_url: f.kaynak_url,
            duyuru: f.duyuru,
        });
    }
    Ok(cat)
}

pub fn catalog() -> &'static Catalog {
    static CAT: OnceLock<Catalog> = OnceLock::new();
    // Gömülü veri derleme zamanında sabit; testlerde doğrulanır.
    CAT.get_or_init(|| build_catalog(RAW, COUNTRY_RAW).expect("gömülü takvim verisi geçersiz"))
}

/// Geçerli ülke kodu mu (katalogda takvimi var mı)?
pub fn is_country(code: &str) -> bool {
    catalog().country(code).is_some()
}

fn parse_iso(s: &Option<String>) -> Option<NaiveDate> {
    s.as_deref().and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
}

/// Dozun temel vadesi: `max(doğum + yas_ay, baslangic)`.
pub fn baseline_due(def: &DoseDef, birth: NaiveDate) -> NaiveDate {
    let b = add_months(birth, def.yas_ay);
    match parse_iso(&def.baslangic) {
        Some(s) => b.max(s),
        None => b,
    }
}

/// Çocuk bu doz için uygun mu? Değilse Türkçe neden (`uygun_degil`).
pub fn eligibility(def: &DoseDef, birth: NaiveDate) -> Result<(), String> {
    let tr = |d: NaiveDate| d.format("%d.%m.%Y").to_string();
    if let Some(min) = parse_iso(&def.dogum_en_erken) {
        if birth < min {
            return Err(format!("Bu doz yalnızca {} ve sonrasında doğan çocuklara uygulanır.", tr(min)));
        }
    }
    if let (Some(n), Some(start)) = (def.yas_ust_ay, parse_iso(&def.baslangic)) {
        if add_months(birth, n) <= start {
            return Err(format!("Bu doz, programın başladığı {} tarihinde {n} aydan küçük olan çocuklara uygulanır.", tr(start)));
        }
    }
    Ok(())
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

/// Türkiye takvimine göre dozlar (`generate_doses_for` ile aynı, ülke TR).
#[cfg(test)]
pub fn generate_doses(birth: NaiveDate) -> Vec<PlannedDose> {
    generate_doses_for(DEFAULT_COUNTRY, birth)
}

/// Bir çocuk için ülkesinin takvimindeki uygun dozları (kohort kuralı dışında kalanlar üretilmez) vade tarihine göre sıralı üretir.
pub fn generate_doses_for(country: &str, birth: NaiveDate) -> Vec<PlannedDose> {
    let mut v: Vec<PlannedDose> = catalog()
        .of(country)
        .flat_map(|a| {
            a.dozlar.iter().filter(move |d| eligibility(d, birth).is_ok()).map(move |d| PlannedDose {
                vaccine_code: a.kod.clone(),
                dose_label: d.etiket.clone(),
                due_date: baseline_due(d, birth),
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

// ---------- Telafi (geç doz) zinciri ----------

/// Zincir hesabının girdisi: bir çocuğun katalog (özel olmayan) dozu.
#[derive(Debug, Clone)]
pub struct ChainDose {
    pub id: i64,
    pub vaccine_code: String,
    pub dose_label: String,
    /// Veritabanındaki mevcut vade.
    pub due: NaiveDate,
    pub status: String,
    pub done_date: Option<NaiveDate>,
}

/// Yapılmamış (planned/postponed) bir doz için hesaplanan vade.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainResult {
    pub id: i64,
    /// Yeni vade: `max(doğum + yas_ay, önceki doz tarihi + min_ara_gun)`.
    pub due: NaiveDate,
    /// Kullanıcının ertelemesi hariç telafi vadesi: `max(taban, önceki + min_ara_gun)`.
    pub catchup: NaiveDate,
    /// Yalnızca `doğum + yas_ay`.
    pub baseline: NaiveDate,
}

/// Dozları telafi kuralıyla zincirler (güncel katalog).
/// - `done`: önceki doz tarihi = yapılma tarihi (vade değişmez).
/// - `planned`: vade sıfırdan hesaplanır (önceki doz geri alındıysa eski vadeye döner).
/// - `postponed`: kullanıcının seçtiği vade korunur, yalnızca daha geç olması gerekiyorsa ileri itilir.
/// - `skipped`: zincirde yok sayılır (önceki referans tarih korunur).
///
/// "Önceki doz": katalogda `onceki` verilmişse o doz (başka aşıdan olabilir, ör. ALTILI Rapel ->
/// DaBT-İPA Rapel); yoksa aynı aşının doz numarasına göre bir önceki, atlananlar geçilerek.
/// Önceki doz yapılmamışsa onun (hesaplanan) vadesi referans alınır; böylece zincir ilerler.
pub fn catchup_chain(birth: NaiveDate, doses: &[ChainDose]) -> Vec<ChainResult> {
    catchup_chain_in(catalog(), birth, doses)
}

pub fn catchup_chain_in(cat: &Catalog, birth: NaiveDate, doses: &[ChainDose]) -> Vec<ChainResult> {
    use std::collections::HashMap;
    struct Ctx<'a> {
        cat: &'a Catalog,
        birth: NaiveDate,
        doses: &'a [ChainDose],
        /// (kod, etiket) -> sonraki doz için referans tarih (None: atlandı/yok/döngü)
        memo: HashMap<(String, String), Option<NaiveDate>>,
        out: Vec<ChainResult>,
    }
    fn resolve(cx: &mut Ctx, code: &str, label: &str) -> Option<NaiveDate> {
        let key = (code.to_string(), label.to_string());
        if let Some(v) = cx.memo.get(&key) {
            return *v;
        }
        cx.memo.insert(key.clone(), None); // döngü koruması
        let cat = cx.cat;
        let doses = cx.doses;
        let vac = cat.asilar.iter().find(|a| a.kod == code)?;
        let def = vac.dozlar.iter().find(|d| d.etiket == label)?;
        let d = doses.iter().find(|d| d.vaccine_code == code && d.dose_label == label)?;
        let r = match d.status.as_str() {
            "done" => Some(d.done_date.unwrap_or(d.due)),
            "skipped" => None,
            st => {
                let prev = prev_ref(cx, vac, def);
                let baseline = baseline_due(def, cx.birth);
                let mut due = baseline;
                if let (Some(p), Some(min)) = (prev, def.min_ara_gun) {
                    due = due.max(p + chrono::Duration::days(min as i64));
                }
                let catchup = due;
                if st == "postponed" {
                    due = due.max(d.due);
                }
                cx.out.push(ChainResult { id: d.id, due, catchup, baseline });
                Some(due)
            }
        };
        cx.memo.insert(key, r);
        r
    }
    fn prev_ref(cx: &mut Ctx, vac: &Vaccine, def: &DoseDef) -> Option<NaiveDate> {
        if let Some(o) = &def.onceki {
            return resolve(cx, &o.kod, &o.etiket);
        }
        let mut defs: Vec<&DoseDef> = vac.dozlar.iter().collect();
        defs.sort_by_key(|d| d.doz);
        let idx = defs.iter().position(|d| d.etiket == def.etiket)?;
        for earlier in defs[..idx].iter().rev() {
            if cx.doses.iter().any(|d| d.vaccine_code == vac.kod && d.dose_label == earlier.etiket) {
                if let Some(r) = resolve(cx, &vac.kod, &earlier.etiket) {
                    return Some(r);
                }
            }
        }
        None
    }
    let mut cx = Ctx { cat, birth, doses, memo: HashMap::new(), out: vec![] };
    for vac in &cat.asilar {
        for def in &vac.dozlar {
            resolve(&mut cx, &vac.kod, &def.etiket);
        }
    }
    cx.out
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
        assert_eq!(c.of("TR").count(), 10);
        assert!(c.asilar.iter().all(|a| !a.dozlar.is_empty() && !a.kisa_ad.is_empty()));
        // Türkiye'yle karşılaştırma için her aşının hastalıkları bilinen listeden (ön yüzde disease.* çevirisi var)
        const HASTALIK: &[&str] = &[
            "verem", "hepb", "hepa", "difteri", "tetanos", "bogmaca", "polio", "hib", "pnomokok", "rota",
            "kizamik", "kizamikcik", "kabakulak", "sucicegi", "menacwy", "menb", "menc", "menac", "hpv",
        ];
        for a in &c.asilar {
            assert!(!a.hastaliklar.is_empty(), "{} hastalık listesi boş", a.kod);
            assert!(a.hastaliklar.iter().all(|h| HASTALIK.contains(&h.as_str())), "{} bilinmeyen hastalık", a.kod);
        }
        assert!(short_name("KKK").is_some());
        // her aşının ilk dozunda aralık yok; sonrakilerde var ve makul (4 hafta - 6 ay)
        for a in c.of("TR") {
            let mut ds: Vec<&DoseDef> = a.dozlar.iter().collect();
            ds.sort_by_key(|d| d.doz);
            assert!(ds[0].min_ara_gun.is_none() == ds[0].onceki.is_none(), "{}", a.kod);
            for d in &ds[1..] {
                let m = d.min_ara_gun.unwrap_or_else(|| panic!("{} {}", a.kod, d.etiket));
                assert!((28..=180).contains(&m));
            }
            for d in ds.iter().filter(|d| d.onceki.is_some()) {
                let o = d.onceki.as_ref().unwrap();
                assert!(c.asilar.iter().any(|v| v.kod == o.kod && v.dozlar.iter().any(|x| x.etiket == o.etiket)));
                assert!(d.min_ara_gun.is_some());
            }
        }
        assert!(!c.min_ara_kaynak.is_empty());
    }

    /// Ülke takvimleri: biçim, çeviri, yaş/etiket metinleri (ön yüz bunları çevirir), bağlantılar.
    #[test]
    fn country_catalogs_integrity() {
        let c = catalog();
        assert_eq!(c.ulkeler[0].ulke, "TR");
        for u in &c.ulkeler {
            if let Some(d) = &u.duyuru {
                assert!(["tr", "en", "ar"].iter().all(|l| d.get(*l).is_some_and(|x| !x.trim().is_empty())), "{} duyuru", u.ulke);
            }
        }
        let label_ok = |l: &str| {
            l == "Rapel" || l == "Tek doz" || l == "Ek doz" || l == "Doğum dozu"
                || l.strip_suffix(". doz").is_some_and(|n| n.parse::<u32>().is_ok())
                || l.strip_prefix("Rapel ").is_some_and(|n| n.parse::<u32>().is_ok())
        };
        let period_ok = |p: &str| {
            p == "Doğumda"
                || p.strip_suffix(". ay").is_some_and(|n| n.parse::<u32>().is_ok())
                || p.strip_suffix(". ay sonu").is_some_and(|n| n.parse::<u32>().is_ok())
                || p.strip_suffix(". hafta").is_some_and(|n| n.parse::<u32>().is_ok())
                || p.strip_suffix(". gün").is_some_and(|n| n.parse::<u32>().is_ok())
                || p.strip_suffix(" yaş").is_some_and(|n| n.replacen(",5", "", 1).parse::<u32>().is_ok())
                || p.strip_suffix(" ay").and_then(|x| x.split_once(" yaş + ")).is_some_and(|(y, m)| y.parse::<u32>().is_ok() && m.parse::<u32>().is_ok())
        };
        for k in c.ulkeler.iter().skip(1) {
            assert!(k.kaynak_url.starts_with("https://"), "{}", k.ulke);
            for l in ["tr", "en", "ar"] {
                assert!(k.ulke_ad.get(l).is_some_and(|s| !s.is_empty()), "{} ad {l}", k.ulke);
            }
            let list: Vec<&Vaccine> = c.of(&k.ulke).collect();
            assert!(!list.is_empty(), "{}", k.ulke);
            for a in &list {
                let tr = a.ceviri.as_ref().unwrap_or_else(|| panic!("{} çeviri yok", a.kod));
                for l in ["en", "ar"] {
                    let t = tr.get(l).unwrap_or_else(|| panic!("{} {l}", a.kod));
                    assert!(!t.ad.is_empty() && !t.kisa_ad.is_empty() && !t.aciklama.is_empty(), "{} {l}", a.kod);
                }
                let mut seen = std::collections::HashSet::new();
                for d in &a.dozlar {
                    assert!(seen.insert(&d.etiket), "{} {} iki kez", a.kod, d.etiket);
                    assert!(label_ok(&d.etiket), "{} etiket {:?}", a.kod, d.etiket);
                    assert!(period_ok(&d.yas_metin), "{} yaş metni {:?}", a.kod, d.yas_metin);
                    assert!(d.yas_ay <= 216, "{} {}", a.kod, d.etiket);
                    if let Some(m) = d.min_ara_gun {
                        assert!((7..=3650).contains(&m), "{} {} aralık {m}", a.kod, d.etiket);
                    }
                    if let Some(o) = &d.onceki {
                        assert!(c.asilar.iter().any(|v| v.kod == o.kod && v.ulke == k.ulke && v.dozlar.iter().any(|x| x.etiket == o.etiket)), "{} önceki {:?}", a.kod, o);
                    }
                }
            }
            let birth = d(2026, 1, 10);
            let g = generate_doses_for(&k.ulke, birth);
            assert!(!g.is_empty(), "{}", k.ulke);
            assert!(g.iter().all(|x| x.vaccine_code.starts_with(&format!("{}_", k.ulke))));
            // zincir hesabı ülke takviminde de çalışır (döngü, eksik referans yok)
            let doses: Vec<ChainDose> = g.iter().enumerate().map(|(i, p)| cd(i as i64 + 1, &p.vaccine_code, &p.dose_label, p.due_date, "planned", None)).collect();
            let r = catchup_chain(birth, &doses);
            assert_eq!(r.len(), doses.len(), "{}", k.ulke);
        }
    }

    fn cd(id: i64, code: &str, label: &str, due: NaiveDate, status: &str, done: Option<NaiveDate>) -> ChainDose {
        ChainDose { id, vaccine_code: code.into(), dose_label: label.into(), due, status: status.into(), done_date: done }
    }
    fn all_planned(birth: NaiveDate) -> Vec<ChainDose> {
        generate_doses(birth)
            .into_iter()
            .enumerate()
            .map(|(i, p)| cd(i as i64 + 1, &p.vaccine_code, &p.dose_label, p.due_date, "planned", None))
            .collect()
    }
    fn due_of(r: &[ChainResult], doses: &[ChainDose], code: &str, label: &str) -> NaiveDate {
        let id = doses.iter().find(|x| x.vaccine_code == code && x.dose_label == label).unwrap().id;
        r.iter().find(|x| x.id == id).unwrap().due
    }

    #[test]
    fn chain_without_late_doses_keeps_baseline() {
        let birth = d(2025, 6, 15);
        let doses = all_planned(birth);
        let r = catchup_chain(birth, &doses);
        assert_eq!(r.len(), 20);
        assert!(r.iter().all(|x| x.due == x.baseline), "{:?}", r.iter().filter(|x| x.due != x.baseline).collect::<Vec<_>>());
        for x in &r {
            assert_eq!(x.due, doses.iter().find(|d| d.id == x.id).unwrap().due);
        }
    }

    #[test]
    fn on_time_six_month_gap_is_never_shifted() {
        // Takvimde 6 ay 181-184 gündür; 180 gün kuralı zamanında yapılan dozu kaydırmamalı.
        for (y, m, day) in [(2024, 1, 31), (2025, 2, 28), (2024, 8, 31), (2023, 3, 1), (2025, 12, 31), (2024, 2, 29)] {
            let birth = d(y, m, day);
            let mut doses = all_planned(birth);
            for x in doses.iter_mut() {
                if matches!((x.vaccine_code.as_str(), x.dose_label.as_str()), ("HEPA", "1. doz") | ("ALTILI", "3. doz")) {
                    x.status = "done".into();
                    x.done_date = Some(x.due);
                }
            }
            for r in catchup_chain(birth, &doses) {
                assert_eq!(r.due, r.baseline, "{birth}");
            }
        }
    }

    #[test]
    fn late_dose_shifts_next_only_when_needed() {
        let birth = d(2025, 1, 10);
        let mut doses = all_planned(birth);
        // Altılı 1. doz zamanında değil, 4. ayda yapıldı: 2. doz = 4. ay (10 May) taban,
        // ama 1. doz + 28 gün = 7 Mayıs + ... hesapla: 1. doz 2025-05-01 -> 29 May > 10 May
        for x in doses.iter_mut().filter(|x| x.vaccine_code == "ALTILI" && x.dose_label == "1. doz") {
            x.status = "done".into();
            x.done_date = Some(d(2025, 5, 1));
        }
        let r = catchup_chain(birth, &doses);
        assert_eq!(due_of(&r, &doses, "ALTILI", "2. doz"), d(2025, 5, 29));
        // zincir: 3. doz = max(6. ay = 10 Tem, 29 May + 28 = 26 Haz) = taban (kayma yok)
        assert_eq!(due_of(&r, &doses, "ALTILI", "3. doz"), d(2025, 7, 10));
        // diğer aşılar etkilenmez
        assert_eq!(due_of(&r, &doses, "KPA", "2. doz"), d(2025, 5, 10));
    }

    #[test]
    fn chain_of_three_doses_propagates() {
        let birth = d(2025, 1, 31);
        let mut doses = all_planned(birth);
        // 1. doz çok geç: 2025-08-15 (taban 2025-03-31). 2. doz = 12 Eyl, 3. doz = 10 Eki, Rapel = 10 Nis 2026 (183 gün) ya da taban.
        for x in doses.iter_mut().filter(|x| x.vaccine_code == "ALTILI" && x.dose_label == "1. doz") {
            x.status = "done".into();
            x.done_date = Some(d(2025, 8, 15));
        }
        let r = catchup_chain(birth, &doses);
        assert_eq!(due_of(&r, &doses, "ALTILI", "2. doz"), d(2025, 9, 12));
        assert_eq!(due_of(&r, &doses, "ALTILI", "3. doz"), d(2025, 10, 10));
        // Rapel: max(18. ay = 31 Tem 2026, 10 Eki 2025 + 180 gün = 8 Nis 2026) = taban
        assert_eq!(due_of(&r, &doses, "ALTILI", "Rapel"), d(2026, 7, 31));
        // 2. doz yapıldı ve çok geç; 3. ve Rapel kayar
        for x in doses.iter_mut().filter(|x| x.vaccine_code == "ALTILI" && x.dose_label == "2. doz") {
            x.status = "done".into();
            x.done_date = Some(d(2026, 1, 20));
        }
        let r = catchup_chain(birth, &doses);
        assert_eq!(due_of(&r, &doses, "ALTILI", "3. doz"), d(2026, 2, 17));
        // Rapel: 17 Şub 2026 + 180 = 16 Ağu 2026 > taban 31 Tem 2026
        assert_eq!(due_of(&r, &doses, "ALTILI", "Rapel"), d(2026, 8, 16));
    }

    #[test]
    fn month_end_edges() {
        // Doğum 31 Ağustos: HepA 1. doz 18. ay = 28 Şubat 2027 (ay sonuna sıkışır).
        let birth = d(2025, 8, 31);
        let mut doses = all_planned(birth);
        for x in doses.iter_mut().filter(|x| x.vaccine_code == "HEPA" && x.dose_label == "1. doz") {
            x.status = "done".into();
            x.done_date = Some(d(2027, 2, 28));
        }
        let r = catchup_chain(birth, &doses);
        // 24. ay = 31 Ağu 2027; 28 Şub 2027 + 180 gün = 27 Ağu 2027 -> taban kazanır
        assert_eq!(due_of(&r, &doses, "HEPA", "2. doz"), d(2027, 8, 31));
        // 4 Mart 2027 + 180 gün = 31 Ağustos: eşitlik, kayma yok
        for x in doses.iter_mut().filter(|x| x.vaccine_code == "HEPA" && x.dose_label == "1. doz") {
            x.done_date = Some(d(2027, 3, 4));
        }
        let r = catchup_chain(birth, &doses);
        assert_eq!(due_of(&r, &doses, "HEPA", "2. doz"), d(2027, 8, 31));
        // 5 Mart + 180 = 1 Eylül 2027 > taban
        for x in doses.iter_mut().filter(|x| x.vaccine_code == "HEPA" && x.dose_label == "1. doz") {
            x.done_date = Some(d(2027, 3, 5));
        }
        let r = catchup_chain(birth, &doses);
        assert_eq!(due_of(&r, &doses, "HEPA", "2. doz"), d(2027, 9, 1));
        // artık yıl: doğum 29 Şubat 2024; Suçiçeği 2. doz taban 29 Şub 2028; 1. doz 12. ay = 28 Şub 2025
        let birth = d(2024, 2, 29);
        let mut doses = all_planned(birth);
        for x in doses.iter_mut().filter(|x| x.vaccine_code == "SUCICEGI" && x.dose_label == "1. doz") {
            x.status = "done".into();
            x.done_date = Some(d(2027, 12, 31));
        }
        let r = catchup_chain(birth, &doses);
        // 31 Ara 2027 + 92 gün = 1 Nis 2028 > 29 Şub 2028
        assert_eq!(due_of(&r, &doses, "SUCICEGI", "2. doz"), d(2028, 4, 1));
    }

    #[test]
    fn cross_code_link_altili_rapel_to_dabtipa() {
        let birth = d(2025, 1, 10);
        let mut doses = all_planned(birth);
        // zamanında: DaBT-İPA taban (48. ay = 10 Oca 2029), kayma yok
        let r = catchup_chain(birth, &doses);
        assert_eq!(due_of(&r, &doses, "DABTIPA", "Rapel"), d(2029, 1, 10));
        // ALTILI Rapel çok geç yapıldı (1 Oca 2029): +180 gün = 30 Haz 2029
        for x in doses.iter_mut().filter(|x| x.vaccine_code == "ALTILI" && x.dose_label == "Rapel") {
            x.status = "done".into();
            x.done_date = Some(d(2029, 1, 1));
        }
        let r = catchup_chain(birth, &doses);
        assert_eq!(due_of(&r, &doses, "DABTIPA", "Rapel"), d(2029, 6, 30));
        // ALTILI Rapel atlandı: bağ yok, taban
        for x in doses.iter_mut().filter(|x| x.vaccine_code == "ALTILI" && x.dose_label == "Rapel") {
            x.status = "skipped".into();
            x.done_date = None;
        }
        let r = catchup_chain(birth, &doses);
        assert_eq!(due_of(&r, &doses, "DABTIPA", "Rapel"), d(2029, 1, 10));
        // zincir: ALTILI 3. doz çok geç -> Rapel kayar -> DaBT-İPA kayar (planlı referans)
        for x in doses.iter_mut().filter(|x| x.vaccine_code == "ALTILI" && x.dose_label == "Rapel") {
            x.status = "planned".into();
        }
        for x in doses.iter_mut().filter(|x| x.vaccine_code == "ALTILI" && x.dose_label == "3. doz") {
            x.status = "done".into();
            x.done_date = Some(d(2028, 6, 1)); // 3 yaş 5 ay
        }
        let r = catchup_chain(birth, &doses);
        // Rapel = 1 Haz 2028 + 180 = 28 Kas 2028; DaBT-İPA = 28 Kas 2028 + 180 = 27 May 2029
        assert_eq!(due_of(&r, &doses, "ALTILI", "Rapel"), d(2028, 11, 28));
        assert_eq!(due_of(&r, &doses, "DABTIPA", "Rapel"), d(2029, 5, 27));
        // başka aşıya bağlı ama eksik doz satırı: çökmez, taban
        let only: Vec<ChainDose> = doses.iter().filter(|x| x.vaccine_code == "DABTIPA").cloned().collect();
        assert_eq!(catchup_chain(birth, &only)[0].due, d(2029, 1, 10));
    }

    #[test]
    fn revert_and_other_statuses() {
        let birth = d(2025, 1, 10);
        let mut doses = all_planned(birth);
        // KKK: Ek doz (doz 0) geç yapıldı -> 1. doz kayar
        for x in doses.iter_mut().filter(|x| x.vaccine_code == "KKK" && x.dose_label == "Ek doz") {
            x.status = "done".into();
            x.done_date = Some(d(2026, 1, 20)); // taban 12. ay = 10 Oca 2026
        }
        let r = catchup_chain(birth, &doses);
        assert_eq!(due_of(&r, &doses, "KKK", "1. doz"), d(2026, 2, 17));
        // 2. doz taban 48. ay (10 Oca 2029) etkilenmez
        assert_eq!(due_of(&r, &doses, "KKK", "2. doz"), d(2029, 1, 10));
        // geri alındı (planned): taban
        for x in doses.iter_mut().filter(|x| x.vaccine_code == "KKK" && x.dose_label == "Ek doz") {
            x.status = "planned".into();
            x.done_date = None;
        }
        let r = catchup_chain(birth, &doses);
        assert_eq!(due_of(&r, &doses, "KKK", "1. doz"), d(2026, 1, 10));
        // atlandı: zincirde yok sayılır, sonraki taban kalır
        for x in doses.iter_mut().filter(|x| x.vaccine_code == "KKK" && x.dose_label == "Ek doz") {
            x.status = "skipped".into();
        }
        let r = catchup_chain(birth, &doses);
        assert!(!r.iter().any(|x| x.id == doses.iter().find(|d| d.dose_label == "Ek doz").unwrap().id));
        assert_eq!(due_of(&r, &doses, "KKK", "1. doz"), d(2026, 1, 10));
        // ertelenen: kullanıcının daha geç tarihi korunur, daha erken olamaz
        for x in doses.iter_mut().filter(|x| x.vaccine_code == "KKK" && x.dose_label == "1. doz") {
            x.status = "postponed".into();
            x.due = d(2026, 3, 1);
        }
        let r = catchup_chain(birth, &doses);
        assert_eq!(due_of(&r, &doses, "KKK", "1. doz"), d(2026, 3, 1));
    }
}
