use super::*;
use crate::db::open_memory;
use crate::photos;
use crate::store::{self, ChildInput, DoseUpdate, GrowthInput, ReactionInput};
use chrono::NaiveDate;
use std::path::PathBuf;

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 4).unwrap()
}

struct Dev {
    conn: Connection,
    dir: PathBuf,
    /// bu telefonun saat kayması (ms)
    clock: i64,
}

impl Dev {
    fn new(tag: &str, clock_ms: i64) -> Dev {
        let dir = std::env::temp_dir().join(format!("asi-sync-{}-{}-{}", std::process::id(), tag, crate::db::new_uid()));
        Dev { conn: open_memory(), dir, clock: clock_ms }
    }
    fn c(&mut self) -> &mut Connection {
        set_clock_offset_ms(self.clock);
        &mut self.conn
    }
    fn id(&self) -> String {
        device_id(&self.conn).unwrap()
    }
    fn child(&mut self, name: &str, birth: &str) -> i64 {
        let i = ChildInput { name: name.into(), birth_date: birth.into(), gender: Some("k".into()), color: 1, photo_path: None, country: None };
        store::add_child(self.c(), &i, false, today()).unwrap().id
    }
    fn dose_id(&self, child: i64, code: &str, label: &str) -> i64 {
        store::list_doses(&self.conn, child).unwrap().iter().find(|d| d.vaccine_code == code && d.dose_label == label).unwrap().id
    }
    fn mark(&mut self, dose: i64, status: &str, done: Option<&str>) {
        let u = DoseUpdate { status: status.into(), done_date: done.map(String::from), due_date: None, place: None, lot_no: None, note: None };
        store::update_dose(self.c(), dose, &u, today()).unwrap();
    }
    fn children(&self) -> Vec<store::Child> {
        store::list_children(&self.conn).unwrap()
    }
    fn dump(&self) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        for tbl in TABLES {
            let mut st = self.conn.prepare(&format!("SELECT id FROM {tbl}")).unwrap();
            let ids: Vec<i64> = st.query_map([], |r| r.get(0)).unwrap().map(|x| x.unwrap()).collect();
            for id in ids {
                let (uid, mut f) = row_fields(&self.conn, tbl, id).unwrap().unwrap();
                if tbl == "doses" {
                    // türetilmiş vade de iki tarafta aynı olmalı
                    // (yapıldı/atlandı dozların vadesi geçmişe ait; yalnızca planlı/ertelenen karşılaştırılır)
                    let (due, st): (String, String) = self.conn.query_row("SELECT due_date,status FROM doses WHERE id=?1", [id], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
                    if matches!(st.as_str(), "planned" | "postponed") {
                        f.insert("due".into(), json!(due));
                    }
                }
                if tbl == "photos" {
                    let n: String = self.conn.query_row("SELECT sync_file_name FROM photos WHERE id=?1", [id], |r| r.get(0)).unwrap();
                    let bytes = photos::read_file(&self.dir, &n).unwrap_or_default();
                    f.insert("sync_bytes".into(), json!(photos::sha256_hex(&bytes)));
                }
                out.insert(format!("{tbl}/{uid}"), serde_json::to_string(&f).unwrap());
            }
        }
        out
    }
}

fn pair(devs: &mut [Dev], i: usize, j: usize) -> (&mut Dev, &mut Dev) {
    assert_ne!(i, j);
    if i < j {
        let (a, b) = devs.split_at_mut(j);
        (&mut a[i], &mut b[0])
    } else {
        let (a, b) = devs.split_at_mut(i);
        (&mut b[0], &mut a[j])
    }
}

fn export_bytes(from: &mut Dev, to_id: Option<&str>) -> Vec<Vec<u8>> {
    let dir = from.dir.clone();
    build_files(from.c(), &dir, to_id).unwrap().files
}

fn deliver(to: &mut Dev, file: &[u8]) -> AppResult<apply::ApplyResult> {
    let dir = to.dir.clone();
    let f = open_file(to.c(), file)?;
    apply::apply(to.c(), &f, &dir, today())
}

fn send(devs: &mut [Dev], i: usize, j: usize) -> apply::ApplyResult {
    let (a, b) = pair(devs, i, j);
    let bid = b.id();
    let files = export_bytes(a, Some(&bid));
    let mut last = None;
    for f in files {
        last = Some(deliver(b, &f).unwrap());
    }
    last.unwrap()
}

/// A aileyi kurar, diğerleri koda katılır.
fn family(n: usize, clocks: &[i64]) -> (Vec<Dev>, String) {
    let mut devs: Vec<Dev> = (0..n).map(|i| Dev::new(&format!("d{i}"), clocks.get(i).copied().unwrap_or(0))).collect();
    let code;
    {
        let d = &mut devs[0];
        set_clock_offset_ms(d.clock);
        code = family_create(&mut d.conn, "Anne").unwrap().code;
    }
    (devs, code)
}

fn join(d: &mut Dev, code: &str, name: &str) {
    set_clock_offset_ms(d.clock);
    family_join(&mut d.conn, code, name).unwrap();
}

#[test]
fn code_roundtrip_and_parsing() {
    let mut s = [0u8; 15];
    getrandom::fill(&mut s).unwrap();
    let code = encode_code(&s);
    assert_eq!(code.len(), 29); // 25 karakter + 4 tire
    assert_eq!(code.matches('-').count(), 4);
    assert_eq!(parse_code(&code).unwrap(), s);
    assert_eq!(parse_code(&code.to_lowercase().replace('-', " ")).unwrap(), s);
    assert_eq!(parse_code(&format!("asitakvimi://aile#{}", code.replace('-', ""))).unwrap(), s);
    assert!(parse_code("ABCD").is_err());
    assert!(parse_code(&"U".repeat(24)).is_err()); // U alfabede yok
    // eski biçim (24 karakter, denetimsiz) ve davet bağlantısı hâlâ okunur
    let plain: String = code.replace('-', "")[..24].to_string();
    assert_eq!(parse_code(&plain).unwrap(), s);
    let inv = invite_from_secret(&s);
    assert!(inv.deep_link_url.ends_with(&plain), "bağlantı 24 karakter kalmalı");
    // tek harf yanlış yazımı her konumda ve her harf için yakalanır
    let raw: Vec<char> = code.replace('-', "").chars().collect();
    for i in 0..25 {
        for c in "0123456789ABCDEFGHJKMNPQRSTVWXYZ".chars() {
            if c == raw[i] {
                continue;
            }
            let mut t = raw.clone();
            t[i] = c;
            let typed: String = t.into_iter().collect();
            let e = parse_code(&typed).unwrap_err().to_string();
            assert!(e.contains("yazım hatası"), "{i}:{c} -> {e}");
        }
    }
    // yan yana iki harfin yer değiştirmesi (farklıysa) çoğunlukla yakalanır
    let mut caught = 0;
    let mut total = 0;
    for i in 0..24 {
        if raw[i] == raw[i + 1] {
            continue;
        }
        let mut t = raw.clone();
        t.swap(i, i + 1);
        total += 1;
        if parse_code(&t.into_iter().collect::<String>()).is_err() {
            caught += 1;
        }
    }
    assert!(caught * 10 >= total * 9, "yer değiştirme {caught}/{total}");
    let (a, k) = derive_family(&s).unwrap();
    assert_eq!(derive_family(&s).unwrap(), (a, k));
    let mut t = s;
    t[0] ^= 1;
    assert_ne!(derive_family(&t).unwrap().1, k);
}

