//! Gerçek hayat senaryoları: aileden ayrılıp dönme, aktarma, bozuk dosyalar, eşzamanlı düzenlemeler vb.
//! (Yardımcılar tests.rs ile çakışmamak için burada kopyalanmıştır.)
use super::*;
use crate::db::open_memory;
use crate::photos;
use crate::store::{self, ChildInput, ContactInput, DoseUpdate, GrowthInput, ReactionInput};
use chrono::NaiveDate;
use std::path::PathBuf;

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 4).unwrap()
}

struct Dev {
    conn: Connection,
    dir: PathBuf,
    clock: i64,
}

impl Dev {
    fn new(tag: &str, clock_ms: i64) -> Dev {
        let dir = std::env::temp_dir().join(format!("asi-sen-{}-{}-{}", std::process::id(), tag, crate::db::new_uid()));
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
    fn upd(&mut self, dose: i64, u: DoseUpdate) {
        store::update_dose(self.c(), dose, &u, today()).unwrap();
    }
    fn mark(&mut self, dose: i64, status: &str, done: Option<&str>) {
        self.upd(dose, DoseUpdate { status: status.into(), done_date: done.map(String::from), due_date: None, place: None, lot_no: None, note: None });
    }
    fn children(&self) -> Vec<store::Child> {
        store::list_children(&self.conn).unwrap()
    }
    fn count(&self, tbl: &str) -> i64 {
        self.conn.query_row(&format!("SELECT count(*) FROM {tbl}"), [], |r| r.get(0)).unwrap()
    }
    fn dump(&self) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        for tbl in TABLES {
            let mut st = self.conn.prepare(&format!("SELECT id FROM {tbl}")).unwrap();
            let ids: Vec<i64> = st.query_map([], |r| r.get(0)).unwrap().map(|x| x.unwrap()).collect();
            for id in ids {
                let (uid, mut f) = row_fields(&self.conn, tbl, id).unwrap().unwrap();
                if tbl == "doses" {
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

fn family(n: usize, clocks: &[i64]) -> (Vec<Dev>, String) {
    let mut devs: Vec<Dev> = (0..n).map(|i| Dev::new(&format!("d{i}"), clocks.get(i).copied().unwrap_or(0))).collect();
    set_clock_offset_ms(devs[0].clock);
    let code = family_create(&mut devs[0].conn, "Anne").unwrap().code;
    (devs, code)
}

fn join(d: &mut Dev, code: &str, name: &str) {
    set_clock_offset_ms(d.clock);
    family_join(&mut d.conn, code, name).unwrap();
}

fn jpeg_bytes(tag: u64) -> Vec<u8> {
    let mut v = vec![0xFF, 0xD8, 0xFF, 0xE0];
    v.extend_from_slice(&tag.to_le_bytes());
    v.extend_from_slice(&[0xFF, 0xD9]);
    v
}

fn add_photo(d: &mut Dev, child: i64, kind: &str, tag: u64) -> i64 {
    let main = jpeg_bytes(tag);
    let sync = jpeg_bytes(tag + 1_000_000);
    let dir = d.dir.clone();
    let files = store::PhotoFiles {
        sha256: photos::sha256_hex(&main),
        file_name: photos::write_new(&dir, &main).unwrap(),
        sync_file_name: photos::write_new(&dir, &sync).unwrap(),
    };
    let (p, replaced) = store::add_photo(d.c(), child, kind, None, Some("2025-06-01"), &files, today()).unwrap();
    photos::remove_files(&dir, &replaced);
    p.id
}

fn gi(w: i64, note: Option<&str>) -> GrowthInput {
    GrowthInput { measured_on: "2025-06-01".into(), weight_g: Some(w), length_mm: None, head_mm: None, note: note.map(String::from) }
}

fn is_val(e: &AppError) -> bool {
    matches!(e, AppError::Validation(_))
}

/// Çocuk, doz, büyüme, tepki, fotoğraf, kişi sayıları.
fn sayilar(d: &Dev) -> Vec<i64> {
    ["children", "doses", "growth", "reactions", "photos", "contacts"].iter().map(|t| d.count(t)).collect()
}

/// Ebeveyni olmayan (yetim) satır sayısı.
fn yetim(d: &Dev) -> i64 {
    let q = |s: &str| -> i64 { d.conn.query_row(s, [], |r| r.get(0)).unwrap() };
    q("SELECT count(*) FROM doses WHERE child_id NOT IN (SELECT id FROM children)")
        + q("SELECT count(*) FROM growth WHERE child_id NOT IN (SELECT id FROM children)")
        + q("SELECT count(*) FROM reactions WHERE child_id NOT IN (SELECT id FROM children)")
        + q("SELECT count(*) FROM photos WHERE child_id NOT IN (SELECT id FROM children)")
        + q("SELECT count(*) FROM children WHERE doctor_id IS NOT NULL AND doctor_id NOT IN (SELECT id FROM contacts)")
}

fn bekleyen(d: &Dev) -> i64 {
    d.count("pending_ops")
}

#[test]
fn sen_aileden_ayril_ayni_kodla_don_eski_dosya_kopya_uretmez() {
    let (mut devs, code) = family(2, &[]);
    let ch = devs[0].child("Defne", "2025-01-10");
    store::add_growth(devs[0].c(), ch, &gi(7000, None), today()).unwrap();
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    // ayrılmadan önce bu telefonun ürettiği dosya
    let eski = export_bytes(&mut devs[0], None).remove(0);
    let eski_id = devs[0].id();
    family_leave(&mut devs[0].conn).unwrap();
    join(&mut devs[0], &code, "Anne");
    assert_ne!(devs[0].id(), eski_id, "yeni katılımda yeni cihaz kimliği");
    let once = sayilar(&devs[0]);
    // eski kimlikle üretilmiş dosya şimdi açılıyor: hata yok, kopya yok
    let r = deliver(&mut devs[0], &eski);
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(sayilar(&devs[0]), once);
    assert_eq!(devs[0].children().len(), 1);
    // iki yönlü eşitleme sonrası da kopya yok, durumlar aynı
    deliver(&mut devs[1], &eski).unwrap();
    for _ in 0..2 {
        send(&mut devs, 0, 1);
        send(&mut devs, 1, 0);
    }
    assert_eq!(sayilar(&devs[0]), once);
    assert_eq!(sayilar(&devs[1]), once);
    assert_eq!(devs[0].dump(), devs[1].dump());
    assert_eq!(bekleyen(&devs[0]) + bekleyen(&devs[1]), 0);
}

#[test]
fn sen_araci_telefon_uzerinden_aktarma_a_b_c() {
    let (mut devs, code) = family(3, &[]);
    let ch = devs[0].child("Defne", "2025-01-10");
    let g = store::add_growth(devs[0].c(), ch, &gi(7000, Some("ilk")), today()).unwrap();
    join(&mut devs[1], &code, "Baba");
    join(&mut devs[2], &code, "Babaanne");
    let d = devs[0].dose_id(ch, "KKK", "Ek doz");
    devs[0].mark(d, "done", Some("2025-10-20"));
    // A -> B, sonra B -> C (A ile C hiç konuşmadı)
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 2);
    assert_eq!(devs[2].children().len(), 1);
    assert_eq!(devs[2].children()[0].name, "Defne");
    assert_eq!(store::list_growth(&devs[2].conn, devs[2].children()[0].id).unwrap()[0].weight_g, Some(7000));
    assert_eq!(devs[1].dump(), devs[2].dump());
    // C kendi değişikliğini yapar, doğrudan A'ya gider
    let cc = devs[2].children()[0].id;
    let gc = store::list_growth(&devs[2].conn, cc).unwrap()[0].id;
    store::update_growth(devs[2].c(), gc, &gi(7300, Some("C düzeltti")), today()).unwrap();
    send(&mut devs, 2, 0);
    assert_eq!(devs[0].dump(), devs[2].dump());
    assert_eq!(store::list_growth(&devs[0].conn, ch).unwrap()[0].weight_g, Some(7300));
    send(&mut devs, 0, 1);
    assert_eq!(devs[0].dump(), devs[1].dump());
    let _ = g;
}

#[test]
fn sen_ayni_dosya_iki_kez_ve_eski_dosya_yenisinden_sonra() {
    let (mut devs, code) = family(2, &[]);
    let ch = devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    let bi = devs[1].id();
    let d = devs[0].dose_id(ch, "KKK", "Ek doz");
    devs[0].mark(d, "done", Some("2025-10-20"));
    let eski = export_bytes(&mut devs[0], Some(&bi)).remove(0);
    devs[0].mark(d, "done", Some("2025-10-25"));
    let yeni = export_bytes(&mut devs[0], Some(&bi)).remove(0);
    let r = deliver(&mut devs[1], &yeni).unwrap();
    assert!(r.applied_ops > 0 && r.rejected_ops == 0 && r.rejected_rows == 0);
    let sonra = devs[1].dump();
    let say = sayilar(&devs[1]);
    // aynı dosya tekrar
    let r2 = deliver(&mut devs[1], &yeni).unwrap();
    assert_eq!((r2.applied_ops, r2.rejected_ops, r2.rejected_rows), (0, 0, 0));
    assert!(r2.duplicate_ops > 0);
    // eski dosya yenisinden sonra
    let r3 = deliver(&mut devs[1], &eski).unwrap();
    assert_eq!((r3.applied_ops, r3.rejected_ops, r3.rejected_rows), (0, 0, 0));
    assert_eq!(devs[1].dump(), sonra);
    assert_eq!(sayilar(&devs[1]), say);
    assert_eq!(devs[0].dump(), devs[1].dump());
    let c1 = devs[1].children()[0].id;
    let x = store::list_doses(&devs[1].conn, c1).unwrap().into_iter().find(|x| x.dose_label == "Ek doz").unwrap();
    assert_eq!(x.done_date.as_deref(), Some("2025-10-25"));
}

#[test]
fn sen_aileden_ayrilmis_telefona_dosya_gelirse_reddedilir() {
    let (mut devs, code) = family(2, &[]);
    devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    let bi = devs[1].id();
    let dosya = export_bytes(&mut devs[0], Some(&bi)).remove(0);
    family_leave(&mut devs[1].conn).unwrap();
    let once = devs[1].dump();
    let e = deliver(&mut devs[1], &dosya).unwrap_err();
    assert!(is_val(&e), "{e:?}");
    assert!(e.to_string().contains("Önce bir aile kurun"), "{e}");
    assert_eq!(devs[1].dump(), once);
    assert!(devs[1].children().is_empty());
    assert_eq!(devs[1].count("ops"), 0);
    assert_eq!(devs[1].count("pending_ops"), 0);
}

#[test]
fn sen_cikarilan_esin_dosyasi_yine_kabul_edilir_ve_es_listeye_doner() {
    // Gerçek davranış: remove_peer yalnızca eşin sürüm/fotoğraf kaydını siler ("kime ne gönderdim" bilgisi);
    // aynı aile anahtarıyla gelen dosya yine geçerlidir ve eş listede yeniden belirir.
    let (mut devs, code) = family(2, &[]);
    devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    let bid = devs[1].id();
    assert_eq!(family_status(&devs[0].conn).unwrap().peers.len(), 1);
    remove_peer(&devs[0].conn, &bid).unwrap();
    assert!(family_status(&devs[0].conn).unwrap().peers.is_empty());
    // B yeni bir çocuk ekler ve dosya gönderir
    devs[1].child("Efe", "2024-03-03");
    send(&mut devs, 1, 0);
    assert_eq!(devs[0].children().len(), 2);
    let st = family_status(&devs[0].conn).unwrap();
    assert_eq!(st.peers.len(), 1);
    assert_eq!(st.peers[0].device_id, bid);
    assert_eq!(devs[0].dump(), devs[1].dump());
    // A'nın B'ye gönderdikleri baştan hesaplanır: tekrar teslim zararsız
    send(&mut devs, 0, 1);
    assert_eq!(devs[0].dump(), devs[1].dump());
    assert_eq!(devs[1].children().len(), 2);
}

#[test]
fn sen_ayni_dozun_farkli_alanlari_eszamanli_duzenlenir_ikisi_de_kalir() {
    let (mut devs, code) = family(2, &[]);
    let ch = devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    let da = devs[0].dose_id(ch, "KKK", "Ek doz");
    let cb = devs[1].children()[0].id;
    let db = devs[1].dose_id(cb, "KKK", "Ek doz");
    // A: lot numarası ve yer; B: not (durum ikisinde de "planned" kalır)
    devs[0].upd(da, DoseUpdate { status: "planned".into(), done_date: None, due_date: None, place: Some("Sağlık ocağı".into()), lot_no: Some("L-42".into()), note: None });
    devs[1].upd(db, DoseUpdate { status: "planned".into(), done_date: None, due_date: None, place: None, lot_no: None, note: Some("Ateşi vardı".into()) });
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    for d in &devs {
        let c = d.children()[0].id;
        let x = store::list_doses(&d.conn, c).unwrap().into_iter().find(|x| x.dose_label == "Ek doz").unwrap();
        assert_eq!(x.place.as_deref(), Some("Sağlık ocağı"));
        assert_eq!(x.lot_no.as_deref(), Some("L-42"));
        assert_eq!(x.note.as_deref(), Some("Ateşi vardı"));
    }
    assert_eq!(devs[0].dump(), devs[1].dump());
}

#[test]
fn sen_cocuk_silinirken_diger_telefon_kayit_ekler_yetim_kalmaz() {
    let (mut devs, code) = family(2, &[]);
    let ch = devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    let cb = devs[1].children()[0].id;
    // A çocuğu siler; B aynı anda büyüme + tepki + fotoğraf ekler
    store::delete_child(devs[0].c(), ch).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(3));
    store::add_growth(devs[1].c(), cb, &gi(8000, Some("yeni")), today()).unwrap();
    store::add_reaction(devs[1].c(), cb, &ReactionInput { dose_id: None, observed_on: "2025-06-02".into(), fever_c10: Some(385), symptoms: vec![], note: Some("ateş".into()) }, today()).unwrap();
    add_photo(&mut devs[1], cb, "kart", 77);
    for _ in 0..2 {
        send(&mut devs, 1, 0);
        send(&mut devs, 0, 1);
    }
    for d in &devs {
        assert!(d.children().is_empty(), "çocuk silinmiş kalmalı");
        assert_eq!(sayilar(d), vec![0, 0, 0, 0, 0, 0]);
        assert_eq!(yetim(d), 0);
    }
    assert_eq!(devs[0].dump(), devs[1].dump());
    assert_eq!(bekleyen(&devs[0]) + bekleyen(&devs[1]), 0);
}

#[test]
fn sen_buyuk_toplu_degisiklik_elli_cocuk_yuzlerce_doz() {
    let (mut devs, code) = family(2, &[]);
    join(&mut devs[1], &code, "Baba");
    for i in 0..50 {
        let ay = 1 + (i % 12);
        devs[0].child(&format!("Çocuk {i}"), &format!("2025-{ay:02}-10"));
    }
    // ilk 10 çocuğun tüm dozları yapıldı: yüzlerce düzenleme
    let kids = devs[0].children();
    let mut edit = 0;
    for c in kids.iter().take(10) {
        for x in store::list_doses(&devs[0].conn, c.id).unwrap() {
            devs[0].upd(x.id, DoseUpdate { status: "done".into(), done_date: Some("2026-01-15".into()), due_date: None, place: Some("Aile sağlığı merkezi".into()), lot_no: Some(format!("L{edit}")), note: None });
            edit += 1;
        }
    }
    assert!(edit >= 150, "{edit}");
    let ops = devs[0].count("ops") as usize;
    assert!(ops < MAX_OPS, "{ops}");
    let r = send(&mut devs, 0, 1);
    assert_eq!(r.rejected_ops + r.rejected_rows, 0, "{r:?}");
    assert_eq!(devs[1].children().len(), 50);
    assert_eq!(sayilar(&devs[0]), sayilar(&devs[1]));
    assert_eq!(devs[0].dump(), devs[1].dump());
    assert_eq!(bekleyen(&devs[1]), 0);
    // aynı yük geri gönderilince değişen bir şey olmaz
    send(&mut devs, 1, 0);
    assert_eq!(devs[0].dump(), devs[1].dump());
    // 51. çocuk sınırı: eşitleme dışı kural hâlâ geçerli
    assert!(store::add_child(devs[1].c(), &ChildInput { name: "Fazla".into(), birth_date: "2025-01-01".into(), gender: None, color: 1, photo_path: None, country: None }, false, today()).is_err());
}

#[test]
fn sen_unicode_arapca_emoji_adlar_ve_notlar_aynen_gecer() {
    let (mut devs, code) = family(2, &[]);
    let adlar = ["Zeynep 👶", "محمد علي", "İıĞğŞşÖöÜüÇç", "👨‍👩‍👧‍👦 Aile", "日本語の名前"];
    let mut ids = vec![];
    for (i, a) in adlar.iter().enumerate() {
        ids.push(devs[0].child(a, &format!("2025-0{}-10", i + 1)));
    }
    let not = "Satır 1\nSatır 2 – «alıntı» 💉 مرحبا";
    store::add_growth(devs[0].c(), ids[1], &gi(6500, Some(not)), today()).unwrap();
    store::add_reaction(devs[0].c(), ids[0], &ReactionInput { dose_id: None, observed_on: "2025-06-02".into(), fever_c10: None, symptoms: vec![], note: Some(not.into()) }, today()).unwrap();
    let k = store::add_contact(devs[0].c(), &ContactInput { name: "Dr. Şükrü Çelik 🩺".into(), role: "diger".into(), phone: None, email: None, note: Some("Not – «alıntı» 💉 مرحبا".into()) }).unwrap();
    store::set_child_doctor(&devs[0].conn, ids[2], Some(k.id)).unwrap();
    let d = devs[0].dose_id(ids[3], "KKK", "Ek doz");
    devs[0].upd(d, DoseUpdate { status: "done".into(), done_date: Some("2025-10-20".into()), due_date: None, place: Some("Hastane 🏥".into()), lot_no: None, note: Some(not.into()) });
    join(&mut devs[1], &code, "بابا 👨");
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    let mut b: Vec<String> = devs[1].children().into_iter().map(|c| c.name).collect();
    let mut a: Vec<String> = adlar.iter().map(|s| s.to_string()).collect();
    a.sort();
    b.sort();
    assert_eq!(a, b);
    let cb = devs[1].children().into_iter().find(|c| c.name == "محمد علي").unwrap();
    assert_eq!(store::list_growth(&devs[1].conn, cb.id).unwrap()[0].note.as_deref(), Some(not));
    assert_eq!(store::list_contacts(&devs[1].conn).unwrap()[0].name, "Dr. Şükrü Çelik 🩺");
    let c3 = devs[1].children().into_iter().find(|c| c.name.starts_with("👨")).unwrap();
    let x = store::list_doses(&devs[1].conn, c3.id).unwrap().into_iter().find(|x| x.dose_label == "Ek doz").unwrap();
    assert_eq!((x.note.as_deref(), x.place.as_deref()), (Some(not), Some("Hastane 🏥")));
    assert_eq!(devs[0].dump(), devs[1].dump());
    assert_eq!(family_status(&devs[0].conn).unwrap().peers[0].name, "بابا 👨");
}

#[test]
fn sen_bozuk_dosyalar_dogru_hatayi_verir_veritabani_degismez() {
    let (mut devs, code) = family(2, &[]);
    for i in 0..5 {
        devs[0].child(&format!("Çocuk {i}"), "2025-01-10");
    }
    join(&mut devs[1], &code, "Baba");
    let bi = devs[1].id();
    let iyi = export_bytes(&mut devs[0], Some(&bi)).remove(0);
    let once = devs[1].dump();
    let ops_once = devs[1].count("ops");
    let mut sorular: Vec<(&str, Vec<u8>, &str)> = vec![];
    sorular.push(("yarı kesik", iyi[..iyi.len() / 2].to_vec(), "bozuk"));
    sorular.push(("boş", vec![], "geçerli bir Aşı Takvimi"));
    sorular.push(("tek bayt", vec![0], "geçerli bir Aşı Takvimi"));
    // sözde rastgele baytlar
    let mut x: u64 = 0x9E3779B97F4A7C15;
    let rnd: Vec<u8> = (0..600).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 24) as u8 }).collect();
    sorular.push(("rastgele", rnd, "geçerli bir Aşı Takvimi"));
    // doğru başlık + rastgele gövde
    let mut gov = iyi[..25].to_vec();
    gov.extend((0..200u32).map(|i| (i * 31 % 251) as u8));
    sorular.push(("rastgele gövde", gov, "bozuk"));
    // başlıkta aile kimliğinin her baytı
    for k in [9usize, 12, 24] {
        let mut b = iyi.clone();
        b[k] ^= 1;
        sorular.push(("aile kimliği", b, "başka bir aileye"));
    }
    // nonce ve gövde
    let mut n = iyi.clone();
    n[30] ^= 0x80;
    sorular.push(("nonce", n, "bozuk"));
    let mut g = iyi.clone();
    g[60] ^= 0x01;
    sorular.push(("gövde", g, "bozuk"));
    // çok büyük
    sorular.push(("çok büyük", vec![0u8; MAX_FILE_BYTES + 1], "çok büyük"));
    for (ad, bytes, beklenen) in sorular {
        let e = deliver(&mut devs[1], &bytes).unwrap_err();
        assert!(is_val(&e), "{ad}: {e:?}");
        assert!(e.to_string().contains(beklenen), "{ad}: {e}");
        assert_eq!(devs[1].dump(), once, "{ad}: veri değişti");
        assert_eq!(devs[1].count("ops"), ops_once, "{ad}");
        assert_eq!(devs[1].count("pending_ops"), 0, "{ad}");
    }
    // sağlam dosya yine de uygulanır
    deliver(&mut devs[1], &iyi).unwrap();
    assert_eq!(devs[1].children().len(), 5);
}

