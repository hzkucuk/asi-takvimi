//! WHO Çocuk Büyüme Standartları (0-60 ay): LMS yöntemiyle z-skoru ve persentil.
//! Veri: `data/who-buyume.json` (WHO "expanded tables" L, M, S değerlerinden; bkz. dosyadaki `kaynak`).
//! Ölçü birimleri: kilo kg, boy ve baş çevresi cm (veritabanında g / mm tutulur).
//!
//! Not: WHO kilo-yaş için ±3 SD ötesinde "kısıtlı z" önerir; burada klinik tanı değil bilgi amaçlı
//! düz LMS z-skoru kullanılır. Boy: 24 aydan küçüklerde yatarak boy, sonrasında ayakta boy tablosu
//! (WHO tablosunun gün satırları böyle ayrılır) kullanılır.

use crate::error::{AppError, AppResult};
use crate::store::{self, Growth};
use crate::validate as v;
use chrono::NaiveDate;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

const RAW: &str = include_str!("../data/who-buyume.json");
pub const MAX_MONTHS: usize = 60;
/// Ay başına gün (WHO ay tanımı: 365,25 / 12).
const DAYS_PER_MONTH: f64 = 30.4375;
/// Persentil eğrileri: P3, P15, P50, P85, P97 için standart normal z değerleri.
const CURVE_Z: [(u32, f64); 5] = [(3, -1.880_794), (15, -1.036_433), (50, 0.0), (85, 1.036_433), (97, 1.880_794)];

type Rows = Vec<[f64; 5]>; // [ay, gün, L, M, S]

#[derive(Deserialize)]
struct Table {
    olcu: std::collections::BTreeMap<String, std::collections::BTreeMap<String, Rows>>,
}

fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| serde_json::from_str(RAW).expect("gömülü WHO verisi geçersiz"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metric {
    Weight,
    Length,
    Head,
}

impl Metric {
    fn key(self) -> &'static str {
        match self {
            Metric::Weight => "kilo",
            Metric::Length => "boy",
            Metric::Head => "bas",
        }
    }
}

fn rows(metric: Metric, gender: &str) -> &'static Rows {
    &table().olcu[metric.key()][gender]
}

/// Yaşa (kesirli ay, 0..=60) göre L, M, S; aylık satırlar arasında doğrusal ara değer.
fn lms_at(metric: Metric, gender: &str, months: f64) -> Option<(f64, f64, f64)> {
    if !(0.0..=MAX_MONTHS as f64).contains(&months) {
        return None;
    }
    let r = rows(metric, gender);
    let lo = (months.floor() as usize).min(MAX_MONTHS - 1);
    let t = months - lo as f64;
    let (a, b) = (&r[lo], &r[lo + 1]);
    let mix = |i: usize| a[i] + (b[i] - a[i]) * t;
    Some((mix(2), mix(3), mix(4)))
}

/// z-skoru: ((x/M)^L - 1) / (L·S); L = 0 ise ln(x/M) / S.
pub fn z_score(x: f64, l: f64, m: f64, s: f64) -> f64 {
    if l.abs() < 1e-9 {
        (x / m).ln() / s
    } else {
        ((x / m).powf(l) - 1.0) / (l * s)
    }
}

/// Verilen z değerine karşılık gelen ölçüm (z_score'un tersi).
pub fn value_at_z(z: f64, l: f64, m: f64, s: f64) -> f64 {
    if l.abs() < 1e-9 {
        m * (s * z).exp()
    } else {
        m * (1.0 + l * s * z).powf(1.0 / l)
    }
}

/// Standart normal birikimli dağılım (Abramowitz-Stegun 26.2.17, hata < 7,5e-8), yüzde olarak 0-100.
pub fn percentile_from_z(z: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.231_641_9 * z.abs());
    let d = 0.398_942_280_4 * (-z * z / 2.0).exp();
    let p = d * t * (0.319_381_530 + t * (-0.356_563_782 + t * (1.781_477_937 + t * (-1.821_255_978 + t * 1.330_274_429))));
    let cdf = if z >= 0.0 { 1.0 - p } else { p };
    cdf * 100.0
}

/// Doğumdan `on` tarihine kesirli ay.
pub fn age_months_f(birth: NaiveDate, on: NaiveDate) -> f64 {
    (on - birth).num_days() as f64 / DAYS_PER_MONTH
}