#[test]
fn create_invite_join_status_leave() {
    let (mut devs, code) = family(2, &[]);
    assert!(!family_status(&devs[1].conn).unwrap().in_family);
    let prev = family_join_preview(&devs[1].conn, &format!("asitakvimi://aile#{}", code.replace('-', ""))).unwrap();
    assert!(!prev.already_in_family && prev.fingerprint.len() == 8);
    join(&mut devs[1], &code, "Baba");
    assert!(family_create(&mut devs[1].conn, "x").is_err()); // zaten bir ailede
    let inv = family_invite(&devs[0].conn).unwrap();
    assert_eq!(inv.code, code);
    assert!(inv.deep_link_url.starts_with("asitakvimi://aile#"));
    let st0 = family_status(&devs[0].conn).unwrap();
    assert_eq!((st0.in_family, st0.device_name.as_deref()), (true, Some("Anne")));
    assert_eq!(st0.fingerprint, family_status(&devs[1].conn).unwrap().fingerprint);
    // yanlış kod başka aile
    let mut other = [0u8; 15];
    getrandom::fill(&mut other).unwrap();
    assert_ne!(family_join_preview(&devs[1].conn, &encode_code(&other)).unwrap().fingerprint, prev.fingerprint);
    family_leave(&mut devs[1].conn).unwrap();
    assert!(!family_status(&devs[1].conn).unwrap().in_family);
    assert!(family_leave(&mut devs[1].conn).is_ok());
    // ayrılınca yazmalar op üretmez
    devs[1].child("Z", "2025-01-01");
    let n: i64 = devs[1].conn.query_row("SELECT count(*) FROM ops", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 0);
}

#[test]
fn basic_sync_and_idempotence_and_out_of_order() {
    let (mut devs, code) = family(2, &[]);
    let ch = devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    let a = devs[0].dose_id(ch, "KKK", "Ek doz");
    let g = store::add_growth(devs[0].c(), ch, &GrowthInput { measured_on: "2025-06-01".into(), weight_g: Some(7000), length_mm: None, head_mm: None, note: None }, today()).unwrap();
    let (a_id, b_id) = (devs[0].id(), devs[1].id());
    // ilk dosya: her şey
    let f1 = export_bytes(&mut devs[0], Some(&b_id));
    // sonra daha fazla değişiklik
    devs[0].mark(a, "done", Some("2025-10-20"));
    let f2 = export_bytes(&mut devs[0], Some(&b_id)); // eşin vv'si değişmedi: f2 ⊇ f1
    devs[0].mark(a, "done", Some("2025-10-25"));
    store::update_growth(devs[0].c(), g.id, &GrowthInput { measured_on: "2025-06-01".into(), weight_g: Some(7100), length_mm: None, head_mm: None, note: Some("kontrol".into()) }, today()).unwrap();
    let f3 = export_bytes(&mut devs[0], Some(&b_id));
    // sırasız ve tekrarlı teslim: f3, f1, f2, f2, f3
    let r3 = deliver(&mut devs[1], &f3[0]).unwrap();
    assert!(r3.applied_ops > 0 && r3.rejected_ops == 0);
    let r1 = deliver(&mut devs[1], &f1[0]).unwrap();
    assert_eq!(r1.applied_ops, 0); // f3 ⊇ f1
    deliver(&mut devs[1], &f2[0]).unwrap();
    let again = deliver(&mut devs[1], &f2[0]).unwrap();
    assert_eq!((again.applied_ops, again.duplicate_ops > 0), (0, true));
    assert_eq!(devs[0].dump(), devs[1].dump());
    let kids = devs[1].children();
    assert_eq!(kids.len(), 1);
    let doses = store::list_doses(&devs[1].conn, kids[0].id).unwrap();
    assert_eq!(doses.len(), 20);
    let d = doses.iter().find(|x| x.dose_label == "Ek doz").unwrap();
    assert_eq!((d.status.as_str(), d.done_date.as_deref()), ("done", Some("2025-10-25")));
    assert_eq!(store::list_growth(&devs[1].conn, kids[0].id).unwrap()[0].weight_g, Some(7100));
    // geri gönderme sayacı: B'nin yerel op'u yok -> 0; A, B'nin dosyasını alınca B'nin görmediği op yok
    let back = send(&mut devs, 1, 0);
    assert_eq!(back.send_back_count, 0);
    let st = family_status(&devs[0].conn).unwrap();
    assert_eq!(st.peers.len(), 1);
    assert_eq!(st.peers[0].device_id, b_id);
    assert_eq!(st.pending_ops, 0);
    let _ = a_id;
}

#[test]
fn concurrent_same_field_converges_by_hlc_then_device() {
    let (mut devs, code) = family(2, &[]);
    let ch = devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 0, 1);
    let cid_b = devs[1].children()[0].id;
    let mk = |name: &str| ChildInput { name: name.into(), birth_date: "2025-01-10".into(), gender: Some("k".into()), color: 1, photo_path: None, country: None };
    store::update_child(devs[0].c(), ch, &mk("Defne A"), today()).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(3));
    store::update_child(devs[1].c(), cid_b, &mk("Defne B"), today()).unwrap(); // sonra: B kazanır
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    assert_eq!(devs[0].children()[0].name, "Defne B");
    assert_eq!(devs[0].dump(), devs[1].dump());
    // eşit hlc olamaz (HLC artar) ama tie-break deterministik: kimlik karşılaştırması
    assert!(("a".repeat(32), 5i64) < ("b".repeat(32), 5i64));
}

#[test]
fn delete_wins_over_concurrent_edit() {
    let (mut devs, code) = family(2, &[]);
    let ch = devs[0].child("Defne", "2025-01-10");
    let g = store::add_growth(devs[0].c(), ch, &GrowthInput { measured_on: "2025-06-01".into(), weight_g: Some(7000), length_mm: None, head_mm: None, note: None }, today()).unwrap();
    let r = store::add_reaction(devs[0].c(), ch, &ReactionInput { dose_id: None, observed_on: "2025-06-02".into(), fever_c10: Some(380), symptoms: vec![], note: None }, today()).unwrap();
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 0, 1);
    let gb = store::list_growth(&devs[1].conn, devs[1].children()[0].id).unwrap()[0].id;
    // A siler, B eşzamanlı düzenler (daha geç saatle)
    store::delete_growth(devs[0].c(), g.id).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(3));
    store::update_growth(devs[1].c(), gb, &GrowthInput { measured_on: "2025-06-01".into(), weight_g: Some(7500), length_mm: None, head_mm: None, note: None }, today()).unwrap();
    let res = send(&mut devs, 1, 0);
    assert!(res.delete_wins >= 1, "{res:?}");
    send(&mut devs, 0, 1);
    for d in &devs {
        assert!(store::list_growth(&d.conn, d.children()[0].id).unwrap().is_empty());
    }
    assert_eq!(devs[0].dump(), devs[1].dump());
    // silinen satır geç gelen eski bir dosyayla dirilmez
    let stale = export_bytes(&mut devs[1], None);
    deliver(&mut devs[0], &stale[0]).unwrap();
    assert!(store::list_growth(&devs[0].conn, ch).unwrap().is_empty());
    let _ = r;
    // çocuk silme alt kayıtları da siler
    store::delete_child(devs[0].c(), ch).unwrap();
    send(&mut devs, 0, 1);
    assert!(devs[1].children().is_empty());
    let n: i64 = devs[1].conn.query_row("SELECT (SELECT count(*) FROM doses)+(SELECT count(*) FROM reactions)", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 0);
    assert_eq!(devs[0].dump(), devs[1].dump());
}