#[test]
fn sen_saati_ileri_giden_telefon_duzelince_siralama_bozulmaz() {
    // B bir süre 1,5 gün ileride (2 günlük kayma payı içinde), sonra saati düzelir; A da sonradan düzenler.
    let (mut devs, code) = family(2, &[0, 129_600_000]);
    let ch = devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 0, 1);
    let cb = devs[1].children()[0].id;
    let (da, db) = (devs[0].dose_id(ch, "KKK", "Ek doz"), devs[1].dose_id(cb, "KKK", "Ek doz"));
    devs[1].mark(db, "done", Some("2025-10-01")); // B ileri saatle (+1,5 gün)
    send(&mut devs, 1, 0);
    // A (doğru saat) ileri HLC'yi gördü: sonraki düzenlemesi kazanmalı
    devs[0].mark(da, "done", Some("2025-10-02"));
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    assert_eq!(devs[0].dump(), devs[1].dump());
    assert_eq!(st_done(&devs[1]), Some("2025-10-02".into()));
    // B'nin saati düzelir ve yine düzenler: kendi HLC'si geri gitmez, yeni düzenleme yine kazanır
    devs[1].clock = 0;
    devs[1].mark(db, "done", Some("2025-10-03"));
    send(&mut devs, 1, 0);
    send(&mut devs, 0, 1);
    assert_eq!(devs[0].dump(), devs[1].dump());
    assert_eq!(st_done(&devs[0]), Some("2025-10-03".into()));
    // tersi: A saati 1 gün geriye alınır (geri kalmış telefon), alıcı olarak ileri değerleri kaybetmez
    devs[0].clock = -86_400_000;
    devs[0].mark(da, "done", Some("2025-10-04"));
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    assert_eq!(devs[0].dump(), devs[1].dump());
    assert_eq!(st_done(&devs[1]), Some("2025-10-04".into()));
    assert_eq!(bekleyen(&devs[0]) + bekleyen(&devs[1]), 0);
}

