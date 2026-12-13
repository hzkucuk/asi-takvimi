//! Yalnızca debug derlemesi: mağaza ekran görüntüleri için kurgu veri ve açılış rotası.
//! Ortam değişkenleri (simülatörde `SIMCTL_CHILD_` önekiyle verilir):
//! `ASI_DEMO=1` verileri silip kurgu aile kurar, `ASI_ROUTE=/cocuk/1` açılış ekranı,
//! `ASI_LANG=tr|en|ar` dil, `ASI_PERM=granted` bildirim izni durumu.
//! Mağaza (release) derlemesinde `boot` her zaman `None` döner.

use crate::error::AppResult;
use crate::store::{self, ChildInput, ContactInput, GrowthInput};
use chrono::{Months, NaiveDate};
use rusqlite::Connection;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct DebugBoot {
    pub route: Option<String>,
    pub lang: Option<String>,
}

fn env(k: &str) -> Option<String> {
    if !cfg!(debug_assertions) {
        return None;
    }
    std::env::var(k).ok().filter(|v| !v.is_empty())
}

/// Debug derlemesinde zorlanmış bildirim izni durumu.
pub fn forced_permission() -> Option<String> {
    env("ASI_PERM").filter(|v| matches!(v.as_str(), "granted" | "denied" | "prompt"))
}

pub fn boot(conn: &mut Connection, today: NaiveDate) -> AppResult<Option<DebugBoot>> {
    if !cfg!(debug_assertions) {
        return Ok(None);
    }
    if env("ASI_DEMO").as_deref() == Some("1") {
        seed(conn, today)?;
    }
    let route = env("ASI_ROUTE").filter(|r| r.starts_with('/'));
    let lang = env("ASI_LANG").filter(|l| matches!(l.as_str(), "tr" | "en" | "ar"));
    if route.is_none() && lang.is_none() && env("ASI_DEMO").is_none() {
        return Ok(None);
    }
    Ok(Some(DebugBoot { route, lang }))
}

fn months_ago(today: NaiveDate, m: u32, days: u64) -> NaiveDate {
    today.checked_sub_months(Months::new(m)).unwrap() - chrono::Days::new(days)
}

fn seed(conn: &mut Connection, today: NaiveDate) -> AppResult<()> {
    conn.execute_batch(
        "DELETE FROM reactions; DELETE FROM growth; DELETE FROM photos; DELETE FROM doses;
         DELETE FROM children; DELETE FROM contacts;",
    )?;
    let doc = store::add_contact(conn, &ContactInput {
        name: "Dr. Elif Aydın".into(),
        role: "aile_hekimi".into(),
        phone: Some("0212 555 01 23".into()),
        email: None,
        note: None,
    })?;
    let iso = |d: NaiveDate| d.format("%Y-%m-%d").to_string();
    // Defne: 8 aylık, 9. ay dozu yaklaşıyor. Mert: 3 yaş 8 aylık, 48. ay dozları bekliyor.
    let defne_birth = months_ago(today, 8, 3);
    let defne = store::add_child(conn, &ChildInput {
        name: "Defne".into(), birth_date: iso(defne_birth), gender: Some("k".into()), color: 1, photo_path: None, country: None
    }, true, today)?;
    let mert = store::add_child(conn, &ChildInput {
        name: "Mert".into(), birth_date: iso(months_ago(today, 44, 10)), gender: Some("e".into()), color: 0, photo_path: None, country: None
    }, true, today)?;
    store::set_child_doctor(conn, defne.id, Some(doc.id))?;
    store::set_child_doctor(conn, mert.id, Some(doc.id))?;
    // DSÖ kız medyanına yakın ölçümler.
    let pts: [(u32, i64, i64, i64); 6] = [
        (0, 3250, 492, 339), (1, 4250, 538, 364), (2, 5200, 573, 381),
        (4, 6450, 622, 402), (6, 7350, 659, 418), (8, 8050, 693, 431),
    ];
    for (m, w, l, h) in pts {
        let on = defne_birth.checked_add_months(Months::new(m)).unwrap() + chrono::Days::new(2);
        if on > today {
            continue;
        }
        store::add_growth(conn, defne.id, &GrowthInput {
            measured_on: iso(on), weight_g: Some(w), length_mm: Some(l), head_mm: Some(h), note: None,
        }, today)?;
    }
    Ok(())
}