#[test]
fn clock_skew_does_not_break_ordering() {
    // B bir gün ileride, C bir saat geride
    let (mut devs, code) = family(3, &[0, 86_400_000, -3_600_000]);
    let ch = devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    join(&mut devs[2], &code, "Babaanne");
    send(&mut devs, 0, 1);
    send(&mut devs, 0, 2);
    let ek = |d: &Dev| {
        let c = d.children()[0].id;
        d.dose_id(c, "KKK", "Ek doz")
    };
    let (ea, eb, ec) = (ek(&devs[0]), ek(&devs[1]), ek(&devs[2]));
    devs[1].mark(eb, "done", Some("2025-10-01")); // B (+1 gün)
    send(&mut devs, 1, 2);
    // C (geride) B'nin op'unu gördükten sonra düzenler: HLC ilerlediği için C kazanmalı
    devs[2].mark(ec, "done", Some("2025-10-02"));
    send(&mut devs, 2, 1);
    send(&mut devs, 1, 0);
    send(&mut devs, 2, 0);
    for d in &devs {
        let c = d.children()[0].id;
        let x = store::list_doses(&d.conn, c).unwrap().into_iter().find(|x| x.dose_label == "Ek doz").unwrap();
        assert_eq!(x.done_date.as_deref(), Some("2025-10-02"));
    }
    let _ = (ch, ea);
    assert_eq!(devs[0].dump(), devs[2].dump());
    assert_eq!(devs[1].dump(), devs[2].dump());
    // saat ileri cihazın hlc'si ms*65536 ölçeğinde bir gün ileride
    let h: i64 = state_i64(&devs[1].conn, "hlc").unwrap();
    assert!(h > (chrono::Utc::now().timestamp_millis() + 80_000_000) * 65536);
}

#[test]
fn child_match_proposal_and_catalog_uid_merge() {
    let (mut devs, code) = family(2, &[]);
    // İki telefonda da aynı çocuk ayrı ayrı girilmiş (farklı uid'ler)
    let a = devs[0].child("Defne Yılmaz", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    let b = devs[1].child("  defne yilmaz ", "2025-01-10");
    let a_ek = devs[0].dose_id(a, "KKK", "Ek doz");
    let b_bcg = devs[1].dose_id(b, "BCG", "1. doz");
    devs[0].mark(a_ek, "done", Some("2025-10-20"));
    devs[1].mark(b_bcg, "done", Some("2025-03-15"));
    // A -> B: B eşleşme önerisi alır, çocuk onaysız birleşmez
    let (ai, bi) = (devs[0].id(), devs[1].id());
    let files = export_bytes(&mut devs[0], Some(&bi));
    let pv = {
        let f = open_file(&devs[1].conn, &files[0]).unwrap();
        apply::preview(&devs[1].conn, &f, today()).unwrap()
    };
    assert_eq!(pv.proposals.len(), 1);
    assert_eq!(pv.proposals[0].local_child_id, b);
    assert!(pv.lines.iter().any(|l| l.contains("Yeni çocuk: Defne Yılmaz")), "{:?}", pv.lines);
    let r = deliver(&mut devs[1], &files[0]).unwrap();
    assert_eq!(r.proposals.len(), 1);
    assert_eq!(devs[1].children().len(), 1); // ayrı çocuk oluşmadı
    assert_eq!(family_status(&devs[1].conn).unwrap().pending_matches.len(), 1);
    // onay
    let incoming = r.proposals[0].incoming_uid.clone();
    let dir = devs[1].dir.clone();
    let r2 = apply::confirm_match(devs[1].c(), &incoming, true, &dir, today()).unwrap();
    assert!(r2.proposals.is_empty() && r2.pending_rows == 0, "{r2:?}");
    assert_eq!(devs[1].children().len(), 1);
    // B -> A, sonra tekrar
    let bf = export_bytes(&mut devs[1], Some(&ai));
    let ra = deliver(&mut devs[0], &bf[0]).unwrap();
    assert!(ra.proposals.is_empty(), "{ra:?}");
    send(&mut devs, 0, 1);
    assert_eq!(devs[0].children().len(), 1);
    assert_eq!(devs[0].dump(), devs[1].dump());
    for d in &devs {
        let c = d.children()[0].id;
        let doses = store::list_doses(&d.conn, c).unwrap();
        assert_eq!(doses.len(), 20); // katalog dozları birleşti, kopya yok
        let st = |l: &str, c2: &str| doses.iter().find(|x| x.vaccine_code == c2 && x.dose_label == l).unwrap().status.clone();
        assert_eq!(st("Ek doz", "KKK"), "done");
        assert_eq!(st("1. doz", "BCG"), "done");
    }
    // uid'ler iki tarafta aynı ve küçük olan kazandı
    let ua: Vec<String> = devs[0].dump().keys().cloned().collect();
    let ub: Vec<String> = devs[1].dump().keys().cloned().collect();
    assert_eq!(ua, ub);
    // "ayrı tut" kararı: çocuk ayrı oluşur
    let (mut d2, code2) = family(2, &[]);
    d2[0].child("Ali", "2024-05-05");
    join(&mut d2[1], &code2, "Baba");
    d2[1].child("Ali", "2024-05-05");
    let bi2 = d2[1].id();
    let f = export_bytes(&mut d2[0], Some(&bi2));
    let r = deliver(&mut d2[1], &f[0]).unwrap();
    let dir2 = d2[1].dir.clone();
    apply::confirm_match(d2[1].c(), &r.proposals[0].incoming_uid.clone(), false, &dir2, today()).unwrap();
    assert_eq!(d2[1].children().len(), 2);
}

#[test]
fn catchup_schedule_identical_on_both_sides() {
    let (mut devs, code) = family(2, &[]);
    let ch = devs[0].child("Defne", "2025-01-31");
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 0, 1);
    // A: altılı 1. doz çok geç yapıldı -> 2., 3. doz ve (zincirle) rapel kayar
    let a1 = devs[0].dose_id(ch, "ALTILI", "1. doz");
    devs[0].mark(a1, "done", Some("2025-08-15"));
    let a2 = devs[0].dose_id(ch, "ALTILI", "2. doz");
    let due_a = store::get_dose(&devs[0].conn, a2).unwrap();
    assert_eq!(due_a.due_date, "2025-09-12");
    send(&mut devs, 0, 1);
    let cb = devs[1].children()[0].id;
    let b2 = devs[1].dose_id(cb, "ALTILI", "2. doz");
    let due_b = store::get_dose(&devs[1].conn, b2).unwrap();
    assert_eq!((due_b.due_date.as_str(), due_b.shifted), ("2025-09-12", true));
    assert_eq!(devs[0].dump(), devs[1].dump());
    // vade op olarak GÖNDERİLMEZ (katalog, planlı): ops içinde due_date yok
    let n: i64 = devs[0].conn.query_row("SELECT count(*) FROM ops WHERE field='due_date' AND tbl='doses'", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 0);
    // geri alma de yayılır
    devs[1].mark(b2, "done", Some("2025-09-20")); // B 2. dozu yaptı
    devs[0].mark(a1, "planned", None); // A 1. dozu geri aldı (eşzamanlı)
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    assert_eq!(devs[0].dump(), devs[1].dump());
}