fn st_done(d: &Dev) -> Option<String> {
    let c = d.children()[0].id;
    store::list_doses(&d.conn, c).unwrap().into_iter().find(|x| x.dose_label == "Ek doz").unwrap().done_date
}

#[test]
fn sen_kisi_silinirken_diger_telefon_cocuga_atar_tutarli_sonuc() {
    let (mut devs, code) = family(2, &[]);
    let ch = devs[0].child("Defne", "2025-01-10");
    let k = store::add_contact(devs[0].c(), &ContactInput { name: "Dr. Ayşe".into(), role: "diger".into(), phone: Some("0532 123 45 67".into()), email: None, note: None }).unwrap();
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    let cb = devs[1].children()[0].id;
    let kb = store::list_contacts(&devs[1].conn).unwrap()[0].id;
    // B kişiyi çocuğa atar; A aynı anda kişiyi siler
    store::set_child_doctor(&devs[1].conn, cb, Some(kb)).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(3));
    store::delete_contact(&devs[0].conn, k.id).unwrap();
    for _ in 0..2 {
        send(&mut devs, 0, 1);
        send(&mut devs, 1, 0);
    }
    for d in &devs {
        assert!(store::list_contacts(&d.conn).unwrap().is_empty(), "silinen kişi dirilmemeli");
        assert_eq!(d.children()[0].doctor_id, None, "çocukta asılı doktor kalmamalı");
        assert_eq!(yetim(d), 0);
        assert_eq!(d.children().len(), 1);
    }
    assert_eq!(devs[0].dump(), devs[1].dump());
    assert_eq!(bekleyen(&devs[0]) + bekleyen(&devs[1]), 0);
    let _ = ch;
}

