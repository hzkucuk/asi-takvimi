//! Çocuk aşı raporu metni (saf fonksiyon). WhatsApp biçimlendirmesiyle uyumludur (`*kalın*`).
//! Kullanıcı metinleri biçim karakterlerinden arındırılır; uzun alanlar kırpılır.

use crate::calendar;
use crate::i18n::{self, Lang};
use crate::store::{Child, Contact, Dose};
use chrono::NaiveDate;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct ReportOptions {
    pub include_planned: bool,
    pub include_details: bool,
}

const PLACE_CLIP: usize = 40;
const LOT_CLIP: usize = 30;
const NOTE_CLIP: usize = 100;
const NAME_CLIP: usize = 60;

#[cfg(test)]
pub const DISCLAIMER: &str =
    "Ebeveyn tarafından girilen bilgilerdir, resmi belge değildir. Resmi kayıt: e-Nabız / aile hekimi.";

/// WhatsApp biçim karakterlerini (`*`, `_`, `~`, `` ` ``) kaldırır, satır sonu/kontrol karakterlerini
/// boşluğa çevirir, ardışık boşlukları teke indirir ve en fazla `max` karaktere kırpar (sonuna "…").
pub fn sanitize(s: &str, max: usize) -> String {
    let mut out = String::new();
    let mut last_space = true;
    for c in s.chars() {
        let c = match c {
            '*' | '_' | '~' | '`' => continue,
            c if c.is_control() || c.is_whitespace() => ' ',
            c => c,
        };
        if c == ' ' {
            if last_space {
                continue;
            }
            last_space = true;
        } else {
            last_space = false;
        }
        out.push(c);
    }
    let out = out.trim();
    if out.chars().count() > max {
        let mut t: String = out.chars().take(max.saturating_sub(1)).collect();
        t = t.trim_end().to_string();
        t.push('…');
        t
    } else {
        out.to_string()
    }
}

fn fmt_date(iso: &str) -> String {
    // "YYYY-AA-GG" -> "GG.AA.YYYY"
    match NaiveDate::parse_from_str(iso, "%Y-%m-%d") {
        Ok(d) => d.format("%d.%m.%Y").to_string(),
        Err(_) => sanitize(iso, 10),
    }
}

fn parse(iso: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(iso, "%Y-%m-%d").ok()
}

/// "1 yaş 8 ay", "3 yaş", "8 ay", "12 gün".
#[cfg(test)]
pub fn age_text(birth: NaiveDate, today: NaiveDate) -> String {
    age_text_l(Lang::Tr, birth, today)
}

pub fn age_text_l(lang: Lang, birth: NaiveDate, today: NaiveDate) -> String {
    let months = calendar::age_months(birth, today);
    let (y, m) = (months / 12, months % 12);
    let (ys, ms) = (y.to_string(), m.to_string());
    match (y, m) {
        (0, 0) => i18n::t(lang, "age.days", &[("n", &(today - birth).num_days().max(0).to_string())]),
        (0, m) => i18n::t(lang, "age.months", &[("n", &m.to_string())]),
        (y, 0) => i18n::t(lang, "age.years", &[("y", &y.to_string())]),
        _ => i18n::t(lang, "age.ym", &[("y", &ys), ("m", &ms)]),
    }
}

/// Sayıya hâl eki (belirtme): 8'i, 3'ü, 20'si, 6'sı ...
fn acc(n: usize) -> String {
    let suffix = if n == 0 {
        "ı"
    } else if n % 10 == 0 {
        match (n / 10) % 10 {
            1 => "u",  // on
            2 => "si", // yirmi
            3 => "u",  // otuz
            4 => "ı",  // kırk
            5 => "si", // elli
            6 => "ı",  // altmış
            7 => "i",  // yetmiş
            8 => "i",  // seksen
            9 => "ı",  // doksan
            _ => "ü",  // yüz, bin ...
        }
    } else {
        match n % 10 {
            1 => "i",
            2 => "si",
            3 => "ü",
            4 => "ü",
            5 => "i",
            6 => "sı",
            7 => "si",
            8 => "i",
            _ => "u",
        }
    };
    format!("{n}'{suffix}")
}

fn role_label(lang: Lang, role: &str) -> String {
    i18n::t(
        lang,
        match role {
            "aile_hekimi" => "r.role_family",
            "cocuk_doktoru" => "r.role_pediatric",
            _ => "r.role_other",
        },
        &[],
    )
}