#[test]
fn wrong_family_corrupt_and_future_files_rejected() {
    let (mut devs, code) = family(2, &[]);
    let ch = devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    let bi = devs[1].id();
    let good = export_bytes(&mut devs[0], Some(&bi)).remove(0);
    // başka aile
    let (mut other, _) = family(1, &[]);
    other[0].child("Z", "2025-01-01");
    let e = deliver(&mut other[0], &good).unwrap_err();
    assert!(e.to_string().contains("başka bir aileye"), "{e}");
    // bozuk / kesik / saçma
    let before = devs[1].dump();
    let mut bad = good.clone();
    let n = bad.len();
    bad[n - 3] ^= 0x55;
    assert!(deliver(&mut devs[1], &bad).unwrap_err().to_string().contains("bozuk"));
    assert!(deliver(&mut devs[1], &good[..40]).is_err());
    assert!(deliver(&mut devs[1], b"merhaba dunya, bu bir dosya degil").is_err());
    let mut hdr = good.clone();
    hdr[0] = b'X';
    assert!(deliver(&mut devs[1], &hdr).is_err());
    let mut newer = good.clone();
    newer[8] = 9; // sürüm
    assert!(deliver(&mut devs[1], &newer).unwrap_err().to_string().contains("daha yeni"));
    // başlık kurcalama (aile kimliği) -> kimlik uyuşmaz
    let mut tam = good.clone();
    tam[12] ^= 1;
    assert!(deliver(&mut devs[1], &tam).is_err());
    assert_eq!(devs[1].dump(), before);
    assert!(devs[1].children().is_empty());
    // kendi dosyası
    let mine = export_bytes(&mut devs[0], None).remove(0);
    assert!(deliver(&mut devs[0], &mine).unwrap_err().to_string().contains("bu telefondan"));
    // şema yeni: aynı anahtarla elle üretilmiş dosya
    let (id, key) = family_keys(&devs[0].conn).unwrap();
    let mk = |schema: i64, ops: Vec<Op>| {
        let f = SyncFile { from: hex(&[7u8; 16]), from_name: "X".into(), created: "".into(), vv_sender: Vv::new(), ops, blobs: BTreeMap::new(), aliases: vec![], app: "9.9.9".into(), schema, ..Default::default() };
        seal(&id, &key, &serde_json::to_vec(&f).unwrap()).unwrap()
    };
    assert!(deliver(&mut devs[1], &mk(crate::db::LATEST_VERSION + 1, vec![])).unwrap_err().to_string().contains("daha yeni"));
    // geçersiz op'lar tek tek reddedilir, dosya kabul edilir
    let evil = |t: &str, f: &str, v: Value| Op { d: hex(&[7u8; 16]), s: 1, h: 5, t: t.into(), r: hex(&[9u8; 16]), f: f.into(), v };
    let ops = vec![
        evil("children", "name", json!("İyi çocuk")),
        evil("children", "hack; DROP", json!("x")),
        evil("nowhere", "name", json!("x")),
        Op { s: 0, ..evil("children", "name", json!("x")) },
        Op { r: "zzz".into(), s: 2, ..evil("children", "name", json!("x")) },
        Op { s: 3, ..evil("children", "name", json!({"a": 1})) },
    ];
    let r = deliver(&mut devs[1], &mk(3, ops)).unwrap();
    assert_eq!(r.rejected_ops, 5);
    assert_eq!(r.applied_ops, 1);
    // satır düzeyinde geçersiz içerik (tarih saçma) satırı reddeder, çökmez
    let ops = vec![
        Op { d: hex(&[8u8; 16]), s: 1, h: 9, t: "children".into(), r: hex(&[3u8; 16]), f: "name".into(), v: json!("Ali") },
        Op { d: hex(&[8u8; 16]), s: 2, h: 9, t: "children".into(), r: hex(&[3u8; 16]), f: "birth_date".into(), v: json!("31-31-2020") },
    ];
    let r = deliver(&mut devs[1], &mk(3, ops)).unwrap();
    assert_eq!(r.rejected_rows, 1);
    assert!(devs[1].children().is_empty());
    let _ = ch;
}

#[test]
fn partial_data_waits_in_pending_until_parent_arrives() {
    let (mut devs, code) = family(2, &[]);
    let ch = devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    let g = store::add_growth(devs[0].c(), ch, &GrowthInput { measured_on: "2025-06-01".into(), weight_g: Some(7000), length_mm: None, head_mm: None, note: None }, today()).unwrap();
    let bi = devs[1].id();
    let full = export_bytes(&mut devs[0], Some(&bi)).remove(0);
    let f = open_file(&devs[1].conn, &full).unwrap();
    // yalnızca büyüme op'ları (çocuk op'ları olmadan)
    let (id, key) = family_keys(&devs[0].conn).unwrap();
    let only = |keep: &dyn Fn(&Op) -> bool| {
        let mut x = f.clone();
        x.ops.retain(|o| keep(o));
        seal(&id, &key, &serde_json::to_vec(&x).unwrap()).unwrap()
    };
    let r = deliver(&mut devs[1], &only(&|o| o.t == "growth")).unwrap();
    assert!(r.pending_rows >= 1);
    assert!(devs[1].children().is_empty());
    // ebeveyn gelince bekleyen satır uygulanır
    let r = deliver(&mut devs[1], &only(&|o| o.t != "growth")).unwrap();
    assert_eq!(r.pending_rows, 0, "{r:?}");
    assert_eq!(store::list_growth(&devs[1].conn, devs[1].children()[0].id).unwrap().len(), 1);
    let _ = g;
}

fn jpeg_bytes(tag: u64) -> Vec<u8> {
    let mut v = vec![0xFF, 0xD8, 0xFF, 0xE0];
    v.extend_from_slice(&tag.to_le_bytes());
    v.extend_from_slice(&[0xFF, 0xD9]);
    v
}

fn add_photo(d: &mut Dev, child: i64, kind: &str, dose: Option<i64>, tag: u64) -> i64 {
    let main = jpeg_bytes(tag);
    let sync = jpeg_bytes(tag + 1_000_000);
    let dir = d.dir.clone();
    let files = store::PhotoFiles {
        sha256: photos::sha256_hex(&main),
        file_name: photos::write_new(&dir, &main).unwrap(),
        sync_file_name: photos::write_new(&dir, &sync).unwrap(),
    };
    let (p, replaced) = store::add_photo(d.c(), child, kind, dose, Some("2025-06-01"), &files, today()).unwrap();
    photos::remove_files(&dir, &replaced);
    p.id
}

#[test]
fn photos_sync_blob_once_and_delete() {
    let (mut devs, code) = family(2, &[]);
    let ch = devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    let dose = devs[0].dose_id(ch, "BCG", "1. doz");
    let p1 = add_photo(&mut devs[0], ch, "etiket", Some(dose), 1);
    add_photo(&mut devs[0], ch, "kart", None, 2);
    let bi = devs[1].id();
    let f1 = export_bytes(&mut devs[0], Some(&bi));
    let file = open_file(&devs[1].conn, &f1[0]).unwrap();
    assert_eq!(file.blobs.len(), 2);
    deliver(&mut devs[1], &f1[0]).unwrap();
    // alıcıda eşitleme kopyası hem ana hem eşitleme dosyası
    let cb = devs[1].children()[0].id;
    let ph = store::list_photos(&devs[1].conn, cb).unwrap();
    assert_eq!(ph.len(), 2);
    assert!(ph.iter().all(|p| p.file_name == p.sync_file_name));
    let et = ph.iter().find(|p| p.kind == "etiket").unwrap();
    assert_eq!(et.dose_id, Some(devs[1].dose_id(cb, "BCG", "1. doz")));
    assert_eq!(photos::read_file(&devs[1].dir, &et.file_name).unwrap(), jpeg_bytes(1 + 1_000_000));
    // teslim bildirilene (eşin dosyası) kadar görüntü yeniden gönderilir; bildirince bir daha taşınmaz
    let f2 = export_bytes(&mut devs[0], Some(&bi));
    assert_eq!(open_file(&devs[1].conn, &f2[0]).unwrap().blobs.len(), 2);
    send(&mut devs, 1, 0);
    let f2 = export_bytes(&mut devs[0], Some(&bi));
    assert_eq!(open_file(&devs[1].conn, &f2[0]).unwrap().blobs.len(), 0);
    assert_eq!(devs[0].dump(), devs[1].dump());
    // silme: iki taraftan da dosyalar gider
    store::delete_photo(devs[0].c(), p1).map(|f| photos::remove_files(&devs[0].dir, &f)).unwrap();
    send(&mut devs, 0, 1);
    assert_eq!(store::list_photos(&devs[1].conn, cb).unwrap().len(), 1);
    assert!(photos::read_file(&devs[1].dir, &et.file_name).is_err());
    assert_eq!(devs[0].dump(), devs[1].dump());
}

#[test]
fn profile_photo_conflict_lww() {
    let (mut devs, code) = family(2, &[]);
    let ch = devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 0, 1);
    let cb = devs[1].children()[0].id;
    add_photo(&mut devs[0], ch, "profil", None, 10);
    std::thread::sleep(std::time::Duration::from_millis(3));
    add_photo(&mut devs[1], cb, "profil", None, 20); // sonra: B'nin profili kazanır
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    send(&mut devs, 0, 1);
    for d in &devs {
        let c = d.children()[0].id;
        let l = store::list_photos(&d.conn, c).unwrap();
        assert_eq!(l.len(), 1, "{:?}", l);
        assert_eq!(l[0].sha256, photos::sha256_hex(&jpeg_bytes(20)));
    }
    assert_eq!(devs[0].dump(), devs[1].dump());
    // tek dosya kaldı (kaybeden silindi)
    let n = std::fs::read_dir(&devs[0].dir).map(|r| r.count()).unwrap_or(0);
    assert_eq!(n, 1); // kaybeden silindi; kazananın tek dosyası (ana = eşitleme kopyası)
}