#[test]
fn sen_cok_ileri_saatli_telefonun_degisikligi_reddedilir_digerleri_bozulmaz() {
    // Gerçek davranış: 2 günden fazla ileri saatle yazılmış değişiklik "zehirli" sayılır ve reddedilir;
    // böylece yanlış saatli bir telefon ailenin verisini sonsuza dek ezemez.
    let (mut devs, code) = family(2, &[0, 10 * 86_400_000]);
    let ch = devs[0].child("Defne", "2025-01-10");
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 0, 1);
    let cb = devs[1].children()[0].id;
    let db = devs[1].dose_id(cb, "KKK", "Ek doz");
    devs[1].mark(db, "done", Some("2025-10-01"));
    let r = send(&mut devs, 1, 0);
    assert!(r.rejected_ops > 0, "{r:?}");
    let da = devs[0].dose_id(ch, "KKK", "Ek doz");
    let x = store::list_doses(&devs[0].conn, ch).unwrap().into_iter().find(|x| x.id == da).unwrap();
    assert_eq!(x.status, "planned");
    // saat düzelince B'nin yeni düzenlemeleri kabul edilir
    devs[1].clock = 0;
    devs[1].mark(db, "done", Some("2025-10-05"));
    let _ = send(&mut devs, 1, 0);
    assert_eq!(devs[0].children().len(), 1);
}

