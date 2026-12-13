//! Sesli asistan / kısayol köprüsü.
//!
//! `asitakvimi://` bağlantısını HERHANGİ bir uygulama ya da web sayfası tetikleyebilir; bu yüzden:
//! - URL yalnızca burada (Rust) ayrıştırılır ve sıkı doğrulanır; ön yüze ham URL hiç gitmez.
//! - Bağlantı veritabanına YAZMAZ ve hiçbir URL açmaz: yalnızca "şu çocuğun şu dozunun kayıt sayfasını göster"
//!   sonucunu üretir. Kayıt, kullanıcı AsiKaydet sayfasında "Kaydet"e basınca yapılır.
//! - Ön yüz sonucu `take_voice_link` komutuyla çeker (JS'e eklenti/olay izni gerekmez).

use crate::calendar;
use crate::db::Db;
use crate::error::{AppError, AppResult};
use crate::store::{self, Child};
use crate::validate as v;
use rusqlite::Connection;
use serde::Serialize;
use std::sync::Mutex;
use tauri::{
    plugin::{Builder, TauriPlugin},
    AppHandle, Manager, Runtime, State,
};
use tauri_plugin_deep_link::DeepLinkExt;
use url::Url;

pub const SCHEME: &str = "asitakvimi";
const URL_MAX: usize = 512;
const CODE_MAX: usize = 32;
/// Dinamik kısayol sayısı üst sınırı (Android).
#[cfg(target_os = "android")]
const MAX_SHORTCUTS: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoiceRequest {
    /// `asitakvimi://kaydet[?cocuk=..&asi=..]`
    Kaydet { child: Option<String>, vaccine: Option<String> },
    /// `asitakvimi://siradaki`
    Siradaki,
    /// `asitakvimi://aile#<kod>`: aileye katılma ÖNİZLEMESİ (asla otomatik katılmaz).
    Aile { code: String },
    /// `asitakvimi://bugun`: Bugün ekranını aç (widget).
    Bugun,
    /// `asitakvimi://takvim-guncellemesi`: takvim güncelleme özeti (bildirim).
    TakvimGuncellemesi,
}

fn bad_link() -> AppError {
    AppError::validation("Geçersiz bağlantı.")
}

/// Sıkı URL ayrıştırma. Bilinmeyen şema/yol/parametre, yinelenen parametre, kullanıcı bilgisi,
/// port, parça (#), aşırı uzunluk ve kontrol karakterleri reddedilir.
pub fn parse_url(url: &Url) -> AppResult<VoiceRequest> {
    if url.as_str().len() > URL_MAX
        || url.scheme() != SCHEME
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
        || !matches!(url.path(), "" | "/")
    {
        return Err(bad_link());
    }
    let host = url.host_str().ok_or_else(bad_link)?;
    // Parça (#) yalnızca aile bağlantısında ve yalnızca orada izinlidir.
    if (url.fragment().is_some()) != (host == "aile") {
        return Err(bad_link());
    }
    if host == "aile" {
        let frag = url.fragment().unwrap_or_default();
        let clean = frag.len() <= 64 && frag.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if url.query().is_some() || !clean || crate::sync::parse_code(frag).is_err() {
            return Err(bad_link());
        }
        return Ok(VoiceRequest::Aile { code: frag.to_string() });
    }
    let (mut child, mut vaccine): (Option<String>, Option<String>) = (None, None);
    let mut seen = 0u8;
    for (k, val) in url.query_pairs() {
        seen += 1;
        if seen > 2 {
            return Err(bad_link());
        }
        let slot = match k.as_ref() {
            "cocuk" if host == "kaydet" => &mut child,
            "asi" if host == "kaydet" => &mut vaccine,
            _ => return Err(bad_link()),
        };
        if slot.is_some() {
            return Err(bad_link());
        }
        let clean = if k == "cocuk" {
            v::required_text(&val, "Çocuk", v::NAME_MAX)?
        } else {
            vaccine_code(&val)?
        };
        *slot = Some(clean);
    }
    match host {
        "kaydet" => Ok(VoiceRequest::Kaydet { child, vaccine }),
        "siradaki" => Ok(VoiceRequest::Siradaki),
        "bugun" => Ok(VoiceRequest::Bugun),
        "takvim-guncellemesi" => Ok(VoiceRequest::TakvimGuncellemesi),
        _ => Err(bad_link()),
    }
}