// ---------- rastgele yakınsama (fuzz) ----------

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn rand_date(r: &mut Rng) -> String {
    // 2025-02-01 .. ~2026-06 (doğumdan sonra, bugünden önce)
    let base = NaiveDate::from_ymd_opt(2025, 2, 1).unwrap();
    crate::validate::iso(base + chrono::Duration::days(r.below(480) as i64))
}

fn random_action(d: &mut Dev, r: &mut Rng, tag: &mut u64) {
    let kids = d.children();
    if kids.is_empty() {
        d.child("Yeni", "2025-01-10");
        return;
    }
    let kid = &kids[r.below(kids.len())];
    match r.below(16) {
        0..=3 => {
            let doses = store::list_doses(&d.conn, kid.id).unwrap();
            let x = &doses[r.below(doses.len())];
            let (st, done, due) = match r.below(5) {
                0 => ("planned", None, None),
                1 => ("postponed", None, Some(rand_date(r))),
                2 => ("skipped", None, None),
                _ => ("done", Some(rand_date(r)), None),
            };
            let u = DoseUpdate { status: st.into(), done_date: done, due_date: due, place: Some(format!("yer{}", r.below(3))), lot_no: None, note: None };
            let _ = store::update_dose(d.c(), x.id, &u, today());
        }
        4 => {
            let _ = store::add_growth(d.c(), kid.id, &GrowthInput { measured_on: rand_date(r), weight_g: Some(3000 + r.below(9000) as i64), length_mm: None, head_mm: Some(350 + r.below(100) as i64), note: None }, today());
        }
        5 => {
            let l = store::list_growth(&d.conn, kid.id).unwrap();
            if !l.is_empty() {
                let g = &l[r.below(l.len())];
                if r.below(2) == 0 {
                    let _ = store::delete_growth(d.c(), g.id);
                } else {
                    let _ = store::update_growth(d.c(), g.id, &GrowthInput { measured_on: g.measured_on.clone(), weight_g: Some(4000 + r.below(5000) as i64), length_mm: g.length_mm, head_mm: g.head_mm, note: Some(format!("n{}", r.below(5))) }, today());
                }
            }
        }
        6 => {
            let doses = store::list_doses(&d.conn, kid.id).unwrap();
            let dose = if r.below(2) == 0 { Some(doses[r.below(doses.len())].id) } else { None };
            let _ = store::add_reaction(d.c(), kid.id, &ReactionInput { dose_id: dose, observed_on: rand_date(r), fever_c10: Some(370 + r.below(30) as i64), symptoms: vec!["ates".into()], note: None }, today());
        }
        7 => {
            let l = store::list_reactions(&d.conn, kid.id).unwrap();
            if !l.is_empty() {
                let x = &l[r.below(l.len())];
                if r.below(2) == 0 {
                    let _ = store::delete_reaction(d.c(), x.id);
                } else {
                    let _ = store::update_reaction(d.c(), x.id, &ReactionInput { dose_id: x.dose_id, observed_on: x.observed_on.clone(), fever_c10: Some(380 + r.below(20) as i64), symptoms: vec!["kusma".into()], note: Some("x".into()) }, today());
                }
            }
        }
        8 => {
            let mk = ChildInput { name: format!("Ad{}", r.below(4)), birth_date: kid.birth_date.clone(), gender: kid.gender.clone(), color: r.below(16) as i64, photo_path: None, country: None };
            let _ = store::update_child(d.c(), kid.id, &mk, today());
        }
        9 => {
            *tag += 1;
            let kind = ["kart", "profil", "kart"][r.below(3)];
            add_photo(d, kid.id, kind, None, *tag);
        }
        10 => {
            let l = store::list_photos(&d.conn, kid.id).unwrap();
            if !l.is_empty() {
                let p = &l[r.below(l.len())];
                let files = store::delete_photo(d.c(), p.id).unwrap();
                photos::remove_files(&d.dir.clone(), &files);
            }
        }
        11 => {
            let _ = store::add_custom_dose(d.c(), kid.id, &store::CustomDoseInput { name: format!("Özel{}", r.below(3)), dose_label: "1. doz".into(), due_date: rand_date(r), note: None });
        }
        12 => {
            let k = store::add_contact(d.c(), &store::ContactInput { name: format!("Dr {}", r.below(5)), role: "diger".into(), phone: None, email: None, note: None });
            if let Ok(k) = k {
                if r.below(2) == 0 {
                    let _ = store::set_child_doctor(d.c(), kid.id, Some(k.id));
                }
            }
        }
        13 => {
            let l = store::list_contacts(&d.conn).unwrap();
            if !l.is_empty() {
                let _ = store::delete_contact(d.c(), l[r.below(l.len())].id);
            }
        }
        14 => {
            if kids.len() > 1 && r.below(4) == 0 {
                let files = store::photo_files_of_child(&d.conn, kid.id).unwrap();
                let _ = store::delete_child(d.c(), kid.id);
                photos::remove_files(&d.dir.clone(), &files);
            }
        }
        _ => {
            let doses = store::list_doses(&d.conn, kid.id).unwrap();
            let x = doses.iter().find(|x| x.vaccine_code == "ALTILI" && x.dose_label == "1. doz").unwrap();
            let u = DoseUpdate { status: "done".into(), done_date: Some(rand_date(r)), due_date: None, place: None, lot_no: None, note: Some(format!("not{}", r.below(4))) };
            let _ = store::update_dose(d.c(), x.id, &u, today());
        }
    }
}

fn fuzz_once(seed: u64) {
    let mut r = Rng(seed | 1);
    let (mut devs, code) = family(3, &[0, 86_400_000, -3_600_000]);
    devs[0].child("Ayşe", "2025-01-10");
    devs[0].child("Mehmet", "2025-03-20");
    join(&mut devs[1], &code, "Baba");
    join(&mut devs[2], &code, "Babaanne");
    send(&mut devs, 0, 1);
    send(&mut devs, 0, 2);
    let mut tag = seed * 1000;
    for step in 0..70 {
        let i = r.below(3);
        random_action(&mut devs[i], &mut r, &mut tag);
        if step % 3 == 0 {
            let (a, b) = (r.below(3), r.below(3));
            if a != b {
                send(&mut devs, a, b);
                if r.below(3) == 0 {
                    send(&mut devs, a, b); // tekrarlı teslim
                }
            }
        }
    }
    // Herkes herkese birkaç tur gönderir
    for _round in 0..3 {
        for a in 0..3 {
            for b in 0..3 {
                if a != b {
                    send(&mut devs, a, b);
                }
            }
        }
    }
    let d0 = devs[0].dump();
    assert_eq!(d0, devs[1].dump(), "seed {seed}: 0 != 1");
    assert_eq!(d0, devs[2].dump(), "seed {seed}: 0 != 2");
    for d in &devs {
        // bekleyen satır kalmamalı ve kimse bir şey görmemiş olmamalı
        let p: i64 = d.conn.query_row("SELECT count(*) FROM pending_ops", [], |r| r.get(0)).unwrap();
        assert_eq!(p, 0, "seed {seed}");
        assert_eq!(family_status(&d.conn).unwrap().pending_ops, 0, "seed {seed}");
        // tek profil
        for c in d.children() {
            let n = store::list_photos(&d.conn, c.id).unwrap().iter().filter(|p| p.kind == "profil").count();
            assert!(n <= 1);
        }
    }
    for d in &devs {
        let _ = std::fs::remove_dir_all(&d.dir);
    }
}