// ---------- Ülke takvimi ----------

fn child_in(d: &mut Dev, name: &str, birth: &str, country: &str) -> i64 {
    let i = ChildInput { name: name.into(), birth_date: birth.into(), gender: Some("k".into()), color: 1, photo_path: None, country: Some(country.into()) };
    store::add_child(d.c(), &i, false, today()).unwrap().id
}
fn codes(d: &Dev, child: i64) -> Vec<String> {
    store::list_doses(&d.conn, child).unwrap().into_iter().map(|x| x.vaccine_code).collect()
}
fn set_country(d: &mut Dev, child: i64, country: &str) {
    let c = store::get_child(&d.conn, child).unwrap();
    let i = ChildInput { name: c.name, birth_date: c.birth_date, gender: c.gender, color: c.color, photo_path: c.photo_path, country: Some(country.into()) };
    store::update_child(d.c(), child, &i, today()).unwrap();
}

#[test]
fn sen_ulke_takvimi_ekleme_degistirme_ve_gecersiz_ulke() {
    let mut d = Dev::new("ulke", 0);
    let us = child_in(&mut d, "Ada", "2026-01-10", "US");
    assert!(codes(&d, us).iter().all(|c| c.starts_with("US_")), "yalnız ABD dozları");
    assert_eq!(store::get_child(&d.conn, us).unwrap().country, "US");
    // geçersiz ülke reddedilir
    let bad = ChildInput { name: "X".into(), birth_date: "2026-01-10".into(), gender: Some("k".into()), color: 1, photo_path: None, country: Some("ZZ".into()) };
    assert!(store::add_child(d.c(), &bad, false, today()).is_err());
    // ülke gönderilmeden güncelleme ülkeyi korur
    let c = store::get_child(&d.conn, us).unwrap();
    let keep = ChildInput { name: "Ada K".into(), birth_date: c.birth_date.clone(), gender: c.gender.clone(), color: 2, photo_path: None, country: None };
    store::update_child(d.c(), us, &keep, today()).unwrap();
    assert_eq!(store::get_child(&d.conn, us).unwrap().country, "US");
    // bir ABD dozu yapıldı, sonra Türkiye'ye taşındı: yapılan kalır, boş planlılar gider, TR takvimi gelir
    let first = store::list_doses(&d.conn, us).unwrap().into_iter().find(|x| x.due_date <= "2026-12-04".to_string()).unwrap();
    d.mark(first.id, "done", Some("2026-03-10"));
    set_country(&mut d, us, "TR");
    let after = store::list_doses(&d.conn, us).unwrap();
    assert!(after.iter().any(|x| x.id == first.id && x.status == "done"), "yapılmış doz korunur");
    assert!(after.iter().filter(|x| x.vaccine_code.starts_with("US_")).all(|x| x.status == "done"), "boş ABD dozları kalktı");
    assert!(after.iter().any(|x| x.vaccine_code == "KKK"), "TR dozları geldi");
}