fn dose_title(lang: Lang, d: &Dose) -> String {
    let name = if d.is_custom || lang == Lang::Tr { d.vaccine_name.clone() } else { i18n::vaccine_name(lang, &d.vaccine_code, &d.vaccine_name) };
    format!("{} — {}", i18n::iso(lang, &sanitize(&name, NAME_CLIP)), sanitize(&i18n::dose_label(lang, &d.dose_label), 40))
}

fn details_line(lang: Lang, d: &Dose) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(p) = d.place.as_deref().map(|s| sanitize(s, PLACE_CLIP)).filter(|s| !s.is_empty()) {
        parts.push(i18n::t(lang, "r.place", &[("v", &p)]));
    }
    if let Some(l) = d.lot_no.as_deref().map(|s| sanitize(s, LOT_CLIP)).filter(|s| !s.is_empty()) {
        parts.push(i18n::t(lang, "r.lot", &[("v", &l)]));
    }
    if let Some(n) = d.note.as_deref().map(|s| sanitize(s, NOTE_CLIP)).filter(|s| !s.is_empty()) {
        parts.push(i18n::t(lang, "r.note", &[("v", &n)]));
    }
    if parts.is_empty() {
        None
    } else {
        Some(format!("   {}", parts.join(" · ")))
    }
}

/// Rapor metnini üretir. `doses` bir çocuğa ait tüm dozlardır.
///
/// Bölümler: Yapılan; Geciken (planned/postponed ve vade < bugün); Planlanan (yalnızca `include_planned`,
/// planned ve vade >= bugün); Ertelenen/Yapılmayacak (vadesi geçmemiş ertelenenler + atlananlar).
#[cfg(test)]
pub fn build_report(
    child: &Child,
    doctor: Option<&Contact>,
    doses: &[Dose],
    opts: ReportOptions,
    today: NaiveDate,
) -> String {
    build_report_l(Lang::Tr, child, doctor, doses, opts, today)
}