#[test]
fn randomized_convergence_three_devices() {
    for seed in 1..=12u64 {
        fuzz_once(seed * 7919);
    }
}

#[test]
fn restore_rebuilds_log_and_leave_clears() {
    let (mut devs, code) = family(2, &[]);
    devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 0, 1);
    // yedek geri yükleme aile durumunu silmez ve günlüğü yeniden kurar
    let dir = devs[0].dir.clone();
    let bytes = crate::backup::export(&devs[0].conn, "guclu-parola", crate::backup::KdfParams { m_kib: 64, t: 1, p: 1 }, &dir).unwrap();
    let before = devs[0].id();
    crate::backup::import(&mut devs[0].conn, &bytes, "guclu-parola", today(), &dir).unwrap();
    assert!(in_family(&devs[0].conn));
    assert_ne!(devs[0].id(), before);
    let n: i64 = devs[0].conn.query_row("SELECT count(*) FROM ops", [], |r| r.get(0)).unwrap();
    assert!(n > 20);
    // geri yüklenen veri eşe gider ve uid'ler korunduğu için kopya oluşmaz
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    assert_eq!(devs[0].children().len(), 1);
    assert_eq!(devs[1].children().len(), 1);
    assert_eq!(devs[0].dump(), devs[1].dump());
}

// ================= Bağımsız inceleme regresyon testleri =================
fn st_of(d: &Dev, code: &str, label: &str) -> Vec<(String, Option<String>, Option<String>)> {
    let mut out = vec![];
    for c in d.children() {
        for x in store::list_doses(&d.conn, c.id).unwrap() {
            if x.vaccine_code == code && x.dose_label == label {
                out.push((x.status.clone(), x.done_date.clone(), x.lot_no.clone()));
            }
        }
    }
    out
}

fn deliver_merge(devs: &mut [Dev], i: usize, j: usize) {
    let r = send(devs, i, j);
    for p in r.proposals {
        let dir = devs[j].dir.clone();
        let _ = apply::confirm_match(devs[j].c(), &p.incoming_uid, true, &dir, today());
    }
    // any left
    loop {
        let pm = family_status(&devs[j].conn).unwrap().pending_matches;
        if pm.is_empty() { break; }
        let dir = devs[j].dir.clone();
        apply::confirm_match(devs[j].c(), &pm[0].incoming_uid, true, &dir, today()).unwrap();
    }
}

#[test]
fn rv1_fresh_joiner_defaults_overwrite_real_records() {
    let mut devs = vec![Dev::new("m", 0), Dev::new("f", 0)];
    // Mom: long-time user, records BCG as done with lot no.
    let a = devs[0].child("Defne", "2025-01-10");
    let a_bcg = devs[0].dose_id(a, "BCG", "1. doz");
    let u = DoseUpdate { status: "done".into(), done_date: Some("2025-03-15".into()), due_date: None, place: None, lot_no: Some("LOT123".into()), note: None };
    store::update_dose(devs[0].c(), a_bcg, &u, today()).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(2100));
    // Dad: installs later, adds same child (all planned), then family
    devs[1].child("Defne", "2025-01-10");
    let code = family_create(devs[0].c(), "Anne").unwrap().code;
    join(&mut devs[1], &code, "Baba");
    deliver_merge(&mut devs, 0, 1);
    deliver_merge(&mut devs, 1, 0);
    deliver_merge(&mut devs, 0, 1);
    for d in &devs {
        let v = st_of(d, "BCG", "1. doz");
        assert_eq!(v.len(), 1);
        assert_eq!((v[0].0.as_str(), v[0].2.as_deref()), ("done", Some("LOT123")), "anne kaydı kayboldu");
    }
    assert_eq!(devs[0].dump(), devs[1].dump());
}

#[test]
fn rv2_blob_marked_sent_before_delivery() {
    let (mut devs, code) = family(2, &[]);
    let a = devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    add_photo(&mut devs[0], a, "kart", None, 7);
    let bid = devs[1].id();
    let lost = export_bytes(&mut devs[0], Some(&bid)); // share sheet cancelled / file never opened
    drop(lost);
    let r = send(&mut devs, 0, 1);
    let n: i64 = devs[1].conn.query_row("SELECT count(*) FROM photos", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 1, "kaybolan dosyadan sonra görüntü yeniden gönderilmeli (bekleyen: {})", r.pending_rows);
    assert_eq!(devs[0].dump(), devs[1].dump());
}


#[test]
fn rv3_three_devices_independent_same_child() {
    for round in 0..48 {
        let mut rng = Rng(0xC0FFEE + round);
        let mut devs = vec![Dev::new("a", 0), Dev::new("b", 0), Dev::new("c", 0)];
        for d in devs.iter_mut() {
            d.child("Ali", "2024-05-05");
        }
        let code = family_create(devs[0].c(), "Anne").unwrap().code;
        join(&mut devs[1], &code, "Baba");
        join(&mut devs[2], &code, "Nine");
        let mut seq = vec![];
        for _ in 0..(2 + rng.below(5)) {
            let i = rng.below(3);
            let mut j = rng.below(3);
            if i == j {
                j = (j + 1) % 3;
            }
            seq.push((i, j));
        }
        // Not: ara yolda ad değiştirmek (Ali -> Ali Can) henüz eşleşmemiş üçüncü kopyayı yasal olarak
        // ayrı bırakır (eşleştirme ad + doğum tarihine bakar); bu yüzden burada yeniden adlandırma yok.
        for (i, j) in seq.iter() {
            deliver_merge(&mut devs, *i, *j);
        }
        for _ in 0..3 {
            for (i, j) in [(0, 1), (1, 2), (2, 0), (0, 2), (2, 1), (1, 0)] {
                deliver_merge(&mut devs, i, j);
            }
        }
        let counts: Vec<usize> = devs.iter().map(|d| d.children().len()).collect();
        let doses: Vec<usize> = devs.iter().map(|d| d.children().iter().map(|c| store::list_doses(&d.conn, c.id).unwrap().len()).sum()).collect();
        assert_eq!(counts, vec![1, 1, 1], "tur {round} seq {seq:?}");
        assert_eq!(doses, vec![20, 20, 20], "tur {round} seq {seq:?}");
        assert!(devs[0].dump() == devs[1].dump() && devs[1].dump() == devs[2].dump(), "tur {round} seq {seq:?}");
    }
}

/// rw6: üç telefon da aynı çocuğu önceden girmiş; eşleştirmeler farklı sıralarla yayılır (takma ad zincirleri).
#[test]
fn rw6_three_phones_same_child_alias_chains_converge() {
    for round in 0..48 {
        let mut devs = vec![Dev::new("a", 0), Dev::new("b", 0), Dev::new("c", 0)];
        for d in devs.iter_mut() {
            d.child("Ali", "2024-05-05");
        }
        let code = family_create(devs[0].c(), "Anne").unwrap().code;
        join(&mut devs[1], &code, "Baba");
        join(&mut devs[2], &code, "Nine");
        let seq: Vec<(usize, usize)> = match round % 3 {
            0 => vec![(0, 1), (1, 2)],
            1 => vec![(1, 2), (1, 2), (0, 1), (1, 2), (0, 2), (2, 0)],
            _ => vec![(2, 1), (1, 0), (0, 2), (2, 1)],
        };
        for (i, j) in &seq {
            deliver_merge(&mut devs, *i, *j);
        }
        for _ in 0..3 {
            for (i, j) in [(0, 1), (1, 2), (2, 0), (0, 2), (2, 1), (1, 0)] {
                deliver_merge(&mut devs, i, j);
            }
        }
        let counts: Vec<usize> = devs.iter().map(|d| d.children().len()).collect();
        assert_eq!(counts, vec![1, 1, 1], "tur {round}");
        assert!(devs[0].dump() == devs[1].dump() && devs[1].dump() == devs[2].dump(), "tur {round}");
        // takma ad zincirleri düz: her eski uid doğrudan kanonik uid'yi gösterir
        for d in &devs {
            let mut st = d.conn.prepare("SELECT old_uid,new_uid FROM uid_alias").unwrap();
            let rows: Vec<(String, String)> = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(|x| x.unwrap()).collect();
            for (o, n) in rows {
                assert!(n < o, "küçük uid kazanmalı");
                assert_eq!(apply::canon(&d.conn, &o).unwrap(), n);
                assert_eq!(apply::canon(&d.conn, &n).unwrap(), n);
            }
        }
    }
}