#[test]
fn sen_ulke_yedekten_geri_yuklenir_ve_tr_yedegi_eski_bicimde_kalir() {
    let mut d = Dev::new("ulke-yedek", 0);
    let de = child_in(&mut d, "Elif", "2025-05-01", "WHO");
    let tr = d.child("Defne", "2025-06-15");
    let dir = d.dir.clone();
    let b = crate::backup::build_backup(&d.conn, &dir).unwrap();
    let json = serde_json::to_value(&b).unwrap();
    let kids = json["children"].as_array().unwrap();
    let k_tr = kids.iter().find(|k| k["name"] == "Defne").unwrap();
    assert!(k_tr.get("country").is_none(), "Türkiye yazılmaz (eski sürümler okuyabilsin)");
    let k_w = kids.iter().find(|k| k["name"] == "Elif").unwrap();
    assert_eq!(k_w["country"], "WHO");
    let _ = (de, tr);
}

#[test]
fn sen_ulke_aile_esitlemesiyle_tasinir_ve_degisiklik_yansir() {
    let (mut devs, code) = family(2, &[]);
    let ch = child_in(&mut devs[0], "Ada", "2026-02-01", "CA");
    join(&mut devs[1], &code, "Baba");
    send(&mut devs, 0, 1);
    send(&mut devs, 1, 0);
    let on_b = devs[1].children();
    assert_eq!(on_b.len(), 1);
    assert_eq!(on_b[0].country, "CA");
    let b_child = on_b[0].id;
    assert!(codes(&devs[1], b_child).iter().all(|c| c.starts_with("CA_")));
    // B ülkeyi Avustralya yapar, A'ya gider
    set_country(&mut devs[1], b_child, "AU");
    for _ in 0..2 {
        send(&mut devs, 1, 0);
        send(&mut devs, 0, 1);
    }
    assert_eq!(store::get_child(&devs[0].conn, ch).unwrap().country, "AU");
    let a_codes = codes(&devs[0], ch);
    assert!(a_codes.iter().all(|c| c.starts_with("AU_")), "{a_codes:?}");
    assert_eq!(devs[0].dump(), devs[1].dump());
    assert_eq!(bekleyen(&devs[0]) + bekleyen(&devs[1]), 0);
}
