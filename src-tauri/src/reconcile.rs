//! Takvim sürümü yükseltmesi: yeni bir `SCHEDULE_VERSION` ile gelen kataloğu mevcut çocukların
//! dozlarıyla uzlaştırır. Idempotent; tek transaction. Yapıldı/atlandı dozlara asla dokunulmaz
//! (yalnızca `schedule_version` damgalanır).

use crate::calendar::Catalog;
use crate::error::AppResult;
use crate::store;
use crate::validate as v;
use chrono::NaiveDate;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const SUMMARY_KEY: &str = "takvim_guncelleme_ozeti";
pub const ORPHAN_NOTE: &str = "Bu doz güncel takvimde yok";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DoseRefInfo {
    pub vaccine_code: String,
    pub vaccine_name: String,
    pub dose_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AddedDose {
    #[serde(flatten)]
    pub dose: DoseRefInfo,
    pub due_date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MovedDose {
    #[serde(flatten)]
    pub dose: DoseRefInfo,
    pub old_due: String,
    pub new_due: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ChildChanges {
    pub child_id: i64,
    pub child_name: String,
    pub added: Vec<AddedDose>,
    pub moved: Vec<MovedDose>,
    /// Güncel takvimde olmayan (silinmeyen, notla işaretlenen) planlı dozlar.
    pub orphaned: Vec<DoseRefInfo>,
    /// Doğum kohortuna uygun olmadığı için kaldırılan (boş, planlı) dozlar.
    #[serde(default)]
    pub removed: Vec<DoseRefInfo>,
}

impl ChildChanges {
    fn is_empty(&self) -> bool {
        self.added.is_empty() && self.moved.is_empty() && self.orphaned.is_empty() && self.removed.is_empty()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScheduleUpdate {
    pub to_version: String,
    pub date: String,
    pub changes: Vec<ChildChanges>,
    /// Arayüzün ayrıntıların altında göstereceği sabit uyarı metni.
    #[serde(default)]
    pub disclaimer: String,
    /// Katalog kaynak satırı ve sürüm tarihi (örn. "2026-09").
    #[serde(default)]
    pub kaynak: String,
    #[serde(default)]
    pub kaynak_url: String,
    #[serde(default)]
    pub surum_tarihi: String,
}

/// Güncelleme özetinin altında gösterilen sabit uyarı.
pub const DISCLAIMER: &str = "Bu bilgi Sağlık Bakanlığı'nın yayımladığı ulusal aşı takvimine dayanır ve yalnızca bilgilendirme amaçlıdır; tıbbi tavsiye yerine geçmez. Çocuğunuza hangi aşının ne zaman yapılacağına aile hekiminiz ya da çocuk doktorunuz karar verir.";

impl ScheduleUpdate {
    /// En az bir çocukta doz eklendi ya da vadesi kaydı mı (bildirim koşulu)?
    pub fn notifiable(&self) -> bool {
        self.changes.iter().any(|c| !c.added.is_empty() || !c.moved.is_empty())
    }
}

fn vac_name(cat: &Catalog, code: &str) -> String {
    cat.asilar.iter().find(|a| a.kod == code).map(|a| a.ad.clone()).unwrap_or_else(|| code.to_string())
}

pub fn reconcile_schedule(
    conn: &mut Connection,
    today: NaiveDate,
    cat: &Catalog,
    version: &str,
) -> AppResult<Option<ScheduleUpdate>> {
    let tx = conn.transaction()?;
    let children: Vec<i64> = {
        let mut st = tx.prepare("SELECT DISTINCT child_id FROM doses WHERE is_custom=0 AND schedule_version != ?1 ORDER BY child_id")?;
        let rows = st.query_map([version], |r| r.get(0))?.collect::<Result<Vec<_>, _>>()?;
        rows
    };
    let mut all = vec![];
    for cid in children {
        let child = store::get_child(&tx, cid)?;
        let mut ch = ChildChanges { child_id: cid, child_name: child.name.clone(), ..Default::default() };
        let existing: Vec<store::Dose> = store::list_doses(&tx, cid)?.into_iter().filter(|d| !d.is_custom).collect();
        // 1) kohort kurallarına göre eksik uygun dozları ekle, uygunsuz boş planlıları kaldır
        //    (geçmişte kalan doz yapıldı işaretlenmez)
        let (added, removed) = store::sync_eligibility(&tx, cid, cat, version)?;
        for (code, label, due) in added {
            let vac = cat.asilar.iter().find(|a| a.kod == code);
            ch.added.push(AddedDose {
                dose: DoseRefInfo { vaccine_code: code.clone(), vaccine_name: vac.map(|a| a.ad.clone()).unwrap_or_default(), dose_label: label },
                due_date: due,
            });
        }
        let removed_ids: Vec<i64> = removed.iter().map(|d| d.id).collect();
        for d in &removed {
            ch.removed.push(DoseRefInfo { vaccine_code: d.vaccine_code.clone(), vaccine_name: d.vaccine_name.clone(), dose_label: d.dose_label.clone() });
        }
        let existing: Vec<store::Dose> = existing.into_iter().filter(|d| !removed_ids.contains(&d.id)).collect();
        // 2) yaş değişikliği + telafi: yeniden hesapla (planlı sıfırdan, ertelenen yalnız ileri)
        let before: HashMap<i64, String> = existing
            .iter()
            .filter(|d| matches!(d.status.as_str(), "planned" | "postponed"))
            .map(|d| (d.id, d.due_date.clone()))
            .collect();
        store::recalc_child_in(&tx, cid, cat)?;
        let now_doses = store::list_doses(&tx, cid)?;
        for d in existing.iter().filter(|d| before.contains_key(&d.id)) {
            let new = &now_doses.iter().find(|x| x.id == d.id).map(|x| x.due_date.clone()).unwrap_or_default();
            if *new != before[&d.id] {
                ch.moved.push(MovedDose {
                    dose: DoseRefInfo { vaccine_code: d.vaccine_code.clone(), vaccine_name: vac_name(cat, &d.vaccine_code), dose_label: d.dose_label.clone() },
                    old_due: before[&d.id].clone(),
                    new_due: new.clone(),
                });
            }
        }
        // 3) katalogdan kalkan planlı dozlar: silinmez, notla işaretlenir
        for d in &existing {
            let in_cat = cat.asilar.iter().any(|a| a.kod == d.vaccine_code && a.dozlar.iter().any(|x| x.etiket == d.dose_label));
            if in_cat || !matches!(d.status.as_str(), "planned" | "postponed") {
                continue;
            }
            let note = match d.note.as_deref() {
                Some(n) if n.contains(ORPHAN_NOTE) => n.to_string(),
                Some(n) if !n.is_empty() => format!("{ORPHAN_NOTE}\n{n}").chars().take(v::NOTE_MAX).collect(),
                _ => ORPHAN_NOTE.to_string(),
            };
            if d.note.as_deref() != Some(note.as_str()) {
                store::write_dose_fields(&tx, d.id, &d.status, d.done_date.as_deref(), &d.due_date, d.place.as_deref(), d.lot_no.as_deref(), Some(&note))?;
                ch.orphaned.push(DoseRefInfo { vaccine_code: d.vaccine_code.clone(), vaccine_name: d.vaccine_name.clone(), dose_label: d.dose_label.clone() });
            }
        }
        // 4) sürüm damgası: tüm katalog dozları (yapıldı/atlandı dahil)
        let ids: Vec<i64> = {
            let mut st = tx.prepare("SELECT id FROM doses WHERE child_id=?1 AND is_custom=0 AND schedule_version != ?2")?;
            let rows = st.query_map(params![cid, version], |r| r.get(0))?.collect::<Result<Vec<_>, _>>()?;
            rows
        };
        for id in ids {
            store::write_dose_schedule_version(&tx, id, version)?;
        }
        if !ch.is_empty() {
            all.push(ch);
        }
    }
    let out = if all.is_empty() {
        None
    } else {
        let u = ScheduleUpdate {
            to_version: version.to_string(),
            date: v::iso(today),
            changes: all,
            disclaimer: DISCLAIMER.to_string(),
            kaynak: cat.kaynak_ozet.clone(),
            kaynak_url: cat.kaynak_url.clone(),
            surum_tarihi: cat.surum.clone(),
        };
        let json = serde_json::to_string(&u).map_err(crate::error::AppError::internal)?;
        store::set_setting(&tx, SUMMARY_KEY, &json)?;
        Some(u)
    };
    tx.commit()?;
    Ok(out)
}

/// Kayıtlı (henüz kapatılmamış) güncelleme özeti.
pub fn load_summary(conn: &Connection) -> AppResult<Option<ScheduleUpdate>> {
    let s = store::get_settings(conn)?.remove(SUMMARY_KEY).unwrap_or_default();
    if s.is_empty() {
        return Ok(None);
    }
    Ok(serde_json::from_str(&s).ok())
}

pub fn dismiss_summary(conn: &Connection) -> AppResult<()> {
    store::set_setting(conn, SUMMARY_KEY, "")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar;
    use crate::db::open_memory;
    use crate::store::{add_child, get_dose, list_doses, update_dose, ChildInput, DoseUpdate};

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }
    fn child(name: &str, birth: &str) -> ChildInput {
        ChildInput { name: name.into(), birth_date: birth.into(), gender: Some("e".into()), color: 0, photo_path: None, country: None }
    }
    fn dose<'a>(l: &'a [store::Dose], code: &str, label: &str) -> &'a store::Dose {
        l.iter().find(|x| x.vaccine_code == code && x.dose_label == label).unwrap()
    }

    /// Yeni sürümü simüle eder: KPA Rapel 12->13 ay, KPA 2. doz 4->5 ay (yapıldı: dokunulmaz),
    /// OPA 2. doz kalkar, yeni aşı ROTA eklenir, KKK 1. doz 12->11, SUCICEGI 1. doz 12->14.
    fn new_catalog() -> Catalog {
        let mut c = calendar::catalog().clone();
        for a in &mut c.asilar {
            for x in &mut a.dozlar {
                match (a.kod.as_str(), x.etiket.as_str()) {
                    ("KPA", "Rapel") => x.yas_ay = 13,
                    ("KPA", "2. doz") => x.yas_ay = 5,
                    ("KKK", "1. doz") => x.yas_ay = 11,
                    ("SUCICEGI", "1. doz") => x.yas_ay = 14,
                    _ => {}
                }
            }
            if a.kod == "OPA" {
                a.dozlar.retain(|x| x.etiket != "2. doz");
            }
        }
        let mut rota = c.asilar[0].clone();
        rota.kod = "ROTA".into();
        rota.ad = "Rotavirüs".into();
        rota.dozlar[0].yas_ay = 2;
        rota.dozlar[0].etiket = "1. doz".into();
        c.asilar.push(rota);
        c
    }

    #[test]
    fn reconciles_new_catalog() {
        let mut c = open_memory();
        let t = d(2025, 12, 1);
        let ch = add_child(&mut c, &child("Ali", "2025-01-10"), true, t).unwrap();
        let doses = list_doses(&c, ch.id).unwrap();
        let (kpa2, kpa_r) = (dose(&doses, "KPA", "2. doz").clone(), dose(&doses, "KPA", "Rapel").clone());
        assert_eq!(kpa2.status, "done");
        let (kkk1, suc1, opa2) = (dose(&doses, "KKK", "1. doz").id, dose(&doses, "SUCICEGI", "1. doz").id, dose(&doses, "OPA", "2. doz").id);
        let post = |due: &str| DoseUpdate { status: "postponed".into(), done_date: None, due_date: Some(due.into()), place: None, lot_no: None, note: None };
        update_dose(&mut c, kkk1, &post("2026-05-01"), t).unwrap();
        update_dose(&mut c, suc1, &post("2026-02-01"), t).unwrap();
        // yapılan doz için ayrıca bir notu olsun
        let cat = new_catalog();
        let u = reconcile_schedule(&mut c, t, &cat, "2027-01").unwrap().unwrap();
        assert_eq!(u.to_version, "2027-01");
        assert_eq!(u.changes.len(), 1);
        let ch = &u.changes[0];
        // eklenen: ROTA (geçmişte kalsa da planlı)
        assert_eq!(ch.added.len(), 1);
        assert_eq!((ch.added[0].dose.vaccine_code.as_str(), ch.added[0].due_date.as_str()), ("ROTA", "2025-03-10"));
        // taşınan: KPA Rapel (planlı, ileri), SUCICEGI 1. doz (ertelenen, ileri); KKK 1. doz (ertelenen) ERKEN OLAMAZ
        let moved: Vec<(&str, &str, &str)> = ch.moved.iter().map(|m| (m.dose.vaccine_code.as_str(), m.old_due.as_str(), m.new_due.as_str())).collect();
        assert!(moved.contains(&("KPA", kpa_r.due_date.as_str(), "2026-02-10")), "{moved:?}");
        assert!(moved.contains(&("SUCICEGI", "2026-02-01", "2026-03-10")), "{moved:?}");
        assert!(!moved.iter().any(|m| m.0 == "KKK" && m.1 == "2026-05-01"));
        // KKK 2. doz (planlı) taşınmadı çünkü yaşı değişmedi
        assert!(!moved.iter().any(|m| m.0 == "KKK" && m.2 > m.1));
        // kalkan: OPA 2. doz silinmez, notlanır
        assert_eq!(ch.orphaned.len(), 1);
        let o = get_dose(&c, opa2).unwrap();
        assert_eq!(o.note.as_deref(), Some(ORPHAN_NOTE));
        assert_eq!(o.status, "planned");
        // yapılan doz dokunulmadı (vade ve done_date aynı), yalnız sürüm damgalandı
        let k2 = get_dose(&c, kpa2.id).unwrap();
        assert_eq!((k2.due_date, k2.done_date, k2.status, k2.schedule_version), (kpa2.due_date, kpa2.done_date, "done".to_string(), "2027-01".to_string()));
        assert_eq!(get_dose(&c, kkk1).unwrap().due_date, "2026-05-01");
        // tüm katalog dozları yeni sürümde
        let n: i64 = c.query_row("SELECT count(*) FROM doses WHERE is_custom=0 AND schedule_version != '2027-01'", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 0);
        // özet ayarda; kapatılabilir
        assert_eq!(load_summary(&c).unwrap().unwrap(), u);
        dismiss_summary(&c).unwrap();
        assert!(load_summary(&c).unwrap().is_none());
        // idempotent
        assert!(reconcile_schedule(&mut c, t, &cat, "2027-01").unwrap().is_none());
        assert!(load_summary(&c).unwrap().is_none());
        let n: i64 = c.query_row("SELECT count(*) FROM doses WHERE vaccine_code='ROTA'", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 1);
    }

    #[test]
    fn no_changes_means_no_summary_and_current_version_is_noop() {
        let mut c = open_memory();
        let t = d(2026, 1, 1);
        add_child(&mut c, &child("Ali", "2025-01-10"), false, t).unwrap();
        // aynı katalog, yeni sürüm adı: değişiklik yok, özet yok, ama damga güncellenir
        let u = reconcile_schedule(&mut c, t, calendar::catalog(), "2099-01").unwrap();
        assert!(u.is_none());
        let n: i64 = c.query_row("SELECT count(*) FROM doses WHERE schedule_version='2099-01'", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 20);
        // mevcut sürümdeki çocuklara dokunulmaz
        assert!(reconcile_schedule(&mut c, t, &new_catalog(), "2099-01").unwrap().is_none());
    }

    #[test]
    fn orphan_note_keeps_existing_note_and_summary_validation() {
        let mut c = open_memory();
        let t = d(2026, 1, 1);
        let ch = add_child(&mut c, &child("Ali", "2025-01-10"), false, t).unwrap();
        let opa2 = dose(&list_doses(&c, ch.id).unwrap(), "OPA", "2. doz").id;
        let up = DoseUpdate { status: "planned".into(), done_date: None, due_date: None, place: None, lot_no: None, note: Some("aile hekimi bekleyin dedi".into()) };
        update_dose(&mut c, opa2, &up, t).unwrap();
        reconcile_schedule(&mut c, t, &new_catalog(), "2027-01").unwrap().unwrap();
        let n = get_dose(&c, opa2).unwrap().note.unwrap();
        assert!(n.starts_with(ORPHAN_NOTE) && n.contains("aile hekimi"));
        assert!(store::set_setting(&c, SUMMARY_KEY, "[1]").is_err());
        assert!(store::set_setting(&c, SUMMARY_KEY, "not json").is_err());
    }

    // ---- Doğum kohortu uygunluğu ----

    #[test]
    fn cohort_rules_at_creation() {
        let mut c = open_memory();
        let today = d(2026, 12, 4);
        // 2018: ne Suçiçeği 2. doz ne KKK Ek doz
        let old = add_child(&mut c, &child("Eski", "2018-05-05"), false, today).unwrap();
        let l = list_doses(&c, old.id).unwrap();
        assert_eq!(l.len(), 18);
        assert!(!l.iter().any(|x| x.vaccine_code == "SUCICEGI" && x.dose_label == "2. doz"));
        assert!(!l.iter().any(|x| x.vaccine_code == "KKK" && x.dose_label == "Ek doz"));
        // 2021-03-10: Suçiçeği 2. doz 2026-09-01; KKK Ek doz yok (12 aydan büyüktü)
        let mid = add_child(&mut c, &child("Orta", "2021-03-10"), false, today).unwrap();
        let l = list_doses(&c, mid.id).unwrap();
        assert_eq!(dose(&l, "SUCICEGI", "2. doz").due_date, "2026-09-01");
        assert!(!l.iter().any(|x| x.vaccine_code == "KKK" && x.dose_label == "Ek doz"));
        // 2022-09-01: KKK Ek doz 2023-06-19
        let kid = add_child(&mut c, &child("Kucuk", "2022-09-01"), false, today).unwrap();
        let l = list_doses(&c, kid.id).unwrap();
        assert_eq!(dose(&l, "KKK", "Ek doz").due_date, "2023-06-19");
        assert!(dose(&l, "KKK", "Ek doz").uygun_degil.is_none());
    }

    #[test]
    fn birth_edit_adds_and_removes_cohort_doses() {
        let mut c = open_memory();
        let today = d(2026, 12, 4);
        let ch = add_child(&mut c, &child("Z", "2021-03-10"), false, today).unwrap();
        // 2018'e düzelt: Suçiçeği 2. doz boş planlı olduğundan silinir
        store::update_child(&mut c, ch.id, &child("Z", "2018-03-10"), today).unwrap();
        assert!(!list_doses(&c, ch.id).unwrap().iter().any(|x| x.vaccine_code == "SUCICEGI" && x.dose_label == "2. doz"));
        // geri 2021'e: yeniden eklenir
        store::update_child(&mut c, ch.id, &child("Z", "2021-03-10"), today).unwrap();
        let l = list_doses(&c, ch.id).unwrap();
        assert_eq!(dose(&l, "SUCICEGI", "2. doz").due_date, "2026-09-01");
        // kullanıcı notu girince doğum düzeltmesi dozu silmez
        let id = dose(&l, "SUCICEGI", "2. doz").id;
        update_dose(&mut c, id, &DoseUpdate { status: "planned".into(), done_date: None, due_date: None, place: None, lot_no: None, note: Some("hekim dedi".into()) }, today).unwrap();
        store::update_child(&mut c, ch.id, &child("Z", "2018-03-10"), today).unwrap();
        let l = list_doses(&c, ch.id).unwrap();
        let k = dose(&l, "SUCICEGI", "2. doz");
        assert!(k.uygun_degil.as_deref().unwrap().contains("02.09.2020"));
    }

    #[test]
    fn yas_ust_ay_is_generic() {
        let mut cat = calendar::catalog().clone();
        for a in &mut cat.asilar {
            for x in &mut a.dozlar {
                if a.kod == "HEPB" && x.etiket == "1. doz" {
                    x.baslangic = Some("2025-01-01".into());
                    x.yas_ust_ay = Some(24);
                }
            }
        }
        let def = cat.asilar.iter().find(|a| a.kod == "HEPB").unwrap().dozlar.iter().find(|x| x.etiket == "1. doz").unwrap();
        // 2023-01-02 + 24 ay = 2025-01-02 > 2025-01-01: uygun; 2023-01-01 + 24 ay = 2025-01-01: uygun değil
        assert!(calendar::eligibility(def, d(2023, 1, 2)).is_ok());
        assert!(calendar::eligibility(def, d(2023, 1, 1)).is_err());
        assert_eq!(calendar::baseline_due(def, d(2024, 6, 1)), d(2025, 1, 1));
    }

    #[test]
    fn reconcile_removes_wrongly_generated_planned_dose() {
        let mut c = open_memory();
        let today = d(2026, 12, 4);
        let ch = add_child(&mut c, &child("Y", "2018-05-05"), false, today).unwrap();
        // eski hatalı sürümü simüle et: uygunsuz dozu elle ekle + sürümü eski yap
        store::insert_dose_row(&c, ch.id, &store::NewDose {
            code: "SUCICEGI", custom_name: None, label: "2. doz", due: "2018-06-01", status: "planned",
            done_date: None, place: None, lot_no: None, note: None, schedule_version: "2026-09", uid: None,
        }).unwrap();
        let up = reconcile_schedule(&mut c, today, calendar::catalog(), "2026-09.1").unwrap().unwrap();
        assert_eq!(up.changes[0].removed.len(), 1);
        assert!(!list_doses(&c, ch.id).unwrap().iter().any(|x| x.vaccine_code == "SUCICEGI" && x.dose_label == "2. doz"));
    }
}
