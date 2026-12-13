//! Rust tarafı çok dilli metinler (tr / en / ar): bildirimler, rapor, takvim etkinliği, sesli asistan
//! bildirimleri, eşitleme önizlemesi ve kullanıcıya gösterilen hata iletileri.
//!
//! Üç statik tablo (`i18n_tables.rs`) aynı kimliklere sahiptir; `{param}` yer tutucuları basit
//! değiştirmeyle doldurulur. Dil, `dil` ayarındadır; ön yüz `setSetting('dil', …)` ile değiştirir.
//!
//! Arapçada Latin yazılı parçalar (aşı adı, çocuk adı) yalnızca ekranda gösterilen metinlerde
//! `FSI`/`PDI` yalıtımına alınır (`iso`). Veritabanına yazılan ya da eşitleme dosyasına giren hiçbir
//! metne yalıtım karakteri konmaz (notlar, adlar, `ORPHAN_NOTE` vb. olduğu gibi kalır).

use chrono::{Datelike, NaiveDate};
use std::sync::atomic::{AtomicU8, Ordering};

#[path = "i18n_tables.rs"]
mod tables;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    Tr,
    En,
    Ar,
}

impl Lang {
    pub fn from_code(s: &str) -> Lang {
        match s {
            "en" => Lang::En,
            "ar" => Lang::Ar,
            _ => Lang::Tr,
        }
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

/// Hata iletileri gibi kapsam dışı yerlerde kullanılan süreç geneli dil.
pub fn current() -> Lang {
    match CURRENT.load(Ordering::Relaxed) {
        1 => Lang::En,
        2 => Lang::Ar,
        _ => Lang::Tr,
    }
}

pub fn set_current(l: Lang) {
    CURRENT.store(l as u8, Ordering::Relaxed);
}

/// Ayarlardan (veritabanı) dili okur.
pub fn from_db(conn: &rusqlite::Connection) -> Lang {
    crate::store::get_settings(conn)
        .ok()
        .and_then(|m| m.get("dil").map(|s| Lang::from_code(s)))
        .unwrap_or_default()
}

fn table(l: Lang) -> &'static [(&'static str, &'static str)] {
    match l {
        Lang::Tr => tables::TR,
        Lang::En => tables::EN,
        Lang::Ar => tables::AR,
    }
}

/// Ham şablon (yer tutucular doldurulmadan); dilde yoksa Türkçeye düşer.
pub fn raw(l: Lang, id: &str) -> Option<&'static str> {
    let find = |l: Lang| table(l).iter().find(|(k, _)| *k == id).map(|(_, v)| *v);
    find(l).or_else(|| find(Lang::Tr))
}

fn fill(tpl: &str, params: &[(&str, &str)]) -> String {
    let mut out = tpl.to_string();
    for (k, v) in params {
        out = out.replace(&format!("{{{k}}}"), v);
    }
    out
}

/// Kimliği çevirir ve `{param}`leri doldurur. Kimlik hiçbir tabloda yoksa kimliğin kendisi döner.
pub fn t(l: Lang, id: &str, params: &[(&str, &str)]) -> String {
    match raw(l, id) {
        Some(s) => fill(s, params),
        None => id.to_string(),
    }
}

/// Arapçada Latin yazılı bir parçayı çevre metinden yalıtır (FSI .. PDI); diğer dillerde değiştirmez.
pub fn iso(l: Lang, s: &str) -> String {
    if l == Lang::Ar && !s.is_empty() {
        format!("\u{2068}{s}\u{2069}")
    } else {
        s.to_string()
    }
}

/// Liste ayırıcısı (", " ya da Arapça "، ").
pub fn join(l: Lang, items: &[String]) -> String {
    items.join(raw(l, "list.sep").unwrap_or(", "))
}

pub fn month_name(l: Lang, month0: u32) -> &'static str {
    raw(l, &format!("m.{}", month0 + 1)).unwrap_or("")
}

/// "20 Kasım 2026" / "20 November 2026" / "20 نوفمبر 2026" (rakamlar Latin).
pub fn date_long(l: Lang, d: NaiveDate) -> String {
    t(l, "date.long", &[("d", &d.day().to_string()), ("m", month_name(l, d.month0())), ("y", &d.year().to_string())])
}

/// Katalog doz etiketini ("1. doz", "Rapel", "Ek doz", "Tek doz") çevirir; özel etiketler olduğu gibi kalır.
pub fn dose_label(l: Lang, label: &str) -> String {
    if l == Lang::Tr {
        return label.to_string();
    }
    if let Some(n) = label.strip_suffix(". doz").filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())) {
        return t(l, "d.nth", &[("n", n)]);
    }
    match label {
        "Rapel" => t(l, "d.booster", &[]),
        "Ek doz" => t(l, "d.extra", &[]),
        "Tek doz" => t(l, "d.single", &[]),
        other => other.to_string(),
    }
}