#[test]
fn alias_chain_resolution_rejects_cycles_and_selfs() {
    let c = open_memory();
    let u = |n: u8| hex(&[n; 16]);
    let (a, b, cc) = (u(1), u(2), u(3));
    assert_eq!(apply::add_alias(&c, &cc, &b).unwrap(), Some(b.clone()));
    // b zaten cc'nin kanoniği; (b -> a) eklenince cc de doğrudan a'yı göstermeli
    assert_eq!(apply::add_alias(&c, &b, &a).unwrap(), Some(a.clone()));
    assert_eq!(apply::canon(&c, &cc).unwrap(), a);
    let direct: String = c.query_row("SELECT new_uid FROM uid_alias WHERE old_uid=?1", [&cc], |r| r.get(0)).unwrap();
    assert_eq!(direct, a);
    // kendine, döngüye, tekrara izin yok
    assert_eq!(apply::add_alias(&c, &a, &a).unwrap(), None);
    assert_eq!(apply::add_alias(&c, &a, &cc).unwrap(), None);
    assert_eq!(apply::add_alias(&c, &cc, &b).unwrap(), None);
    // ters yönlü çift: küçük uid yine kazanır
    let (x, y) = (u(9), u(8));
    assert_eq!(apply::add_alias(&c, &y, &x).unwrap(), Some(y.clone()));
    // bozuk (eski) uzun zincir sınırlı izlenir ve döngüde takılmaz
    for i in 0..40u8 {
        c.execute("INSERT OR REPLACE INTO uid_alias(old_uid,new_uid) VALUES(?1,?2)", params![u(100 + i), u(101 + i)]).unwrap();
    }
    c.execute("INSERT OR REPLACE INTO uid_alias(old_uid,new_uid) VALUES(?1,?2)", params![u(140), u(100)]).unwrap();
    assert!(apply::canon(&c, &u(100)).is_ok());
}

#[test]
fn rv4_hlc_max_poison_is_rejected() {
    let (mut devs, code) = family(2, &[]);
    let a = devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    let uid = devs[0].children()[0].uid.clone();
    let bid = devs[1].id();
    let seq: i64 = devs[1].conn.query_row("SELECT coalesce(max(seq),0) FROM ops WHERE device_id=?1", [&bid], |r| r.get(0)).unwrap();
    let op = |h: i64, s: i64, v: &str| Op { d: bid.clone(), s, h, t: "children".into(), r: uid.clone(), f: "name".into(), v: json!(v) };
    let near = (chrono::Utc::now().timestamp_millis() + 3_600_000) * 65536; // 1 saat ileri: kabul
    let f = SyncFile {
        from: bid.clone(),
        from_name: "Baba".into(),
        created: "x".into(),
        ops: vec![op(i64::MAX, seq + 1, "Poison"), op(near, seq + 2, "Defne Yeni")],
        app: "x".into(),
        schema: crate::db::LATEST_VERSION,
        ..Default::default()
    };
    let dir = devs[0].dir.clone();
    let r = apply::apply(devs[0].c(), &f, &dir, today()).unwrap();
    assert_eq!((r.rejected_ops, r.applied_ops), (1, 1));
    assert!(state_i64(&devs[0].conn, "hlc").unwrap() < i64::MAX / 2);
    assert_eq!(devs[0].children()[0].name, "Defne Yeni");
    let pv = apply::preview(&devs[0].conn, &f, today()).unwrap();
    assert_eq!(pv.invalid_ops, 1);
    // sonraki yerel yazma taşmaz/paniklemez
    let c = devs[0].children()[0].clone();
    let inp = ChildInput { name: "Defne Son".into(), birth_date: c.birth_date.clone(), gender: c.gender.clone(), color: c.color, photo_path: None, country: None };
    assert_eq!(store::update_child(devs[0].c(), a, &inp, today()).unwrap().name, "Defne Son");
    // taşma korumalı HLC: saklı değer i64::MAX olsa bile artış taşmaz
    set_state(&devs[0].conn, "hlc", &i64::MAX.to_string()).unwrap();
    assert_eq!(next_hlc(&devs[0].conn).unwrap(), i64::MAX);
}

#[test]
fn rv5_device_rollback_reuses_seq_recovers() {
    let (mut devs, code) = family(2, &[]);
    let a = devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    // A telefonunun "yedeği" (işletim sistemi yedeği / cihaz aktarımı)
    let aid = devs[0].id();
    let saved_seq = get_state(&devs[0].conn, "seq").unwrap().unwrap();
    let bcg = devs[0].dose_id(a, "BCG", "1. doz");
    devs[0].mark(bcg, "done", Some("2025-03-15"));
    send(&mut devs, 0, 1);
    // A yedekten döner: durum geri alınır
    devs[0].conn.execute("DELETE FROM ops WHERE device_id=?1 AND seq>?2", params![aid, saved_seq.parse::<i64>().unwrap()]).unwrap();
    devs[0].conn.execute("UPDATE doses SET status='planned', done_date=NULL WHERE id=?1", [bcg]).unwrap();
    set_state(&devs[0].conn, "seq", &saved_seq).unwrap();
    // geri dönen telefonda yeni iş: aynı (cihaz, seq) çiftleri yeniden kullanılır
    let kpa = devs[0].dose_id(a, "KPA", "1. doz");
    devs[0].mark(kpa, "done", Some("2025-03-16"));
    for _ in 0..3 {
        send(&mut devs, 0, 1);
        send(&mut devs, 1, 0);
    }
    assert_ne!(devs[0].id(), aid, "cihaz kimliği yenilenmeli");
    assert_eq!(devs[0].dump(), devs[1].dump());
    for d in &devs {
        assert_eq!(st_of(d, "BCG", "1. doz")[0].0, "done");
        assert_eq!(st_of(d, "KPA", "1. doz")[0].0, "done");
    }
    // yenilenmiş kimlik kalıcı: tekrar tekrar dönmez
    let id2 = devs[0].id();
    send(&mut devs, 1, 0);
    send(&mut devs, 0, 1);
    assert_eq!(devs[0].id(), id2);
}

#[test]
fn restore_old_backup_in_family_does_not_revert_partner() {
    let (mut devs, code) = family(2, &[]);
    let a = devs[0].child("Defne", "2025-01-10");
    let bcg = devs[0].dose_id(a, "BCG", "1. doz");
    let u = DoseUpdate { status: "planned".into(), done_date: None, due_date: None, place: None, lot_no: None, note: Some("eski not".into()) };
    store::update_dose(devs[0].c(), bcg, &u, today()).unwrap();
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    let dir = devs[0].dir.clone();
    let bytes = crate::backup::export(&devs[0].conn, "guclu-parola", crate::backup::KdfParams { m_kib: 64, t: 1, p: 1 }, &dir).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    // eş yedekten sonra daha yeni bir kayıt girer
    let bb = devs[1].dose_id(devs[1].children()[0].id, "BCG", "1. doz");
    let u2 = DoseUpdate { status: "done".into(), done_date: Some("2025-03-15".into()), due_date: None, place: None, lot_no: Some("YENI1".into()), note: Some("yeni not".into()) };
    store::update_dose(devs[1].c(), bb, &u2, today()).unwrap();
    send(&mut devs, 1, 0);
    std::thread::sleep(std::time::Duration::from_millis(1100));
    // A eski yedeği geri yükler
    crate::backup::import(&mut devs[0].conn, &bytes, "guclu-parola", today(), &dir).unwrap();
    for _ in 0..3 {
        send(&mut devs, 0, 1);
        send(&mut devs, 1, 0);
    }
    assert_eq!(devs[0].dump(), devs[1].dump());
    for d in &devs {
        let c = d.children()[0].id;
        let x = store::list_doses(&d.conn, c).unwrap().into_iter().find(|x| x.vaccine_code == "BCG").unwrap();
        assert_eq!((x.status.as_str(), x.lot_no.as_deref(), x.note.as_deref()), ("done", Some("YENI1"), Some("yeni not")));
    }
}