pub fn build_report_l(
    lang: Lang,
    child: &Child,
    doctor: Option<&Contact>,
    doses: &[Dose],
    opts: ReportOptions,
    today: NaiveDate,
) -> String {
    let mut out = String::new();
    let title = i18n::t(lang, "r.title", &[("name", &i18n::iso(lang, &sanitize(&child.name, NAME_CLIP)))]);
    out.push_str(&format!("*{title}*\n"));
    if let Some(b) = parse(&child.birth_date) {
        out.push_str(&i18n::t(lang, "r.birth", &[("date", &b.format("%d.%m.%Y").to_string()), ("age", &age_text_l(lang, b, today))]));
        out.push('\n');
    }
    match child.gender.as_deref() {
        Some("k") => out.push_str(&format!("{}\n", i18n::t(lang, "r.gender_f", &[]))),
        Some("e") => out.push_str(&format!("{}\n", i18n::t(lang, "r.gender_m", &[]))),
        _ => {}
    }
    if let Some(k) = doctor {
        out.push_str(&format!("{}: {}\n", role_label(lang, &k.role), i18n::iso(lang, &sanitize(&k.name, NAME_CLIP))));
    }

    let due = |d: &Dose| parse(&d.due_date).unwrap_or(NaiveDate::MAX);
    let mut done: Vec<&Dose> = doses.iter().filter(|d| d.status == "done").collect();
    done.sort_by(|a, b| a.done_date.cmp(&b.done_date).then(a.due_date.cmp(&b.due_date)));
    let mut overdue: Vec<&Dose> = doses
        .iter()
        .filter(|d| matches!(d.status.as_str(), "planned" | "postponed") && due(d) < today)
        .collect();
    overdue.sort_by_key(|d| due(d));
    let mut planned: Vec<&Dose> = doses.iter().filter(|d| d.status == "planned" && due(d) >= today).collect();
    planned.sort_by_key(|d| due(d));
    let mut held: Vec<&Dose> = doses
        .iter()
        .filter(|d| d.status == "skipped" || (d.status == "postponed" && due(d) >= today))
        .collect();
    held.sort_by_key(|d| due(d));

    if !done.is_empty() {
        out.push_str(&format!("\n*{}*\n", i18n::t(lang, "r.h_done", &[])));
        for d in &done {
            let when = d.done_date.as_deref().map(fmt_date).unwrap_or_default();
            out.push_str(&format!("• {} ({when})\n", dose_title(lang, d)));
            if opts.include_details {
                if let Some(l) = details_line(lang, d) {
                    out.push_str(&l);
                    out.push('\n');
                }
            }
        }
    }
    if !overdue.is_empty() {
        out.push_str(&format!("\n*{}*\n", i18n::t(lang, "r.h_overdue", &[])));
        for d in &overdue {
            let days = (today - due(d)).num_days();
            let line = i18n::t(
                lang,
                "r.overdue_line",
                &[("title", &dose_title(lang, d)), ("due", &fmt_date(&d.due_date)), ("days", &days.to_string())],
            );
            out.push_str(&format!("• {line}\n"));
        }
    }
    if opts.include_planned && !planned.is_empty() {
        out.push_str(&format!("\n*{}*\n", i18n::t(lang, "r.h_planned", &[])));
        for d in &planned {
            out.push_str(&format!("• {} ({})\n", dose_title(lang, d), fmt_date(&d.due_date)));
        }
    }
    if !held.is_empty() {
        out.push_str(&format!("\n*{}*\n", i18n::t(lang, "r.h_held", &[])));
        for d in &held {
            let tag = if d.status == "skipped" {
                i18n::t(lang, "r.skipped", &[])
            } else {
                i18n::t(lang, "r.postponed", &[("due", &fmt_date(&d.due_date))])
            };
            out.push_str(&format!("• {} ({tag})\n", dose_title(lang, d)));
            if opts.include_details {
                if let Some(n) = d.note.as_deref().map(|s| sanitize(s, NOTE_CLIP)).filter(|s| !s.is_empty()) {
                    out.push_str(&format!("   {}\n", i18n::t(lang, "r.note", &[("v", &n)])));
                }
            }
        }
    }

    let done_n = if lang == Lang::Tr { acc(done.len()) } else { done.len().to_string() };
    out.push_str(&format!("\n{}\n", i18n::t(lang, "r.summary", &[("total", &doses.len().to_string()), ("done", &done_n)])));
    out.push_str(&format!("{}\n", i18n::t(lang, "r.source_label", &[("src", &i18n::t(lang, "r.source", &[]))])));
    out.push_str(&format!("_{}_", i18n::t(lang, "r.disclaimer", &[])));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::generate_doses;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn child() -> Child {
        Child {
            id: 1,
            name: "Defne".into(),
            birth_date: "2025-03-15".into(),
            gender: Some("k".into()),
            color: 0,
            photo_path: None,
            doctor_id: Some(1),
            created_at: "x".into(),
            uid: String::new(),
            updated_at: String::new(),
            country: "TR".into(),
        }
    }

    fn doctor() -> Contact {
        Contact {
            id: 1,
            name: "Dr. Ayşe Yılmaz".into(),
            role: "aile_hekimi".into(),
            phone: Some("+905321234567".into()),
            email: None,
            note: None,
            created_at: "x".into(),
            uid: String::new(),
            updated_at: String::new(),
        }
    }

    /// Tipik çocuk: 20 katalog dozu; vadesi `today`'den önceki `done_n` tanesi yapıldı.
    fn doses(done_n: usize, details: bool) -> Vec<Dose> {
        let birth = d(2025, 3, 15);
        generate_doses(birth)
            .into_iter()
            .enumerate()
            .map(|(i, p)| {
                let name = crate::calendar::catalog().asilar.iter().find(|a| a.kod == p.vaccine_code).unwrap().ad.clone();
                let done = i < done_n;
                Dose {
                    id: i as i64,
                    child_id: 1,
                    vaccine_code: p.vaccine_code,
                    vaccine_name: name,
                    dose_label: p.dose_label,
                    due_date: p.due_date.format("%Y-%m-%d").to_string(),
                    status: if done { "done" } else { "planned" }.into(),
                    done_date: done.then(|| p.due_date.format("%Y-%m-%d").to_string()),
                    place: (done && details).then(|| "Merkez Aile Sağlığı Merkezi".into()),
                    lot_no: (done && details).then(|| "AB12345".into()),
                    note: (done && details).then(|| "Hafif ateş oldu".into()),
                    is_custom: false,
                    schedule_version: "2026-09".into(),
                    uid: String::new(),
                    updated_at: String::new(),
                    shifted: false,
                    uygun_degil: None,
                }
            })
            .collect()
    }

    const OPTS: ReportOptions = ReportOptions { include_planned: true, include_details: true };

    #[test]
    fn typical_report_content_and_length() {
        let today = d(2026, 11, 20);
        let all = doses(8, true);
        let r = build_report(&child(), Some(&doctor()), &all, OPTS, today);
        println!("{r}\n--- {} karakter", r.chars().count());
        assert!(r.starts_with("*Aşı Karnesi — Defne*\n"));
        assert!(r.contains("Doğum tarihi: 15.03.2025 (1 yaş 8 ay)"));
        assert!(r.contains("Cinsiyet: Kız"));
        assert!(r.contains("Aile hekimi: Dr. Ayşe Yılmaz"));
        assert!(r.contains("*✅ Yapılan aşılar*"));
        assert!(r.contains("Yer: Merkez Aile Sağlığı Merkezi · Lot: AB12345 · Not: Hafif ateş oldu"));
        assert!(r.contains("20 dozdan 8'i yapıldı."));
        assert!(r.contains("Sağlık Bakanlığı Ulusal Çocukluk Dönemi Aşılama Takvimi (1 Eylül 2026)"));
        assert!(r.contains(DISCLAIMER));
        assert!(r.chars().count() < 3500, "{}", r.chars().count());
        // doktor telefonu/e-postası rapora girmez
        assert!(!r.contains("+90532"));
    }

    #[test]
    fn worst_case_all_done_with_details_is_still_reasonable() {
        let mut all = doses(20, true);
        for x in &mut all {
            x.place = Some("y".repeat(100));
            x.lot_no = Some("l".repeat(50));
            x.note = Some("n".repeat(500));
        }
        let r = build_report(&child(), Some(&doctor()), &all, OPTS, d(2040, 1, 1));
        assert!(r.chars().count() < 6500, "{}", r.chars().count());
        assert!(r.contains("20 dozdan 20'si yapıldı."));
    }

    #[test]
    fn sections_and_options() {
        let today = d(2026, 11, 20);
        let mut all = doses(2, false);
        // 0..2 yapıldı; 2. doz ertelendi (vadesi geçmiş -> Geciken), 3. ertelendi (gelecek vade), 4. atlandı
        all[2].status = "postponed".into();
        all[3].status = "postponed".into();
        all[3].due_date = "2027-01-01".into();
        all[4].status = "skipped".into();
        let on = build_report(&child(), None, &all, OPTS, today);
        assert!(on.contains("*⚠️ Geciken*"));
        assert!(on.contains("*📅 Planlanan*"));
        assert!(on.contains("*⏸ Ertelenen/Yapılmayacak*"));
        assert!(on.contains("yapılmayacak"));
        assert!(on.contains("ertelendi, yeni vade 01.01.2027"));
        assert!(!on.contains("Aile hekimi"));
        let off = build_report(&child(), None, &all, ReportOptions { include_planned: false, include_details: false }, today);
        assert!(!off.contains("*📅 Planlanan*"));
        assert!(off.contains("*⚠️ Geciken*"));
        assert!(off.contains("20 dozdan 2'si yapıldı."));
        // yapılan yoksa bölüm başlığı da yok
        let none = build_report(&child(), None, &doses(0, false), OPTS, d(2025, 3, 20));
        assert!(!none.contains("Yapılan aşılar"));
        assert!(none.contains("20 dozdan 0'ı yapıldı."));
        assert!(none.contains("(5 gün)"));
    }

    #[test]
    fn details_hidden_when_not_requested() {
        let all = doses(3, true);
        let r = build_report(&child(), None, &all, ReportOptions { include_planned: false, include_details: false }, d(2026, 11, 20));
        assert!(!r.contains("Lot:") && !r.contains("Yer:") && !r.contains("Hafif ateş"));
    }

    #[test]
    fn custom_doses_are_included_and_counted() {
        let mut all = doses(1, false);
        all.push(Dose {
            id: 99,
            child_id: 1,
            vaccine_code: "OZEL".into(),
            vaccine_name: "Suçiçeği".into(),
            dose_label: "1. doz".into(),
            due_date: "2026-05-01".into(),
            status: "planned".into(),
            done_date: None,
            place: None,
            lot_no: None,
            note: None,
            is_custom: true,
            schedule_version: "2026-09".into(),
            uid: String::new(),
            updated_at: String::new(),
            shifted: false,
                    uygun_degil: None,
        });
        let r = build_report(&child(), None, &all, OPTS, d(2026, 11, 20));
        assert!(r.contains("• Suçiçeği — 1. doz (vade 01.05.2026"));
        assert!(r.contains("21 dozdan 1'i yapıldı."));
    }

    #[test]
    fn format_characters_are_neutralised() {
        let mut all = doses(1, true);
        all[0].place = Some("*Hastane* _x_ ~y~ `z`\nsatır".into());
        all[0].note = Some("*kalın*\r\n\t_eğik_".into());
        all[0].vaccine_name = "A*B".into();
        let mut c = child();
        c.name = "*Hack_er~".into();
        let mut k = doctor();
        k.name = "Dr *X*".into();
        let r = build_report(&c, Some(&k), &all, OPTS, d(2026, 11, 20));
        assert!(r.starts_with("*Aşı Karnesi — Hacker*\n"));
        assert!(r.contains("Yer: Hastane x y z satır · Lot: AB12345 · Not: kalın eğik"));
        assert!(r.contains("• AB — "));
        assert!(r.contains("Aile hekimi: Dr X\n"));
        // Kalın işaretçi (`*`) yalnızca bizim başlıklarda: her satırda çift sayıda.
        for line in r.lines() {
            assert_eq!(line.matches('*').count() % 2, 0, "{line}");
            assert!(!line.contains('~') && !line.contains('`'));
        }
        // '_' yalnızca son uyarı satırının çevresinde.
        assert_eq!(r.matches('_').count(), 2);
    }

    #[test]
    fn sanitize_clips() {
        assert_eq!(sanitize("  a   b  ", 10), "a b");
        assert_eq!(sanitize(&"x".repeat(200), 10).chars().count(), 10);
        assert!(sanitize(&"x".repeat(200), 10).ends_with('…'));
        assert_eq!(sanitize("***", 10), "");
    }

    #[test]
    fn ages_and_suffixes() {
        assert_eq!(age_text(d(2025, 3, 15), d(2026, 11, 20)), "1 yaş 8 ay");
        assert_eq!(age_text(d(2023, 3, 15), d(2026, 3, 15)), "3 yaş");
        assert_eq!(age_text(d(2026, 3, 15), d(2026, 11, 20)), "8 ay");
        assert_eq!(age_text(d(2026, 11, 10), d(2026, 11, 20)), "10 gün");
        let want = [(0, "0'ı"), (1, "1'i"), (2, "2'si"), (3, "3'ü"), (6, "6'sı"), (8, "8'i"), (9, "9'u"), (10, "10'u"), (12, "12'si"), (20, "20'si"), (30, "30'u"), (40, "40'ı"), (100, "100'ü")];
        for (n, s) in want {
            assert_eq!(acc(n), s);
        }
    }

    #[test]
    fn report_in_english_and_arabic() {
        let all = doses(3, true);
        let t = d(2026, 11, 20);
        let en = build_report_l(Lang::En, &child(), Some(&doctor()), &all, OPTS, t);
        assert!(en.starts_with("*Vaccination record — Defne*\n"));
        assert!(en.contains("Date of birth: 15.03.2025 (1 y 8 mo)"));
        assert!(en.contains("Sex: Girl") && en.contains("Family doctor: Dr. Ayşe Yılmaz"));
        assert!(en.contains("*✅ Vaccines given*") && en.contains("Dose 1"));
        assert!(en.contains("3 of ") && en.contains("doses given."));
        assert!(en.contains("Source: Ministry of Health National Childhood Immunization Schedule"));
        assert!(!en.contains("Yapılan") && !en.contains("doz)"));
        let ar = build_report_l(Lang::Ar, &child(), Some(&doctor()), &all, OPTS, t);
        assert!(ar.contains("\u{2068}Defne\u{2069}"), "{ar}");
        assert!(ar.contains("\u{2068}Dr. Ayşe Yılmaz\u{2069}"));
        assert!(ar.contains("✅ اللقاحات المُعطاة") && ar.contains("الجرعة 1"));
        // Türkçe çıktıda yalıtım karakteri yok
        let tr = build_report(&child(), Some(&doctor()), &all, OPTS, t);
        assert!(!tr.contains('\u{2068}') && !en.contains('\u{2068}'));
    }
}