/// Aşının tam adı (katalogdaki `ad`; en/ar için ön yüzdeki bindirmeyle aynı).
pub fn vaccine_name(l: Lang, code: &str, fallback: &str) -> String {
    raw(l, &format!("va.{code}")).map(str::to_string).unwrap_or_else(|| fallback.to_string())
}

/// Aşı kısa adı (kataloğa göre); katalogda yoksa verilen yedek ad.
pub fn vaccine_short(l: Lang, code: &str, fallback: &str) -> String {
    if let Some(s) = raw(l, &format!("vk.{code}")) {
        return s.to_string();
    }
    // Ülke takvimlerinin çevirisi katalogdadır.
    let key = match l {
        Lang::Tr => None,
        Lang::En => Some("en"),
        Lang::Ar => Some("ar"),
    };
    key.and_then(|k| {
        crate::calendar::catalog()
            .asilar
            .iter()
            .find(|a| a.kod == code)
            .and_then(|a| a.ceviri.as_ref()?.get(k))
            .map(|t| t.kisa_ad.clone())
    })
    .unwrap_or_else(|| fallback.to_string())
}

// ---------- hata iletileri ----------

enum Seg<'a> {
    Lit(&'a str),
    Var(&'a str),
}

fn segments(tpl: &str) -> Vec<Seg<'_>> {
    let mut out = vec![];
    let mut rest = tpl;
    while let Some(i) = rest.find('{') {
        let Some(j) = rest[i..].find('}') else { break };
        if i > 0 {
            out.push(Seg::Lit(&rest[..i]));
        }
        out.push(Seg::Var(&rest[i + 1..i + j]));
        rest = &rest[i + j + 1..];
    }
    if !rest.is_empty() {
        out.push(Seg::Lit(rest));
    }
    out
}

/// `s` şablona uyuyorsa yer tutucu değerlerini döner.
fn match_template<'a>(tpl: &'a str, s: &'a str) -> Option<Vec<(&'a str, &'a str)>> {
    let segs = segments(tpl);
    let mut caps = vec![];
    let mut pos = 0usize;
    let mut i = 0;
    while i < segs.len() {
        match &segs[i] {
            Seg::Lit(l) => {
                if !s[pos..].starts_with(l) {
                    return None;
                }
                pos += l.len();
            }
            Seg::Var(name) => match segs.get(i + 1) {
                Some(Seg::Lit(next)) => {
                    // son sabit parça sonda aranır; aradakiler ilk görüldüğü yerde
                    let at = if i + 2 == segs.len() {
                        if !s[pos..].ends_with(next) {
                            return None;
                        }
                        s.len() - next.len()
                    } else {
                        pos + s[pos..].find(next)?
                    };
                    if at < pos {
                        return None;
                    }
                    caps.push((*name, &s[pos..at]));
                    pos = at;
                }
                None => {
                    caps.push((*name, &s[pos..]));
                    pos = s.len();
                }
                Some(Seg::Var(_)) => return None,
            },
        }
        i += 1;
    }
    (pos == s.len()).then_some(caps)
}