#[test]
fn intentional_revert_after_joining_propagates() {
    let mut devs = vec![Dev::new("m", 0), Dev::new("f", 0)];
    let a = devs[0].child("Defne", "2025-01-10");
    let bcg = devs[0].dose_id(a, "BCG", "1. doz");
    let u = DoseUpdate { status: "done".into(), done_date: Some("2025-03-15".into()), due_date: None, place: None, lot_no: Some("LOT9".into()), note: None };
    store::update_dose(devs[0].c(), bcg, &u, today()).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    devs[1].child("Defne", "2025-01-10");
    let code = family_create(devs[0].c(), "Anne").unwrap().code;
    join(&mut devs[1], &code, "Baba");
    for (i, j) in [(0, 1), (1, 0), (0, 1)] {
        deliver_merge(&mut devs, i, j);
    }
    assert_eq!(st_of(&devs[1], "BCG", "1. doz")[0].0, "done");
    // baba bilerek geri alır: yerel bir işlemdir, güncel HLC alır
    let bb = devs[1].dose_id(devs[1].children()[0].id, "BCG", "1. doz");
    devs[1].mark(bb, "planned", None);
    for (i, j) in [(1, 0), (0, 1), (1, 0)] {
        deliver_merge(&mut devs, i, j);
    }
    for d in &devs {
        let v = st_of(d, "BCG", "1. doz");
        assert_eq!((v[0].0.as_str(), v[0].1.as_deref()), ("planned", None));
    }
    assert_eq!(devs[0].dump(), devs[1].dump());
}

#[test]
fn rejected_unknown_catalog_dose_is_parked_and_retried() {
    let (mut devs, code) = family(2, &[]);
    let a = devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    // yeni katalogla çalışan eş, alıcıda bilinmeyen bir aşı kodu ekler
    {
        let c = devs[0].c();
        store::insert_dose_row(c, a, &store::NewDose {
            code: "YENIAS", custom_name: None, label: "1. doz", due: "2025-01-10", status: "done",
            done_date: Some("2025-02-01"), place: None, lot_no: Some("L1"), note: None, schedule_version: "2099-01", uid: None,
        }).unwrap();
    }
    let r = send(&mut devs, 0, 1);
    assert!(r.rejected_rows >= 1 && r.pending_rows >= 1);
    let kid = devs[1].children()[0].id;
    assert!(store::list_doses(&devs[1].conn, kid).unwrap().iter().all(|d| d.vaccine_code != "YENIAS"));
    let reason: String = devs[1].conn.query_row("SELECT reason FROM pending_ops WHERE tbl='doses' AND reason='katalog'", [], |r| r.get(0)).unwrap();
    assert_eq!(reason, "katalog");
    let bid = devs[1].id();
    let bytes = export_bytes(&mut devs[0], Some(&bid));
    let pv = apply::preview(&devs[1].conn, &open_file(&devs[1].conn, &bytes[0]).unwrap(), today()).unwrap();
    assert!(pv.pending_rows >= 1);
    // katalog yeni aşıyı kazanınca (uygulama güncellemesi) yeniden deneme satırı uygular
    let mut cat = crate::calendar::catalog().clone();
    let mut vac = cat.asilar.iter().find(|v| v.kod == "BCG").unwrap().clone();
    vac.kod = "YENIAS".into();
    cat.asilar.push(vac);
    let cat: &'static crate::calendar::Catalog = Box::leak(Box::new(cat));
    apply::CATALOG_OVERRIDE.with(|c| c.set(Some(cat)));
    let dir = devs[1].dir.clone();
    let r2 = apply::retry_pending(devs[1].c(), &dir, today());
    apply::CATALOG_OVERRIDE.with(|c| c.set(None));
    let r2 = r2.unwrap();
    assert_eq!(r2.pending_rows, 0);
    let d = store::list_doses(&devs[1].conn, kid).unwrap().into_iter().find(|d| d.vaccine_code == "YENIAS").unwrap();
    assert_eq!((d.status.as_str(), d.lot_no.as_deref()), ("done", Some("L1")));
}

#[test]
fn reconcile_in_family_does_not_tombstone_bare_dose() {
    let (mut devs, code) = family(2, &[]);
    let a = devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    // eş BCG'yi "yapıldı" işaretler ama henüz eşitlemez
    let bb = devs[1].dose_id(devs[1].children()[0].id, "BCG", "1. doz");
    devs[1].mark(bb, "done", Some("2025-03-15"));
    // A'nın yeni kataloğunda bu doz çocuğa uygun değil: boş planlı doz yerelde kaldırılır
    let mut cat = crate::calendar::catalog().clone();
    for v in cat.asilar.iter_mut().filter(|v| v.kod == "BCG") {
        for d in v.dozlar.iter_mut() {
            d.dogum_en_erken = Some("2030-01-01".into());
        }
    }
    let (_, removed) = store::sync_eligibility(devs[0].c(), a, &cat, "2099-01").unwrap();
    assert_eq!(removed.len(), 1);
    let tombs: i64 = devs[0].conn.query_row("SELECT count(*) FROM tombstones", [], |r| r.get(0)).unwrap();
    assert_eq!(tombs, 0, "ailede mezar taşı yazılmamalı");
    // eşin sonraki op'u kaydı geri getirir
    send(&mut devs, 1, 0);
    assert_eq!(st_of(&devs[0], "BCG", "1. doz")[0].0, "done");
    send(&mut devs, 0, 1);
    assert_eq!(st_of(&devs[1], "BCG", "1. doz")[0].0, "done");
}

#[test]
fn suppressed_guard_resets_on_panic() {
    let r = std::panic::catch_unwind(|| suppressed(|| panic!("boom")));
    assert!(r.is_err());
    assert_eq!(SUPPRESS.with(|s| s.get()), 0);
}

#[test]
fn change_counts_are_rows_and_agree_across_screens() {
    let (mut devs, code) = family(2, &[]);
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 1, 0); // A, B'yi eş olarak tanısın

    let kid = devs[0].child("Defne", "2026-04-16");
    let hb = devs[0].dose_id(kid, "HEPB", "1. doz");
    devs[0].mark(hb, "done", Some("2026-04-16"));

    // Gönderen: banner ve eş satırı aynı (kayıt) sayıyı gösterir; op sayısından küçüktür.
    let st = family_status(&devs[0].conn).unwrap();
    assert_eq!(st.peers.len(), 1);
    assert_eq!(st.peers[0].pending_changes, st.pending_changes);
    assert!(st.pending_changes > 0 && st.pending_changes < st.pending_ops);

    // Alıcı: önizleme ve uygulama sonucu aynı sayıyı verir.
    let bid = devs[1].id();
    let files = export_bytes(&mut devs[0], Some(&bid));
    assert_eq!(files.len(), 1);
    let f = open_file(devs[1].c(), &files[0]).unwrap();
    let p = apply::preview(&devs[1].conn, &f, today()).unwrap();
    assert_eq!(p.new_change_count, st.pending_changes);
    let r = deliver(&mut devs[1], &files[0]).unwrap();
    assert_eq!(r.applied_changes, st.pending_changes);
    assert_eq!(r.duplicate_changes, 0);

    // Aynı dosya ikinci kez: hepsi "zaten vardı".
    let again = deliver(&mut devs[1], &files[0]).unwrap();
    assert_eq!((again.applied_changes, again.duplicate_changes), (0, st.pending_changes));
}