/// Aşı kodu: `^[A-Za-z0-9_-]{1,32}$`.
fn vaccine_code(s: &str) -> AppResult<String> {
    let ok = (1..=CODE_MAX).contains(&s.len())
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    if ok {
        Ok(s.to_string())
    } else {
        Err(bad_link())
    }
}

/// Türkçe büyük/küçük harf duyarsız karşılaştırma anahtarı (`tr-TR`: İ→i, I→ı).
pub fn tr_fold(s: &str) -> String {
    s.trim()
        .chars()
        .flat_map(|c| match c {
            'İ' => vec!['i'],
            'I' => vec!['ı'],
            other => other.to_lowercase().collect(),
        })
        .collect()
}

/// Ön yüze giden, çözümlenmiş sonuç. `notice` kullanıcıya gösterilecek hazır Türkçe mesajdır
/// (URL'den gelen metin içermez).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct VoiceTarget {
    /// "kaydet" | "siradaki" | "aile" | "bugun" | "takvim-guncellemesi"
    pub kind: &'static str,
    /// Yalnızca "aile": katılma önizlemesine (`family_join_preview`) verilecek kod; kullanıcı onaylamadan katılınmaz.
    pub family_code: Option<String>,
    pub child_id: Option<i64>,
    pub dose_id: Option<i64>,
    pub notice: Option<String>,
}

impl VoiceTarget {
    fn new(kind: &'static str) -> Self {
        Self { kind, family_code: None, child_id: None, dose_id: None, notice: None }
    }
}

enum ChildMatch<'a> {
    One(&'a Child),
    None,
    Ambiguous,
}

fn find_child<'a>(children: &'a [Child], q: &str) -> ChildMatch<'a> {
    // Sayısal ve var olan bir kimlikse (iOS App Intents kimlik gönderir) kimlik kazanır.
    if q.len() <= 9 && q.bytes().all(|b| b.is_ascii_digit()) {
        if let Some(c) = q.parse::<i64>().ok().and_then(|id| children.iter().find(|c| c.id == id)) {
            return ChildMatch::One(c);
        }
    }
    let key = tr_fold(q);
    let mut hits = children.iter().filter(|c| tr_fold(&c.name) == key);
    match (hits.next(), hits.next()) {
        (Some(c), None) => ChildMatch::One(c),
        (Some(_), Some(_)) => ChildMatch::Ambiguous,
        _ => ChildMatch::None,
    }
}