/// Türkçe kullanıcı iletisini (`AppError` metni) seçilen dile çevirir. Önce birebir eşleşme, sonra
/// `{param}`li kalıplar; parametre değeri bilinen bir alan adıysa (`f.*`) o da çevrilir.
/// Bulunamazsa Türkçe metin değişmeden döner.
pub fn error_message(l: Lang, tr: &str) -> String {
    if l == Lang::Tr {
        return tr.to_string();
    }
    let errs = || tables::TR.iter().filter(|(k, _)| k.starts_with("err."));
    if let Some((id, _)) = errs().find(|(_, v)| *v == tr) {
        return raw(l, id).unwrap_or(tr).to_string();
    }
    for (id, tpl) in errs().filter(|(_, v)| v.contains('{')) {
        if let Some(caps) = match_template(tpl, tr) {
            let owned: Vec<(String, String)> = caps
                .into_iter()
                .map(|(k, v)| {
                    let tv = tables::TR
                        .iter()
                        .find(|(fk, fv)| fk.starts_with("f.") && *fv == v)
                        .and_then(|(fk, _)| raw(l, fk))
                        .unwrap_or(v);
                    (k.to_string(), tv.to_string())
                })
                .collect();
            let params: Vec<(&str, &str)> = owned.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
            return t(l, id, &params);
        }
    }
    tr.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn placeholders(s: &str) -> BTreeSet<String> {
        segments(s).into_iter().filter_map(|g| if let Seg::Var(v) = g { Some(v.to_string()) } else { None }).collect()
    }

    #[test]
    fn tables_have_the_same_keys_and_placeholders() {
        let keys = |t: &[(&str, &str)]| t.iter().map(|(k, _)| k.to_string()).collect::<Vec<_>>();
        let (tr, en, ar) = (keys(tables::TR), keys(tables::EN), keys(tables::AR));
        assert_eq!(tr, en, "tr/en anahtarları");
        assert_eq!(tr, ar, "tr/ar anahtarları");
        let uniq: BTreeSet<_> = tr.iter().collect();
        assert_eq!(uniq.len(), tr.len(), "yinelenen kimlik");
        for (k, trv) in tables::TR {
            for l in [Lang::En, Lang::Ar] {
                let v = raw(l, k).unwrap();
                assert!(!v.trim().is_empty(), "{k} boş ({l:?})");
                if !k.starts_with("vk.") && !k.starts_with("src.") {
                    assert_eq!(placeholders(trv), placeholders(v), "{k} yer tutucuları ({l:?})");
                }
            }
        }
    }

    #[test]
    fn every_language_renders_every_id_without_leftovers() {
        for l in [Lang::Tr, Lang::En, Lang::Ar] {
            for (k, v) in table(l) {
                let names: Vec<String> = placeholders(v).into_iter().collect();
                let params: Vec<(&str, &str)> = names.iter().map(|n| (n.as_str(), "x")).collect();
                let out = t(l, k, &params);
                assert!(!out.contains('{') && !out.contains('}'), "{k} {l:?}: {out}");
                assert_ne!(out, *k);
            }
        }
        assert_eq!(t(Lang::En, "yok.kimlik", &[]), "yok.kimlik");
    }

    #[test]
    fn arabic_text_has_no_latin_only_sentences_for_core_ids() {
        // Arapça bildirim ve hata metinleri Türkçe kalmamalı (en az bir Arapça harf içerir)
        for (k, v) in tables::AR {
            if k.starts_with("vk.") || k.starts_with("src.") || k.starts_with("m.") || *k == "date.long" || *k == "n.up_body" {
                continue;
            }
            assert!(v.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)) || placeholders(v).len() >= 2 || k.starts_with("f."), "{k}: {v}");
        }
    }

    #[test]
    fn isolates_only_for_arabic_and_never_for_other_languages() {
        assert_eq!(iso(Lang::Ar, "Defne"), "\u{2068}Defne\u{2069}");
        assert_eq!(iso(Lang::En, "Defne"), "Defne");
        assert_eq!(iso(Lang::Tr, "Defne"), "Defne");
        // tablolar yalıtım karakteri içermez
        assert!(tables::AR.iter().all(|(_, v)| !v.contains('\u{2068}') && !v.contains('\u{2069}')));
    }

    #[test]
    fn dates_and_dose_labels() {
        let d = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
        assert_eq!(date_long(Lang::Tr, d), "20 Kasım 2026");
        assert_eq!(date_long(Lang::En, d), "20 November 2026");
        assert_eq!(date_long(Lang::Ar, d), "20 نوفمبر 2026");
        assert_eq!(dose_label(Lang::En, "2. doz"), "Dose 2");
        assert_eq!(dose_label(Lang::Ar, "Rapel"), "جرعة منشّطة");
        assert_eq!(dose_label(Lang::Tr, "Ek doz"), "Ek doz");
        assert_eq!(dose_label(Lang::En, "Özel Doz"), "Özel Doz");
        assert_eq!(vaccine_short(Lang::En, "KKK", "x"), "KKK");
        assert_eq!(vaccine_short(Lang::En, "OZEL", "Benim"), "Benim");
    }

    #[test]
    fn error_messages_translate_exact_and_templated_and_keep_unknown() {
        assert_eq!(error_message(Lang::Tr, "Kayıt bulunamadı."), "Kayıt bulunamadı.");
        assert_eq!(error_message(Lang::En, "Kayıt bulunamadı."), "The record could not be found.");
        assert_eq!(error_message(Lang::En, "En fazla 100 kişi eklenebilir."), "You can add at most 100 contacts.");
        assert_eq!(error_message(Lang::En, "Doğum tarihi gelecekte olamaz."), "The date of birth cannot be in the future.");
        // kalıp + alan adı çevirisi
        assert_eq!(error_message(Lang::En, "Çocuk 1-60 karakter arasında olmalı."), "Child must be 1-60 characters long.");
        assert_eq!(error_message(Lang::Ar, "Not en fazla 500 karakter olabilir."), "يمكن أن يتكون الملاحظة من 500 حرفًا كحد أقصى.");
        assert_eq!(error_message(Lang::En, "Fotoğraf okunamadı."), "Photo could not be read.");
        // bilinmeyen: değişmez
        assert_eq!(error_message(Lang::En, "tamamen başka bir şey"), "tamamen başka bir şey");
    }

    #[test]
    fn every_parameterless_error_translates_in_both_languages() {
        for (id, trv) in tables::TR.iter().filter(|(k, v)| k.starts_with("err.") && !v.contains('{')) {
            for l in [Lang::En, Lang::Ar] {
                assert_eq!(error_message(l, trv), raw(l, id).unwrap(), "{id}");
                assert_ne!(error_message(l, trv), *trv, "{id} çevrilmedi ({l:?})");
            }
        }
    }

    #[test]
    fn serialized_error_keeps_the_stable_code() {
        use crate::error::AppError;
        let j = serde_json::to_value(AppError::NotFound).unwrap();
        assert_eq!(j["code"], "not_found");
        assert!(j["message"].is_string());
    }
}