fn norm_gender(g: &Option<String>) -> Option<&'static str> {
    match g.as_deref() {
        Some("k") => Some("k"),
        Some("e") => Some("e"),
        _ => None,
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct MeasureResult {
    /// Ölçüm (kg ya da cm).
    pub value: f64,
    pub z: f64,
    /// 0-100, bir ondalık.
    pub percentile: f64,
}

/// Bir ölçümün sonucu; yaş 0-60 ay dışındaysa `None`.
pub fn evaluate(metric: Metric, gender: &str, months: f64, value: f64) -> Option<MeasureResult> {
    let (l, m, s) = lms_at(metric, gender, months)?;
    let z = z_score(value, l, m, s);
    Some(MeasureResult { value, z: (z * 100.0).round() / 100.0, percentile: (percentile_from_z(z) * 10.0).round() / 10.0 })
}

#[derive(Debug, Clone, Serialize)]
pub struct GrowthPercentile {
    pub growth_id: i64,
    pub measured_on: String,
    pub age_months: f64,
    pub weight: Option<MeasureResult>,
    pub length: Option<MeasureResult>,
    pub head: Option<MeasureResult>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GrowthPercentiles {
    /// false ise `items` boştur ve `reason` nedenini açıklar (ör. cinsiyet girilmemiş).
    pub available: bool,
    pub reason: Option<String>,
    pub items: Vec<GrowthPercentile>,
}

fn no_gender() -> String {
    crate::i18n::t(crate::i18n::current(), "g.no_gender", &[])
}

pub fn percentiles_for(birth: NaiveDate, gender: &Option<String>, list: &[Growth]) -> AppResult<GrowthPercentiles> {
    let Some(g) = norm_gender(gender) else {
        return Ok(GrowthPercentiles { available: false, reason: Some(no_gender()), items: vec![] });
    };
    let mut items = vec![];
    for x in list {
        let on = v::parse_date(&x.measured_on, "Ölçüm tarihi")?;
        let months = age_months_f(birth, on);
        let ev = |metric, val: Option<i64>, div: f64| val.and_then(|n| evaluate(metric, g, months, n as f64 / div));
        items.push(GrowthPercentile {
            growth_id: x.id,
            measured_on: x.measured_on.clone(),
            age_months: (months * 10.0).round() / 10.0,
            weight: ev(Metric::Weight, x.weight_g, 1000.0),
            length: ev(Metric::Length, x.length_mm, 10.0),
            head: ev(Metric::Head, x.head_mm, 10.0),
        });
    }
    Ok(GrowthPercentiles { available: true, reason: None, items })
}

pub fn child_percentiles(conn: &Connection, child_id: i64) -> AppResult<GrowthPercentiles> {
    let child = store::get_child(conn, child_id)?;
    let birth = v::parse_date(&child.birth_date, "Doğum tarihi")?;
    percentiles_for(birth, &child.gender, &store::list_growth(conn, child_id)?)
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CurvePoint {
    pub month: u32,
    pub p3: f64,
    pub p15: f64,
    pub p50: f64,
    pub p85: f64,
    pub p97: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct GrowthCurves {
    pub available: bool,
    pub reason: Option<String>,
    /// Kilo (kg), boy (cm), baş çevresi (cm); 0-60 ay, aylık.
    pub weight: Vec<CurvePoint>,
    pub length: Vec<CurvePoint>,
    pub head: Vec<CurvePoint>,
}

fn curve(metric: Metric, gender: &str) -> Vec<CurvePoint> {
    rows(metric, gender)
        .iter()
        .map(|r| {
            let val = |i: usize| (value_at_z(CURVE_Z[i].1, r[2], r[3], r[4]) * 100.0).round() / 100.0;
            CurvePoint { month: r[0] as u32, p3: val(0), p15: val(1), p50: val(2), p85: val(3), p97: val(4) }
        })
        .collect()
}

pub fn curves_for(gender: &Option<String>) -> GrowthCurves {
    match norm_gender(gender) {
        None => GrowthCurves {
            available: false,
            reason: Some(no_gender()),
            weight: vec![],
            length: vec![],
            head: vec![],
        },
        Some(g) => GrowthCurves {
            available: true,
            reason: None,
            weight: curve(Metric::Weight, g),
            length: curve(Metric::Length, g),
            head: curve(Metric::Head, g),
        },
    }
}

pub fn child_curves(conn: &Connection, child_id: i64) -> AppResult<GrowthCurves> {
    let child = store::get_child(conn, child_id).map_err(|e| match e {
        AppError::NotFound => AppError::NotFound,
        o => o,
    })?;
    Ok(curves_for(&child.gender))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }
    fn g(id: i64, on: &str, w: Option<i64>, l: Option<i64>, h: Option<i64>) -> Growth {
        Growth { id, uid: String::new(), child_id: 1, measured_on: on.into(), weight_g: w, length_mm: l, head_mm: h, note: None, created_at: String::new(), updated_at: String::new() }
    }

    #[test]
    fn data_is_complete() {
        for m in [Metric::Weight, Metric::Length, Metric::Head] {
            for gd in ["k", "e"] {
                let r = rows(m, gd);
                assert_eq!(r.len(), 61);
                assert!(r.iter().enumerate().all(|(i, x)| x[0] as usize == i && x[3] > 0.0 && x[4] > 0.0));
            }
        }
        // WHO: erkek doğum kilosu M = 3,3464 kg; kız 3,2322 kg
        assert_eq!(rows(Metric::Weight, "e")[0][3], 3.3464);
        assert_eq!(rows(Metric::Weight, "k")[0][3], 3.2322);
    }

    #[test]
    fn median_is_p50() {
        let (l, m, s) = lms_at(Metric::Weight, "e", 0.0).unwrap();
        let r = evaluate(Metric::Weight, "e", 0.0, m).unwrap();
        assert_eq!((r.z, r.percentile), (0.0, 50.0));
        // M·(1 + L·S·z) ile geri dönüşüm
        let x = value_at_z(1.0, l, m, s);
        assert!((z_score(x, l, m, s) - 1.0).abs() < 1e-9);
        // L = 0 dalı
        assert!((z_score(value_at_z(-0.7, 0.0, 10.0, 0.1), 0.0, 10.0, 0.1) + 0.7).abs() < 1e-9);
    }

    #[test]
    fn normal_cdf_known_values() {
        assert!((percentile_from_z(0.0) - 50.0).abs() < 1e-6);
        assert!((percentile_from_z(1.0) - 84.134).abs() < 0.01);
        assert!((percentile_from_z(-1.880_794) - 3.0).abs() < 0.01);
        assert!((percentile_from_z(1.036_433) - 85.0).abs() < 0.01);
        assert!((percentile_from_z(-3.0) - 0.135).abs() < 0.01);
    }

    #[test]
    fn who_curve_values_match_published_tables() {
        // WHO yayınlanmış persentil tabloları: erkek 12. ay kilo P50 ~ 9,6 kg, P3 ~ 7,8 kg, P97 ~ 11,8 kg
        let c = curves_for(&Some("e".into()));
        assert!(c.available);
        let p = &c.weight[12];
        assert!((p.p50 - 9.6).abs() < 0.1, "{p:?}");
        assert!((p.p3 - 7.8).abs() < 0.1, "{p:?}");
        assert!((p.p97 - 11.8).abs() < 0.1, "{p:?}");
        // kız 24. ay boy P50 = 85,7 cm
        let c = curves_for(&Some("k".into()));
        assert!((c.length[24].p50 - 85.7).abs() < 0.05);
        assert_eq!(c.weight.len(), 61);
        assert!(c.head.iter().all(|p| p.p3 < p.p50 && p.p50 < p.p97));
    }

    #[test]
    fn percentiles_with_and_without_gender() {
        let list = vec![g(1, "2025-07-15", Some(9600), Some(740), Some(450)), g(2, "2031-01-01", Some(9600), None, None)];
        let none = percentiles_for(d(2025, 1, 15), &None, &list).unwrap();
        assert!(!none.available && none.items.is_empty() && none.reason.is_some());
        let r = percentiles_for(d(2025, 1, 15), &Some("e".into()), &list).unwrap();
        assert!(r.available);
        // 6 ay: 9,6 kg erkek P50'nin üstünde
        let w = r.items[0].weight.as_ref().unwrap();
        assert!(w.percentile > 90.0, "{w:?}");
        assert!(r.items[0].length.is_some() && r.items[0].head.is_some());
        // 60 ay dışı: sonuç yok ama kayıt dönüyor
        assert!(r.items[1].weight.is_none());
        // kırmızı bayrak: kız/erkek farklı sonuç verir
        let k = percentiles_for(d(2025, 1, 15), &Some("k".into()), &list).unwrap();
        assert_ne!(k.items[0].weight.as_ref().unwrap().z, w.z);
    }
}