/// Çocuğun bekleyen (planned/postponed) ilk dozu; `code` verilirse yalnızca o aşıdan.
fn first_pending(conn: &Connection, child_id: i64, code: Option<&str>) -> AppResult<Option<i64>> {
    let id = match code {
        Some(code) => conn.query_row(
            "SELECT id FROM doses WHERE child_id=?1 AND vaccine_code=?2 AND status IN ('planned','postponed')
             ORDER BY due_date, id LIMIT 1",
            rusqlite::params![child_id, code],
            |r| r.get(0),
        ),
        None => conn.query_row(
            "SELECT id FROM doses WHERE child_id=?1 AND status IN ('planned','postponed')
             ORDER BY due_date, id LIMIT 1",
            rusqlite::params![child_id],
            |r| r.get(0),
        ),
    };
    match id {
        Ok(id) => Ok(Some(id)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// Çocuk adı/kimliği ve aşı kodunu çözer. Yalnızca OKUR.
pub fn resolve_voice_target(conn: &Connection, child: Option<&str>, vaccine: Option<&str>) -> AppResult<VoiceTarget> {
    let mut t = VoiceTarget::new("kaydet");
    let lang = crate::i18n::from_db(conn);
    let children = store::list_children(conn)?;
    if children.is_empty() {
        t.notice = Some(crate::i18n::t(lang, "v.no_child", &[]));
        return Ok(t);
    }
    let Some(q) = child else {
        t.notice = Some(crate::i18n::t(lang, "v.tap_dose", &[]));
        return Ok(t);
    };
    let c = match find_child(&children, q) {
        ChildMatch::One(c) => c,
        ChildMatch::None => {
            t.notice = Some(crate::i18n::t(lang, "v.child_not_found", &[]));
            return Ok(t);
        }
        ChildMatch::Ambiguous => {
            t.notice = Some(crate::i18n::t(lang, "v.child_ambiguous", &[]));
            return Ok(t);
        }
    };
    t.child_id = Some(c.id);
    let code = match vaccine {
        None => None,
        Some(code) => match calendar::catalog().asilar.iter().find(|a| a.kod.eq_ignore_ascii_case(code)) {
            Some(a) => Some(a.kod.as_str()),
            None => {
                t.notice = Some(crate::i18n::t(lang, "v.vaccine_not_found", &[]));
                return Ok(t);
            }
        },
    };
    t.dose_id = first_pending(conn, c.id, code)?;
    if t.dose_id.is_none() {
        t.notice = Some(crate::i18n::t(lang, "v.no_pending", &[]));
    }
    Ok(t)
}

// ---------- Gelen kutusu ----------

/// Son gelen (doğrulanmış) istek. Yeni istek eskisinin yerine geçer.
#[derive(Default)]
pub struct Inbox(Mutex<Option<VoiceRequest>>);

fn accept<R: Runtime>(app: &AppHandle<R>, urls: Vec<Url>) {
    // Yalnızca ilk geçerli URL; geçersizler sessizce atılır (kullanıcı metni günlüğe yazılmaz).
    let Some(req) = urls.iter().find_map(|u| parse_url(u).ok()) else {
        eprintln!("[asi-takvimi] geçersiz derin bağlantı yok sayıldı");
        return;
    };
    if let Ok(mut slot) = app.state::<Inbox>().0.lock() {
        *slot = Some(req);
    }
    // Ön yüze veri taşımayan sabit bir "uyandırma" olayı; ön yüz `take_voice_link` ile çeker.
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.eval("window.dispatchEvent(new Event('asi-voice'))");
    }
}

/// Derin bağlantı dinleyicisini kurar ve soğuk açılıştaki bağlantıyı alır.
pub fn install<R: Runtime>(app: &AppHandle<R>) {
    let handle = app.clone();
    app.deep_link().on_open_url(move |e| accept(&handle, e.urls()));
    if let Ok(Some(urls)) = app.deep_link().get_current() {
        accept(app, urls);
    }
}

/// Bekleyen sesli bağlantıyı çözümleyip döndürür (varsa) ve kutuyu boşaltır.
#[tauri::command]
pub async fn take_voice_link(db: State<'_, Db>, inbox: State<'_, Inbox>) -> Result<Option<VoiceTarget>, AppError> {
    let req = inbox.0.lock().map_err(|_| AppError::internal("sesli bağlantı kilidi bozuk"))?.take();
    let Some(req) = req else { return Ok(None) };
    Ok(Some(match req {
        VoiceRequest::Siradaki => VoiceTarget::new("siradaki"),
        VoiceRequest::Bugun => VoiceTarget::new("bugun"),
        VoiceRequest::TakvimGuncellemesi => VoiceTarget::new("takvim-guncellemesi"),
        VoiceRequest::Aile { code } => VoiceTarget { family_code: Some(code), ..VoiceTarget::new("aile") },
        VoiceRequest::Kaydet { child, vaccine } => {
            resolve_voice_target(&*db.conn()?, child.as_deref(), vaccine.as_deref())?
        }
    }))
}

// ---------- Android dinamik kısayolları ----------

/// Kısayol listesi imzası; değişmediyse yerel çağrı yapılmaz.
#[derive(Default)]
struct ShortcutSig(#[cfg_attr(not(target_os = "android"), allow(dead_code))] Mutex<Option<String>>);

#[cfg(target_os = "android")]
struct ShortcutsHandle<R: Runtime>(tauri::plugin::PluginHandle<R>);

/// Yerel eklenti: yalnızca Android'de Kotlin sınıfını kaydeder (iOS App Intents Swift tarafındadır).
pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("asi-voice")
        .setup(|app, _api| {
            app.manage(Inbox::default());
            app.manage(ShortcutSig::default());
            #[cfg(target_os = "android")]
            app.manage(ShortcutsHandle(
                _api.register_android_plugin("com.zafersoftware.asitakvimi.shortcuts", "ShortcutsPlugin")?,
            ));
            Ok(())
        })
        .build()
}

/// Çocuk listesini (en çok 4; yalnızca kimlik ve ad) Android launcher kısayollarına yansıtır.
/// Bildirimlerde "içeriği gizle" açıksa kısayol listesi boşaltılır. Diğer platformlarda işlem yoktur.
pub fn sync_shortcuts<R: Runtime>(app: &AppHandle<R>) {
    #[cfg(target_os = "android")]
    {
        let children: Vec<(i64, String)> = {
            let db = app.state::<Db>();
            let Ok(conn) = db.conn() else { return };
            let hide = store::get_settings(&conn)
                .map(|s| s.get("notify_hide_content").map(String::as_str) == Some("1"))
                .unwrap_or(true);
            if hide {
                vec![]
            } else {
                store::list_children(&conn)
                    .map(|c| c.into_iter().take(MAX_SHORTCUTS).map(|c| (c.id, c.name)).collect())
                    .unwrap_or_default()
            }
        };
        let sig = format!("{children:?}");
        {
            let state = app.state::<ShortcutSig>();
            let Ok(mut last) = state.0.lock() else { return };
            if last.as_deref() == Some(sig.as_str()) {
                return;
            }
            *last = Some(sig);
        }
        let payload = serde_json::json!({
            "children": children.iter().map(|(id, name)| serde_json::json!({ "id": id, "name": name })).collect::<Vec<_>>()
        });
        if let Err(e) = app.state::<ShortcutsHandle<R>>().0.run_mobile_plugin::<()>("setChildShortcuts", payload) {
            eprintln!("[asi-takvimi] kısayollar güncellenemedi: {e}");
        }
    }
    #[cfg(not(target_os = "android"))]
    let _ = app;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::ChildInput;
    use chrono::NaiveDate;

    fn u(s: &str) -> Url {
        Url::parse(s).unwrap()
    }

    #[test]
    fn parses_valid_links() {
        assert_eq!(parse_url(&u("asitakvimi://siradaki")).unwrap(), VoiceRequest::Siradaki);
        assert_eq!(parse_url(&u("asitakvimi://siradaki/")).unwrap(), VoiceRequest::Siradaki);
        assert_eq!(
            parse_url(&u("asitakvimi://kaydet")).unwrap(),
            VoiceRequest::Kaydet { child: None, vaccine: None }
        );
        assert_eq!(
            parse_url(&u("asitakvimi://kaydet?cocuk=Ay%C5%9Fe%20Nur&asi=KKK")).unwrap(),
            VoiceRequest::Kaydet { child: Some("Ayşe Nur".into()), vaccine: Some("KKK".into()) }
        );
        assert_eq!(
            parse_url(&u("asitakvimi://kaydet?cocuk=12")).unwrap(),
            VoiceRequest::Kaydet { child: Some("12".into()), vaccine: None }
        );
    }

    #[test]
    fn parses_new_links() {
        assert_eq!(parse_url(&u("asitakvimi://bugun")).unwrap(), VoiceRequest::Bugun);
        assert_eq!(parse_url(&u("asitakvimi://takvim-guncellemesi")).unwrap(), VoiceRequest::TakvimGuncellemesi);
        let code = crate::sync::encode_code(&[7u8; 15]);
        let link = format!("asitakvimi://aile#{code}");
        assert_eq!(parse_url(&u(&link)).unwrap(), VoiceRequest::Aile { code });
    }

    #[test]
    fn rejects_hostile_links() {
        let long = format!("asitakvimi://kaydet?cocuk={}", "a".repeat(61));
        let long_url = format!("asitakvimi://kaydet?cocuk=a&x={}", "a".repeat(600));
        let bad = [
            "https://kaydet",
            "asitakvimi://sil",
            "asitakvimi://kaydet/x",
            "asitakvimi://kaydet/../x",
            "asitakvimi://user@kaydet",
            "asitakvimi://kaydet:80",
            "asitakvimi://kaydet#x",
            "asitakvimi://aile",
            "asitakvimi://aile#kisa",
            "asitakvimi://aile?x=1#ABCDEFGHJKMNPQRSTVWXYZ01",
            "asitakvimi://bugun#x",
            "asitakvimi://bugun?x=1",
            "asitakvimi://takvim-guncellemesi/x",
            "asitakvimi://kaydet?cocuk=a&cocuk=b",
            "asitakvimi://kaydet?x=1",
            "asitakvimi://kaydet?cocuk=",
            "asitakvimi://kaydet?cocuk=%00",
            "asitakvimi://kaydet?cocuk=a%0Ab",
            "asitakvimi://kaydet?asi=KKK%20x",
            "asitakvimi://kaydet?asi=../etc",
            "asitakvimi://kaydet?asi=<script>",
            "asitakvimi://kaydet?asi=ABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFG",
            "asitakvimi://kaydet?cocuk=a&asi=b&x=c",
            "asitakvimi://siradaki?cocuk=a",
            "asitakvimi:kaydet",
            long.as_str(),
            long_url.as_str(),
        ];
        for s in bad {
            if let Ok(url) = Url::parse(s) {
                assert!(parse_url(&url).is_err(), "{s}");
            }
        }
    }

    #[test]
    fn turkish_fold() {
        assert_eq!(tr_fold("IŞIL"), "ışıl");
        assert_eq!(tr_fold("İlker"), "ilker");
        assert_eq!(tr_fold(" ÇAĞLA "), "çağla");
        assert_ne!(tr_fold("Işıl"), tr_fold("İşil"));
    }

    fn setup() -> (Connection, i64, i64) {
        let mut c = crate::db::open_memory();
        let today = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
        let mk = |c: &mut Connection, name: &str, birth: &str| {
            let input = ChildInput { name: name.into(), birth_date: birth.into(), gender: Some("e".into()), color: 0, photo_path: None, country: None };
            store::add_child(c, &input, false, today).unwrap().id
        };
        let a = mk(&mut c, "Defne", "2025-01-01");
        let b = mk(&mut c, "Işıl", "2024-06-01");
        (c, a, b)
    }

    #[test]
    fn resolves_child_and_first_pending_dose() {
        let (c, defne, isil) = setup();
        // tr-TR duyarsız: "defne", "DEFNE"; "ışıl" ve "IŞIL" Işıl'e eşleşir.
        for q in ["defne", "DEFNE", " Defne "] {
            assert_eq!(resolve_voice_target(&c, Some(q), None).unwrap().child_id, Some(defne), "{q}");
        }
        for q in ["ışıl", "IŞIL", "Işıl"] {
            assert_eq!(resolve_voice_target(&c, Some(q), None).unwrap().child_id, Some(isil), "{q}");
        }
        // İngilizce küçültme ("işil") farklı bir addır.
        assert_eq!(resolve_voice_target(&c, Some("işil"), None).unwrap().child_id, None);
        // Kimlikle.
        assert_eq!(resolve_voice_target(&c, Some(&isil.to_string()), None).unwrap().child_id, Some(isil));

        let t = resolve_voice_target(&c, Some("defne"), Some("kkk")).unwrap();
        let dose: (String, String) = c
            .query_row("SELECT vaccine_code,status FROM doses WHERE id=?1", [t.dose_id.unwrap()], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap();
        assert_eq!(dose, ("KKK".to_string(), "planned".to_string()));
        // İlk bekleyen: yapılmış doz atlanır.
        let first = t.dose_id.unwrap();
        c.execute("UPDATE doses SET status='done' WHERE id=?1", [first]).unwrap();
        let t2 = resolve_voice_target(&c, Some("defne"), Some("KKK")).unwrap();
        assert_ne!(t2.dose_id, Some(first));
        assert!(t2.dose_id.is_some());
        // Aşı verilmeden: çocuğun en erken bekleyen dozu.
        let t3 = resolve_voice_target(&c, Some("defne"), None).unwrap();
        let due: String = c.query_row("SELECT due_date FROM doses WHERE id=?1", [t3.dose_id.unwrap()], |r| r.get(0)).unwrap();
        let min: String = c
            .query_row("SELECT min(due_date) FROM doses WHERE child_id=?1 AND status IN ('planned','postponed')", [defne], |r| r.get(0))
            .unwrap();
        assert_eq!(due, min);
        // Çözümleme hiçbir şeyi değiştirmez.
        let done: i64 = c.query_row("SELECT count(*) FROM doses WHERE status='done'", [], |r| r.get(0)).unwrap();
        assert_eq!(done, 1);
    }

    #[test]
    fn falls_back_with_notice() {
        let (c, defne, _) = setup();
        let none = resolve_voice_target(&c, Some("Yok"), Some("KKK")).unwrap();
        assert_eq!((none.child_id, none.dose_id), (None, None));
        assert!(none.notice.is_some());
        let bad_vac = resolve_voice_target(&c, Some("Defne"), Some("YOKAŞI")).unwrap();
        assert_eq!((bad_vac.child_id, bad_vac.dose_id), (Some(defne), None));
        assert!(bad_vac.notice.is_some());
        // Özel doz kodu katalog dışı sayılır.
        assert!(resolve_voice_target(&c, Some("Defne"), Some("OZEL")).unwrap().dose_id.is_none());
        // Bekleyen doz kalmadıysa çocuğun çizelgesi.
        c.execute("UPDATE doses SET status='done' WHERE vaccine_code='BCG'", []).unwrap();
        let t = resolve_voice_target(&c, Some("Defne"), Some("BCG")).unwrap();
        assert_eq!((t.child_id, t.dose_id), (Some(defne), None));
        assert!(t.notice.is_some());
        // Çocuk verilmedi: Bugün + bilgi.
        let t = resolve_voice_target(&c, None, None).unwrap();
        assert_eq!((t.child_id, t.dose_id), (None, None));
        assert!(t.notice.is_some());
    }

    #[test]
    fn ambiguous_name_and_no_children() {
        let (mut c, _, _) = setup();
        let today = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
        let input = ChildInput { name: "DEFNE".into(), birth_date: "2023-01-01".into(), gender: Some("e".into()), color: 0, photo_path: None, country: None };
        store::add_child(&mut c, &input, false, today).unwrap();
        let t = resolve_voice_target(&c, Some("defne"), None).unwrap();
        assert_eq!(t.child_id, None);
        assert!(t.notice.is_some());
        let empty = crate::db::open_memory();
        let t = resolve_voice_target(&empty, Some("x"), None).unwrap();
        assert_eq!(t.child_id, None);
        assert!(t.notice.is_some());
    }

    #[test]
    fn sql_metacharacters_are_inert() {
        let (c, _, _) = setup();
        let t = resolve_voice_target(&c, Some("x'; DROP TABLE doses;--"), None).unwrap();
        assert_eq!(t.child_id, None);
        let n: i64 = c.query_row("SELECT count(*) FROM doses", [], |r| r.get(0)).unwrap();
        assert!(n > 0);
    }

    #[test]
    fn notices_follow_the_language_setting() {
        let c = crate::db::open_memory();
        assert_eq!(resolve_voice_target(&c, None, None).unwrap().notice.as_deref(), Some("Önce bir çocuk ekleyin."));
        store::set_setting(&c, "dil", "en").unwrap();
        assert_eq!(resolve_voice_target(&c, None, None).unwrap().notice.as_deref(), Some("Add a child first."));
        store::set_setting(&c, "dil", "ar").unwrap();
        assert_eq!(resolve_voice_target(&c, None, None).unwrap().notice.as_deref(), Some("أضيفوا طفلًا أولًا."));
    }
}
