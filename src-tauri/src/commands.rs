//! Tauri komutları. Hepsi `async`: bildirim eklentisi çağrıları ana iş parçacığını bloklamasın,
//! dosya/diyalog işlemleri ise `spawn_blocking` içinde çalışsın.

use crate::alarm;
use crate::backup::{self, ImportSummary, DEFAULT_KDF, MAX_BACKUP_BYTES};
use crate::calendar::{self, Catalog};
use crate::db::Db;
use crate::error::{AppError, AppResult};
use crate::notify::{self, RescheduleReport};
use crate::report::{self, ReportOptions};
use crate::share::{self, ContactAction, ShareChannel, SourceLink};
use crate::growth::{self, GrowthCurves, GrowthPercentiles};
use crate::photos;
use crate::store::{
    self, Child, ChildInput, Contact, ContactInput, CustomDoseInput, Dose, DoseUpdate, Growth, GrowthInput, Photo,
    PhotoFiles, PhotoUpdate, Reaction, ReactionInput, Summary,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use zeroize::Zeroizing;
use std::collections::BTreeMap;
use std::io::{Read, Write};
use tauri::{AppHandle, Manager, Runtime, State};

/// Veri değiştikten sonra bildirimleri yeniden kurar; hata kullanıcı işlemini bozmaz.
pub fn resync<R: Runtime>(app: &AppHandle<R>) {
    if let Err(e) = reschedule(app) {
        eprintln!("[asi-takvimi] bildirimler yenilenemedi: {e}");
    }
    crate::voice::sync_shortcuts(app);
    crate::alarm::sync(app);
}

/// Fotoğraf dosyalarının dizini: uygulama veri dizini/photos (paket dizininde değil).
fn photo_dir<R: Runtime>(app: &AppHandle<R>) -> AppResult<std::path::PathBuf> {
    Ok(app.path().app_data_dir().map_err(AppError::internal)?.join(photos::PHOTO_DIR))
}

/// Eşitleme öncesi otomatik yedeklerin dizini: uygulama veri dizini/oto-yedek.
fn auto_dir<R: Runtime>(app: &AppHandle<R>) -> AppResult<std::path::PathBuf> {
    Ok(app.path().app_data_dir().map_err(AppError::internal)?.join(crate::oto_yedek::DIR))
}

/// Veritabanında kaydı kalmayan fotoğraf dosyalarını temizler (yedek içe aktarma sonrası).
fn sweep_photos<R: Runtime>(app: &AppHandle<R>) {
    let Ok(dir) = photo_dir(app) else { return };
    let keep = {
        let db = app.state::<Db>();
        match db.conn().and_then(|c| store::all_photo_files(&c)) {
            Ok(k) => k,
            Err(_) => return, // emin değilsek hiçbir şey silme
        }
    };
    photos::sweep_orphans(&dir, &keep);
}

/// Yeniden kurulumlar aynı anda çalışmasın: açılıştaki kurulum ile ekranlardan gelen çağrı
/// çakışırsa biri ötekinin kurduğu hatırlatmaları silebilir.
static RESCHEDULE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn reschedule<R: Runtime>(app: &AppHandle<R>) -> AppResult<RescheduleReport> {
    let _guard = RESCHEDULE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let planned = {
        let db = app.state::<Db>();
        let conn = db.conn()?;
        notify::plan_from_db(&conn, chrono::Local::now())?
    };
    notify::apply(app, &planned)
}

#[tauri::command]
pub async fn get_catalog() -> Result<&'static Catalog, AppError> {
    Ok(calendar::catalog())
}

#[tauri::command]
pub async fn list_children(db: State<'_, Db>) -> Result<Vec<Child>, AppError> {
    store::list_children(&*db.conn()?)
}

#[tauri::command]
pub async fn add_child<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    input: ChildInput,
    mark_past_done: bool,
) -> Result<Child, AppError> {
    let child = store::add_child(&mut *db.conn()?, &input, mark_past_done, store::today())?;
    resync(&app);
    Ok(child)
}

#[tauri::command]
pub async fn update_child<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    id: i64,
    input: ChildInput,
) -> Result<Child, AppError> {
    let child = store::update_child(&mut *db.conn()?, id, &input, store::today())?;
    resync(&app);
    Ok(child)
}

#[tauri::command]
pub async fn delete_child<R: Runtime>(app: AppHandle<R>, db: State<'_, Db>, id: i64) -> Result<(), AppError> {
    // Fotoğraf kayıtları ON DELETE CASCADE ile silinir; dosyalar da silinmeli.
    let files = {
        let conn = db.conn()?;
        let f = store::photo_files_of_child(&conn, id)?;
        store::delete_child(&conn, id)?;
        f
    };
    photos::remove_files(&photo_dir(&app)?, &files);
    resync(&app);
    Ok(())
}

#[tauri::command]
pub async fn list_doses(db: State<'_, Db>, child_id: i64) -> Result<Vec<Dose>, AppError> {
    store::list_doses(&*db.conn()?, child_id)
}

#[tauri::command]
pub async fn update_dose<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    id: i64,
    update: DoseUpdate,
) -> Result<Dose, AppError> {
    let d = store::update_dose(&mut *db.conn()?, id, &update, store::today())?;
    resync(&app);
    Ok(d)
}

#[tauri::command]
pub async fn bulk_mark_doses<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    ids: Vec<i64>,
    status: String,
    done_date: Option<String>,
) -> Result<usize, AppError> {
    let n = store::bulk_mark(&mut *db.conn()?, &ids, &status, done_date.as_deref(), store::today())?;
    resync(&app);
    Ok(n)
}

#[tauri::command]
pub async fn add_custom_dose<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    child_id: i64,
    input: CustomDoseInput,
) -> Result<Dose, AppError> {
    let d = store::add_custom_dose(&mut *db.conn()?, child_id, &input)?;
    resync(&app);
    Ok(d)
}

#[tauri::command]
pub async fn get_summary(db: State<'_, Db>, days: i64) -> Result<Summary, AppError> {
    store::summary(&*db.conn()?, days, store::today())
}

#[tauri::command]
pub async fn get_settings(db: State<'_, Db>) -> Result<BTreeMap<String, String>, AppError> {
    store::get_settings(&*db.conn()?)
}

#[tauri::command]
pub async fn set_setting<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    key: String,
    value: String,
) -> Result<(), AppError> {
    if key == "alarm_enabled" && value.trim() == "1" && alarm::status(&app)? != "authorized" {
        // Yetki yokken alarm açılamaz; ayar kapalı kalır.
        store::set_setting(&*db.conn()?, &key, "0")?;
        return Err(AppError::validation(
            "Alarm izni verilmedi. Açmak için iPhone Ayarlar > Aşı Takvimi bölümünden alarm iznini verin.",
        ));
    }
    // Ön yüz dili her açılışta yeniden yazar; değer aynıysa hatırlatmalar yeniden kurulmaz.
    let changed = {
        let conn = db.conn()?;
        let before = store::get_settings(&conn)?.remove(&key);
        store::set_setting(&conn, &key, &value)?;
        store::get_settings(&conn)?.remove(&key) != before
    };
    if !changed {
        return Ok(());
    }
    if key == "dil" {
        crate::i18n::set_current(crate::i18n::Lang::from_code(&value));
    }
    if key.starts_with("reminder_") || key == "dil"
        || key.starts_with("grip_")
        || key.starts_with("overdue_")
        || key.starts_with("notify_")
        || key.starts_with("alarm_")
    {
        resync(&app);
    }
    Ok(())
}

// ---------- Kişiler (doktor / aile hekimi) ----------

#[tauri::command]
pub async fn list_contacts(db: State<'_, Db>) -> Result<Vec<Contact>, AppError> {
    store::list_contacts(&*db.conn()?)
}

#[tauri::command]
pub async fn add_contact(db: State<'_, Db>, input: ContactInput) -> Result<Contact, AppError> {
    store::add_contact(&mut *db.conn()?, &input)
}

#[tauri::command]
pub async fn update_contact(db: State<'_, Db>, id: i64, input: ContactInput) -> Result<Contact, AppError> {
    store::update_contact(&mut *db.conn()?, id, &input)
}

#[tauri::command]
pub async fn delete_contact(db: State<'_, Db>, id: i64) -> Result<(), AppError> {
    store::delete_contact(&*db.conn()?, id)
}

#[tauri::command]
pub async fn set_child_doctor(db: State<'_, Db>, child_id: i64, contact_id: Option<i64>) -> Result<(), AppError> {
    store::set_child_doctor(&*db.conn()?, child_id, contact_id)
}

// ---------- Aile eşitlemesi ----------

#[derive(serde::Serialize)]
pub struct InviteOut {
    pub code: String,
    pub deep_link_url: String,
    /// QR kodu: `size` modül sayısı, `path` SVG yol verisi (`<path d=…>`; çevresine 4 modül sessiz bölge ekleyin).
    pub qr: Option<crate::sync::qr::QrCode>,
}

fn cache_dir<R: Runtime>(app: &AppHandle<R>) -> AppResult<std::path::PathBuf> {
    let d = app.path().app_cache_dir().map_err(AppError::internal)?;
    std::fs::create_dir_all(&d)?;
    Ok(d)
}

fn invite_out<R: Runtime>(_app: &AppHandle<R>, inv: crate::sync::FamilyInvite) -> AppResult<InviteOut> {
    Ok(InviteOut { code: inv.code, deep_link_url: inv.deep_link_url, qr: inv.qr })
}

#[tauri::command]
pub async fn family_create<R: Runtime>(app: AppHandle<R>, db: State<'_, Db>, device_name: String) -> Result<InviteOut, AppError> {
    let inv = crate::sync::family_create(&mut *db.conn()?, &device_name)?;
    invite_out(&app, inv)
}

#[tauri::command]
pub async fn family_invite<R: Runtime>(app: AppHandle<R>, db: State<'_, Db>) -> Result<InviteOut, AppError> {
    let inv = crate::sync::family_invite(&*db.conn()?)?;
    invite_out(&app, inv)
}

/// Katılmadan önce: kodun/bağlantının parmak izini döner. Kullanıcıya "Bu aileye katılmak istiyor
/// musunuz?" onayı gösterilmeden `family_join` çağrılmamalıdır.
#[tauri::command]
pub async fn family_join_preview(db: State<'_, Db>, code_or_url: String) -> Result<crate::sync::JoinPreview, AppError> {
    crate::sync::family_join_preview(&*db.conn()?, &code_or_url)
}

#[tauri::command]
pub async fn family_join(db: State<'_, Db>, code_or_url: String, device_name: String) -> Result<(), AppError> {
    crate::sync::family_join(&mut *db.conn()?, &code_or_url, &device_name)
}

#[tauri::command]
pub async fn family_status(db: State<'_, Db>) -> Result<crate::sync::FamilyStatus, AppError> {
    crate::sync::family_status(&*db.conn()?)
}

#[tauri::command]
pub async fn family_leave(db: State<'_, Db>) -> Result<(), AppError> {
    crate::sync::family_leave(&mut *db.conn()?)
}

#[tauri::command]
pub async fn family_remove_peer(db: State<'_, Db>, device_id: String) -> Result<(), AppError> {
    crate::sync::remove_peer(&*db.conn()?, &device_id)
}

#[derive(serde::Serialize)]
pub struct ExportResult {
    /// Gönderilecek dosya(lar); fotoğraflar 30 MB'ı aşarsa birden çok.
    pub paths: Vec<String>,
    pub op_count: usize,
    pub photo_count: usize,
}

/// Eşe gönderilecek şifreli `.asitakvimi` dosyasını uygulama önbelleğine yazar.
#[tauri::command]
pub async fn sync_export<R: Runtime>(app: AppHandle<R>, db: State<'_, Db>, peer: Option<String>) -> Result<ExportResult, AppError> {
    let out = crate::sync::build_files(&*db.conn()?, &photo_dir(&app)?, peer.as_deref())?;
    // Giden dosyalar yalnızca `sync-out/` altına yazılır: Android FileProvider yalnızca bu klasörü
    // (ve PDF klasörünü) paylaşıma açar; önbelleğin geri kalanı paylaşılamaz.
    let root = cache_dir(&app)?;
    let dir = root.join("sync-out");
    std::fs::create_dir_all(&dir)?;
    for d in [&root, &dir] {
        if let Ok(rd) = std::fs::read_dir(d) {
            for e in rd.flatten() {
                if e.file_name().to_string_lossy().starts_with("asi-esitleme-") {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
    }
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M");
    let mut paths = vec![];
    for (i, bytes) in out.files.iter().enumerate() {
        let name = if out.files.len() == 1 { format!("asi-esitleme-{stamp}.asitakvimi") } else { format!("asi-esitleme-{stamp}-{}.asitakvimi", i + 1) };
        let p = dir.join(name);
        std::fs::write(&p, bytes)?;
        paths.push(p.to_string_lossy().to_string());
    }
    crate::gunluk::info(&format!("eşitleme dosyası hazırlandı: {} dosya, {} işlem, {} fotoğraf", paths.len(), out.ops, out.photos));
    Ok(ExportResult { paths, op_count: out.ops, photo_count: out.photos })
}

/// Gelen dosyanın yolunu doğrular: yalnızca uygulama önbelleği içinde, sembolik bağ olmayan düz dosya
/// (`file://` öneki kabul edilir). Kanonik yol döner.
fn sync_path<R: Runtime>(app: &AppHandle<R>, path: &str) -> AppResult<std::path::PathBuf> {
    let bad = || AppError::validation("Eşitleme dosyası okunamadı.");
    let p = std::path::Path::new(path.strip_prefix("file://").unwrap_or(path));
    let meta = std::fs::symlink_metadata(p).map_err(|_| bad())?;
    if meta.file_type().is_symlink() || !meta.is_file() || meta.len() as usize > crate::sync::MAX_FILE_BYTES {
        return Err(AppError::validation("Eşitleme dosyası okunamadı ya da çok büyük."));
    }
    let real = std::fs::canonicalize(p).map_err(|_| bad())?;
    let root = std::fs::canonicalize(cache_dir(app)?).map_err(|_| bad())?;
    if !real.starts_with(&root) {
        return Err(AppError::validation("Eşitleme dosyası uygulamanın önbelleğinde değil."));
    }
    Ok(real)
}

/// Dosyayı AÇAR ama uygulamaz: kim gönderdi, hangi değişiklikler var (Türkçe satırlar).
#[tauri::command]
pub async fn sync_preview<R: Runtime>(app: AppHandle<R>, db: State<'_, Db>, path: String) -> Result<crate::sync::apply::SyncPreview, AppError> {
    let bytes = std::fs::read(sync_path(&app, &path)?)?;
    let conn = db.conn()?;
    let file = crate::sync::open_file(&conn, &bytes)?;
    crate::sync::apply::preview(&conn, &file, store::today())
}

#[tauri::command]
pub async fn sync_apply<R: Runtime>(app: AppHandle<R>, db: State<'_, Db>, path: String) -> Result<crate::sync::apply::ApplyResult, AppError> {
    let real = sync_path(&app, &path)?;
    let bytes = std::fs::read(&real)?;
    let res = {
        let mut conn = db.conn()?;
        let r = crate::sync::open_file(&conn, &bytes).and_then(|file| {
            // Geçerli dosya: uygulamadan önce mevcut veriyi yedekle. Yedek alınamazsa eşitleme yine yapılır
            // (ör. fotoğraflarla 64 MB sınırı aşıldı); durum hata kaydına düşer.
            match crate::oto_yedek::save(&conn, &auto_dir(&app)?, &photo_dir(&app)?, crate::oto_yedek::Kind::Sync, chrono::Local::now().naive_local()) {
                Ok(b) => crate::gunluk::info(&format!("eşitleme öncesi yedek alındı ({} KB)", b.bytes / 1024)),
                Err(e) => crate::gunluk::warn(&format!("eşitleme öncesi yedek alınamadı: {e}")),
            }
            crate::sync::apply::apply(&mut conn, &file, &photo_dir(&app)?, store::today())
        });
        match &r {
            Ok(x) => crate::gunluk::info(&format!(
                "eşitleme uygulandı: {} değişiklik ({} işlem), {} zaten vardı, {} reddedildi, {} bekliyor, {} silme kazandı, {} fotoğraf",
                x.applied_changes, x.applied_ops, x.duplicate_changes, x.rejected_rows, x.pending_rows, x.delete_wins, x.new_photos
            )),
            Err(AppError::Validation(m)) => crate::gunluk::info(&format!("eşitleme dosyası reddedildi: {m}")),
            Err(e) => crate::gunluk::error(&format!("eşitleme uygulanamadı: {e:?}")),
        }
        // başarıyla uygulanan ya da geçersiz/reddedilen dosya silinir (bir daha işlenmez)
        if r.is_ok() || matches!(r, Err(AppError::Validation(_))) {
            let _ = std::fs::remove_file(&real);
        }
        r?
    };
    resync(&app);
    Ok(res)
}

/// Kullanıcı gelen eşitleme dosyasını uygulamadan reddetti: dosya silinir.
#[tauri::command]
pub async fn sync_discard<R: Runtime>(app: AppHandle<R>, path: String) -> Result<(), AppError> {
    let real = sync_path(&app, &path)?;
    std::fs::remove_file(real)?;
    Ok(())
}

/// İlk eşitlemede önerilen çocuk eşleştirmesini onaylar (`merge=true`) ya da ayrı tutar.
#[tauri::command]
pub async fn sync_confirm_match<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    incoming_uid: String,
    merge: bool,
) -> Result<crate::sync::apply::ApplyResult, AppError> {
    let res = crate::sync::apply::confirm_match(&mut *db.conn()?, &incoming_uid, merge, &photo_dir(&app)?, store::today())?;
    resync(&app);
    Ok(res)
}

// ---------- Takvim sürümü güncellemesi ----------

/// Son takvim güncellemesinin özeti ("Aşı takvimi güncellendi"); yoksa/kapatıldıysa `None`.
#[tauri::command]
pub async fn schedule_update_summary(db: State<'_, Db>) -> Result<Option<crate::reconcile::ScheduleUpdate>, AppError> {
    let conn = db.conn()?;
    let lang = crate::i18n::from_db(&conn);
    Ok(crate::reconcile::load_summary(&conn)?.map(|mut u| {
        // sabit uyarı ve kaynak satırı seçili dilde (saklanan JSON'daki Türkçe metin yerine)
        u.disclaimer = crate::i18n::t(lang, "u.disclaimer", &[]);
        if let Some(src) = crate::i18n::raw(lang, &format!("src.{}", crate::calendar::catalog().surum)) {
            u.kaynak = src.to_string();
        }
        u
    }))
}

#[tauri::command]
pub async fn schedule_update_dismiss(db: State<'_, Db>) -> Result<(), AppError> {
    crate::reconcile::dismiss_summary(&*db.conn()?)
}

// ---------- Büyüme ----------

#[tauri::command]
pub async fn list_growth(db: State<'_, Db>, child_id: i64) -> Result<Vec<Growth>, AppError> {
    store::list_growth(&*db.conn()?, child_id)
}

#[tauri::command]
pub async fn add_growth(db: State<'_, Db>, child_id: i64, input: GrowthInput) -> Result<Growth, AppError> {
    store::add_growth(&mut *db.conn()?, child_id, &input, store::today())
}

#[tauri::command]
pub async fn update_growth(db: State<'_, Db>, id: i64, input: GrowthInput) -> Result<Growth, AppError> {
    store::update_growth(&mut *db.conn()?, id, &input, store::today())
}

#[tauri::command]
pub async fn delete_growth(db: State<'_, Db>, id: i64) -> Result<(), AppError> {
    store::delete_growth(&*db.conn()?, id)
}

/// WHO persentilleri; cinsiyet yoksa `available=false` ve `reason` dolu döner.
#[tauri::command]
pub async fn growth_percentiles(db: State<'_, Db>, child_id: i64) -> Result<GrowthPercentiles, AppError> {
    growth::child_percentiles(&*db.conn()?, child_id)
}

/// P3/P15/P50/P85/P97 eğrileri (0-60 ay, aylık) grafik için.
#[tauri::command]
pub async fn growth_curves(db: State<'_, Db>, child_id: i64) -> Result<GrowthCurves, AppError> {
    growth::child_curves(&*db.conn()?, child_id)
}

// ---------- Aşı sonrası tepki günlüğü ----------

#[tauri::command]
pub async fn list_reactions(db: State<'_, Db>, child_id: i64) -> Result<Vec<Reaction>, AppError> {
    store::list_reactions(&*db.conn()?, child_id)
}

#[tauri::command]
pub async fn add_reaction(db: State<'_, Db>, child_id: i64, input: ReactionInput) -> Result<Reaction, AppError> {
    store::add_reaction(&mut *db.conn()?, child_id, &input, store::today())
}

#[tauri::command]
pub async fn update_reaction(db: State<'_, Db>, id: i64, input: ReactionInput) -> Result<Reaction, AppError> {
    store::update_reaction(&mut *db.conn()?, id, &input, store::today())
}

#[tauri::command]
pub async fn delete_reaction(db: State<'_, Db>, id: i64) -> Result<(), AppError> {
    store::delete_reaction(&*db.conn()?, id)
}

// ---------- Fotoğraflar ----------

/// Yerel katmanın hazırladığı iki JPEG'i (ana <= 3 MB, eşitleme <= 600 KB) uygulama veri dizinine
/// rastgele adlarla kopyalar, SHA-256 hesaplar ve kaydı ekler. `profil` ise eski profil fotoğrafı
/// (kayıt + dosyalar) değiştirilir. Kaynak yollar yalnızca düz dosya ve JPEG olabilir.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub async fn photo_import<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    child_id: i64,
    kind: String,
    dose_id: Option<i64>,
    main_path: String,
    sync_path: String,
    taken_on: Option<String>,
) -> Result<Photo, AppError> {
    crate::validate::photo_kind(&kind)?;
    let main = photos::read_source(&main_path, crate::validate::PHOTO_MAIN_MAX, "Fotoğraf")?;
    let sync = photos::read_source(&sync_path, crate::validate::PHOTO_SYNC_MAX, "Küçültülmüş fotoğraf")?;
    let dir = photo_dir(&app)?;
    let sha256 = photos::sha256_hex(&main);
    let file_name = photos::write_new(&dir, &main)?;
    let sync_file_name = match photos::write_new(&dir, &sync) {
        Ok(n) => n,
        Err(e) => {
            photos::remove_files(&dir, &[file_name]);
            return Err(e);
        }
    };
    let files = PhotoFiles { sha256, file_name: file_name.clone(), sync_file_name: sync_file_name.clone() };
    let res = store::add_photo(&mut *db.conn()?, child_id, &kind, dose_id, taken_on.as_deref(), &files, store::today());
    match res {
        Ok((photo, replaced)) => {
            photos::remove_files(&dir, &replaced);
            Ok(photo)
        }
        Err(e) => {
            photos::remove_files(&dir, &[file_name, sync_file_name]);
            Err(e)
        }
    }
}

#[tauri::command]
pub async fn photo_list(db: State<'_, Db>, child_id: i64) -> Result<Vec<Photo>, AppError> {
    store::list_photos(&*db.conn()?, child_id)
}

#[tauri::command]
pub async fn photo_update(db: State<'_, Db>, id: i64, update: PhotoUpdate) -> Result<Photo, AppError> {
    store::update_photo(&mut *db.conn()?, id, &update, store::today())
}

/// Kaydı ve iki dosyayı (ana + eşitleme) siler.
#[tauri::command]
pub async fn photo_delete<R: Runtime>(app: AppHandle<R>, db: State<'_, Db>, id: i64) -> Result<(), AppError> {
    let files = store::delete_photo(&mut *db.conn()?, id)?;
    photos::remove_files(&photo_dir(&app)?, &files);
    Ok(())
}

/// JPEG'i base64 (düz, `data:` öneki YOK) döndürür. `variant`: "main" | "sync".
/// Ön yüz `data:image/jpeg;base64,` + sonuç ile gösterir (CSP `img-src` zaten `data:` izinli).
#[tauri::command]
pub async fn photo_data<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    id: i64,
    variant: String,
) -> Result<String, AppError> {
    let p = store::get_photo(&*db.conn()?, id)?;
    let name = match variant.as_str() {
        "main" => p.file_name,
        "sync" => p.sync_file_name,
        _ => return Err(AppError::validation("Geçersiz fotoğraf türü (main ya da sync).")),
    };
    Ok(STANDARD.encode(photos::read_file(&photo_dir(&app)?, &name)?))
}

// ---------- Rapor ve paylaşma ----------

/// Çocuğun raporunu veritabanından üretir (bugünün tarihi sunucuda alınır).
fn make_report(db: &Db, child_id: i64, options: ReportOptions) -> AppResult<(String, Child)> {
    let conn = db.conn()?;
    let child = store::get_child(&conn, child_id)?;
    let doses = store::list_doses(&conn, child_id)?;
    let doctor = match child.doctor_id {
        Some(id) => Some(store::get_contact(&conn, id)?),
        None => None,
    };
    let text = report::build_report_l(crate::i18n::from_db(&conn), &child, doctor.as_ref(), &doses, options, store::today());
    Ok((text, child))
}

#[tauri::command]
pub async fn build_report(db: State<'_, Db>, child_id: i64, options: ReportOptions) -> Result<String, AppError> {
    Ok(make_report(&db, child_id, options)?.0)
}

/// Raporu seçilen kanalla açar. Alıcı yalnızca `contact_id` ile veritabanından okunur;
/// URL ve metin tamamen Rust'ta kurulur.
///
/// `system`: mobilde yerel paylaşım menüsü; MASAÜSTÜNDE desteklenmez ve Doğrulama hatası döner
/// (ön yüz bu durumda `build_report` metnini panoya kopyalamalıdır).
#[tauri::command]
pub async fn share_report<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    child_id: i64,
    options: ReportOptions,
    channel: ShareChannel,
    contact_id: Option<i64>,
) -> Result<(), AppError> {
    let (text, child) = make_report(&db, child_id, options)?;
    let contact = match contact_id {
        Some(id) => Some(store::get_contact(&*db.conn()?, id)?),
        None => None,
    };
    let subject = format!("Aşı Karnesi — {}", report::sanitize(&child.name, 60));
    let phone = contact.as_ref().and_then(|c| c.phone.as_deref());
    let email = contact.as_ref().and_then(|c| c.email.as_deref());
    match channel {
        ShareChannel::System => {
            #[cfg(mobile)]
            {
                use tauri_plugin_asi_share::ShareExt;
                app.share().share_text(&text).map_err(|e| {
                    eprintln!("[asi-takvimi] paylaşım menüsü açılamadı: {e}");
                    AppError::validation("Paylaşım menüsü açılamadı.")
                })
            }
            #[cfg(not(mobile))]
            {
                Err(AppError::validation(
                    "Bu cihazda sistem paylaşım menüsü yok. Raporu kopyalayıp istediğiniz uygulamaya yapıştırın.",
                ))
            }
        }
        ShareChannel::Whatsapp => share::open(&app, &share::whatsapp_url(phone, Some(&text))?),
        ShareChannel::Email => share::open(&app, &share::mailto_url(email, &subject, Some(&text))?),
        ShareChannel::Sms => share::open(&app, &share::sms_url(phone, &text, cfg!(target_os = "ios"))?),
    }
}

/// Tıbbi bilginin resmî kaynağını (sabit adres) sistem tarayıcısında açar.
#[tauri::command]
pub async fn open_source<R: Runtime>(app: AppHandle<R>, link: SourceLink) -> Result<(), AppError> {
    share::open_source(&app, link)
}

/// Ülke takviminin resmî kaynak sayfası.
#[tauri::command]
pub async fn open_country_source<R: Runtime>(app: AppHandle<R>, country: String) -> Result<(), AppError> {
    share::open_country_source(&app, &country)
}

/// Kayıtlı kişiyi arar / WhatsApp sohbeti açar / boş e-posta başlatır.
#[tauri::command]
pub async fn contact_action<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    contact_id: i64,
    action: ContactAction,
) -> Result<(), AppError> {
    let c = store::get_contact(&*db.conn()?, contact_id)?;
    let url = match action {
        ContactAction::Call => share::tel_url(c.phone.as_deref().ok_or_else(no_phone)?)?,
        ContactAction::Whatsapp => share::whatsapp_url(Some(c.phone.as_deref().ok_or_else(no_phone)?), None)?,
        ContactAction::Email => share::mailto_url(
            Some(c.email.as_deref().ok_or_else(|| AppError::validation("Bu kişi için e-posta adresi kayıtlı değil."))?),
            "",
            None,
        )?,
    };
    share::open(&app, &url)
}

fn no_phone() -> AppError {
    AppError::validation("Bu kişi için telefon numarası kayıtlı değil.")
}

// ---------- Bildirimler ----------

#[tauri::command]
pub async fn reschedule_notifications<R: Runtime>(app: AppHandle<R>) -> Result<RescheduleReport, AppError> {
    reschedule(&app)
}

/// "granted" | "denied" | "prompt" | "unsupported". `request=true` ise sistem izin penceresini açar.
#[tauri::command]
pub async fn notification_permission<R: Runtime>(app: AppHandle<R>, request: bool) -> Result<String, AppError> {
    if let Some(p) = crate::demo::forced_permission() {
        return Ok(p);
    }
    #[cfg(mobile)]
    {
        use tauri_plugin_notification::{NotificationExt, PermissionState};
        let n = app.notification();
        let st = if request { n.request_permission() } else { n.permission_state() }
            .map_err(AppError::internal)?;
        // İzin istendiyse ya da (ör. Ayarlar'dan) değiştiyse yeniden kur; değişmediyse açılıştaki
        // kurulum yeterli.
        let granted = matches!(st, PermissionState::Granted);
        let changed = notify::note_permission(granted);
        if granted && (changed || request) {
            resync(&app);
        }
        Ok(match st {
            PermissionState::Granted => "granted",
            PermissionState::Denied => "denied",
            _ => "prompt",
        }
        .to_string())
    }
    #[cfg(not(mobile))]
    {
        let _ = (app, request);
        Ok("unsupported".to_string())
    }
}

// ---------- Alarm (iOS AlarmKit) ----------

/// "unsupported" | "not_determined" | "authorized" | "denied". Android ve masaüstünde "unsupported".
#[tauri::command]
pub async fn alarm_status<R: Runtime>(app: AppHandle<R>) -> Result<String, AppError> {
    alarm::status(&app)
}

/// Gerekirse sistem yetki penceresini açar; sonuç `alarm_status` ile aynı değerlerdir.
/// Reddedilmişse açık olan `alarm_enabled` ayarı kapatılır.
#[tauri::command]
pub async fn alarm_request<R: Runtime>(app: AppHandle<R>, db: State<'_, Db>) -> Result<String, AppError> {
    let st = alarm::request(&app)?;
    if st == "denied" {
        store::set_setting(&*db.conn()?, "alarm_enabled", "0")?;
    }
    resync(&app);
    Ok(st)
}

// ---------- Takvime ekle ----------

/// Dozu takvime ekleme ekranını açar. Başlık/tarih/açıklama burada veritabanından kurulur.
#[tauri::command]
pub async fn add_dose_to_calendar<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    dose_id: i64,
) -> Result<(), AppError> {
    #[cfg(not(mobile))]
    {
        let _ = (&app, &db, dose_id);
        Err(AppError::validation("Bu cihazda takvim entegrasyonu yok."))
    }
    #[cfg(mobile)]
    {
        use tauri_plugin_asi_native::{NativeError, NativeExt};
        let event = {
            let conn = db.conn()?;
            let dose = store::get_dose(&conn, dose_id)?;
            if !matches!(dose.status.as_str(), "planned" | "postponed") {
                return Err(AppError::validation("Bu doz zaten kaydedilmiş; takvime eklenecek bir şey yok."));
            }
            let date = crate::validate::parse_date(&dose.due_date, "Vade tarihi")?;
            let now = chrono::Local::now();
            if date < now.date_naive() {
                return Err(AppError::validation("Geçmiş tarihli doz takvime eklenemez."));
            }
            let child = store::get_child(&conn, dose.child_id)?;
            let settings = store::get_settings(&conn)?;
            let lang = crate::i18n::Lang::from_code(&settings["dil"]);
            let label = |d: &store::Dose| {
                let name = if d.is_custom {
                    d.vaccine_name.clone()
                } else {
                    calendar::short_name(&d.vaccine_code).unwrap_or(&d.vaccine_name).to_string()
                };
                format!("{} {}", crate::i18n::iso(lang, &name), crate::i18n::dose_label(lang, &d.dose_label))
            };
            // İstenen doz önce; aynı gün aynı çocuğun bekleyen diğer dozları (toplam en çok 4).
            let mut labels = vec![label(&dose)];
            for d in store::list_doses(&conn, dose.child_id)? {
                if d.id != dose.id && d.due_date == dose.due_date && matches!(d.status.as_str(), "planned" | "postponed") {
                    labels.push(label(&d));
                }
            }
            crate::event::build(
                &child.name,
                &labels,
                date,
                settings["notify_hide_content"] == "1",
                settings["reminder_hour"].parse().unwrap_or(10),
                lang,
                now,
            )
        };
        app.native().add_to_calendar(event.payload()).map_err(|e| match e {
            NativeError::NoCalendarApp => {
                AppError::validation("Bu cihazda takvim uygulaması bulunamadı. Bir takvim uygulaması kurup tekrar deneyin.")
            }
            NativeError::Unsupported => AppError::validation("Bu cihazda takvim entegrasyonu yok."),
            NativeError::Other(d) => AppError::internal(d),
        })
    }
}

// ---------- Yedek ----------

fn check_b64_len(s: &str) -> AppResult<()> {
    if s.len() > MAX_BACKUP_BYTES / 3 * 4 + 8 {
        return Err(AppError::backup("Yedek dosyası çok büyük (en fazla 64 MB)."));
    }
    Ok(())
}

/// Parola ile şifrelenmiş yedeği base64 metin olarak döndürür.
#[tauri::command]
pub async fn export_backup<R: Runtime>(app: AppHandle<R>, db: State<'_, Db>, password: String) -> Result<String, AppError> {
    let password = Zeroizing::new(password);
    let bytes = backup::export(&*db.conn()?, &password, DEFAULT_KDF, &photo_dir(&app)?)?;
    Ok(STANDARD.encode(bytes))
}

#[tauri::command]
pub async fn import_backup<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    data_base64: String,
    password: String,
) -> Result<ImportSummary, AppError> {
    let password = Zeroizing::new(password);
    check_b64_len(&data_base64)?;
    let bytes = STANDARD
        .decode(data_base64.trim())
        .map_err(|_| AppError::backup("Yedek dosyası geçersiz."))?;
    let s = backup::import(&mut *db.conn()?, &bytes, &password, store::today(), &photo_dir(&app)?)?;
    sweep_photos(&app);
    resync(&app);
    Ok(s)
}

/// Sistem "kaydet" penceresini açıp yedeği dosyaya yazar. İptal edilirse `None`, başarıda dosya adı/URI.
/// Yazma Rust tarafında (tauri-plugin-fs `open`) yapılır: Android content:// ve iOS URL'leri çalışır,
/// ön yüze dosya sistemi izni verilmez.
#[tauri::command]
pub async fn save_backup_file<R: Runtime>(
    app: AppHandle<R>,
    password: String,
) -> Result<Option<String>, AppError> {
    let password = Zeroizing::new(password);
    use tauri_plugin_dialog::DialogExt;
    use tauri_plugin_fs::{FsExt, OpenOptions};
    tauri::async_runtime::spawn_blocking(move || -> AppResult<Option<String>> {
        let bytes = {
            let db = app.state::<Db>();
            let conn = db.conn()?;
            backup::export(&conn, &password, DEFAULT_KDF, &photo_dir(&app)?)?
        };
        let name = format!("asi-takvimi-yedek-{}.asitakvimi", chrono::Local::now().format("%Y-%m-%d"));
        let Some(path) = app
            .dialog()
            .file()
            .set_file_name(name)
            .add_filter("Aşı Takvimi yedeği", &["asitakvimi"])
            .blocking_save_file()
        else {
            return Ok(None);
        };
        let shown = path.to_string();
        let mut opts = OpenOptions::new();
        opts.write(true).truncate(true).create(true);
        let mut f = app.fs().open(path, opts).map_err(AppError::internal)?;
        f.write_all(&bytes).map_err(AppError::internal)?;
        f.flush().map_err(AppError::internal)?;
        Ok(Some(shown))
    })
    .await
    .map_err(AppError::internal)?
}

/// Sistem "aç" penceresiyle yedek seçtirir ve içe aktarır. İptalde `None`.
/// Dosya boyutu 64 MB + 1 bayta kadar okunur; fazlası reddedilir.
#[tauri::command]
pub async fn load_backup_file<R: Runtime>(
    app: AppHandle<R>,
    password: String,
) -> Result<Option<ImportSummary>, AppError> {
    let password = Zeroizing::new(password);
    use tauri_plugin_dialog::DialogExt;
    use tauri_plugin_fs::{FsExt, OpenOptions};
    let res = tauri::async_runtime::spawn_blocking(move || -> AppResult<Option<ImportSummary>> {
        let Some(path) = app.dialog().file().blocking_pick_file() else {
            return Ok(None);
        };
        let mut opts = OpenOptions::new();
        opts.read(true);
        let f = app.fs().open(path, opts).map_err(AppError::internal)?;
        let mut buf = Vec::new();
        f.take(MAX_BACKUP_BYTES as u64 + 1)
            .read_to_end(&mut buf)
            .map_err(AppError::internal)?;
        let db = app.state::<Db>();
        let s = backup::import(&mut *db.conn()?, &buf, &password, store::today(), &photo_dir(&app)?)?;
        sweep_photos(&app);
        resync(&app);
        Ok(Some(s))
    })
    .await
    .map_err(AppError::internal)?;
    res
}

/// e-Nabız aşı kartı: sistem "aç" penceresiyle PDF seçtirir, cihazda okur, çocuğun dozlarıyla eşler.
/// Hiçbir şey yazmaz; iptalde `None`. Dosya okuma Rust tarafında (Android content://, iOS URL).
#[tauri::command]
pub async fn enabiz_pick<R: Runtime>(app: AppHandle<R>, child_id: i64) -> Result<Option<crate::enabiz::Preview>, AppError> {
    use tauri_plugin_dialog::DialogExt;
    use tauri_plugin_fs::{FsExt, OpenOptions};
    let res = tauri::async_runtime::spawn_blocking(move || -> AppResult<Option<crate::enabiz::Preview>> {
        let Some(path) = app.dialog().file().add_filter("PDF", &["pdf"]).blocking_pick_file() else {
            return Ok(None);
        };
        let mut opts = OpenOptions::new();
        opts.read(true);
        let f = app.fs().open(path, opts).map_err(AppError::internal)?;
        let mut buf = Vec::new();
        f.take(crate::enabiz::MAX_PDF_BYTES as u64 + 1)
            .read_to_end(&mut buf)
            .map_err(AppError::internal)?;
        let card = crate::enabiz::parse_text(&crate::enabiz::pdf_text(&buf)?);
        let db = app.state::<Db>();
        let conn = db.conn()?;
        let child = store::get_child(&conn, child_id)?;
        let birth = crate::validate::parse_date(&child.birth_date, "Doğum tarihi")?;
        let doses = store::list_doses(&conn, child_id)?;
        Ok(Some(crate::enabiz::preview(&card, birth, &doses, store::today())?))
    })
    .await
    .map_err(AppError::internal)?;
    res
}

/// Kâğıt aşı kartı: telefonda okunmuş yazı satırlarından önizleme (yalnızca Türkiye takvimi).
/// Hiçbir şey yazmaz; yazma `enabiz_apply` ile, kullanıcının düzelttiği tarihlerle yapılır.
#[tauri::command]
pub async fn card_ocr_preview(
    db: State<'_, Db>,
    child_id: i64,
    lines: Vec<crate::kart_okuma::OcrLine>,
) -> Result<crate::enabiz::Preview, AppError> {
    let conn = db.conn()?;
    let child = store::get_child(&conn, child_id)?;
    if child.country != crate::calendar::DEFAULT_COUNTRY {
        return Err(AppError::validation("Kart okuma yalnızca Türkiye aşı kartı için çalışır."));
    }
    let today = store::today();
    let card = crate::kart_okuma::card_from_lines(&lines, today);
    crate::gunluk::info(&format!("kart okuma: {} satır, {} doz bulundu", lines.len().min(crate::kart_okuma::MAX_LINES), card.entries.len()));
    if card.entries.is_empty() {
        return Err(AppError::validation("Fotoğrafta aşı adı ve tarih okunamadı. Kartı düz bir yüzeyde, iyi ışıkta ve tamamı görünecek şekilde yeniden çekin."));
    }
    let birth = crate::validate::parse_date(&child.birth_date, "Doğum tarihi")?;
    let doses = store::list_doses(&conn, child_id)?;
    crate::enabiz::preview(&card, birth, &doses, today)
}

/// Önizlemede seçilen satırları yazar (`note`: boş not alanlarına, kullanıcının dilinde).
#[tauri::command]
pub async fn enabiz_apply<R: Runtime>(
    app: AppHandle<R>,
    db: State<'_, Db>,
    child_id: i64,
    items: Vec<crate::enabiz::ImportItem>,
    note: Option<String>,
) -> Result<usize, AppError> {
    let n = crate::enabiz::apply(&mut *db.conn()?, child_id, &items, note.as_deref(), store::today())?;
    resync(&app);
    Ok(n)
}

/// Yalnızca debug derlemesi: ekran görüntüsü için kurgu veri / açılış rotası (bkz. demo.rs). Release'te `None`.
#[tauri::command]
pub async fn debug_boot<R: Runtime>(app: AppHandle<R>, db: State<'_, Db>) -> Result<Option<crate::demo::DebugBoot>, AppError> {
    let b = crate::demo::boot(&mut *db.conn()?, store::today())?;
    if b.is_some() {
        resync(&app);
    }
    Ok(b)
}

// ---------- Eşitleme öncesi otomatik yedekler ----------

#[tauri::command]
pub async fn auto_backups<R: Runtime>(app: AppHandle<R>) -> Result<Vec<crate::oto_yedek::AutoBackup>, AppError> {
    crate::oto_yedek::list(&auto_dir(&app)?)
}

#[tauri::command]
pub async fn auto_backup_restore<R: Runtime>(app: AppHandle<R>, db: State<'_, Db>, name: String) -> Result<ImportSummary, AppError> {
    let s = {
        let mut conn = db.conn()?;
        crate::oto_yedek::restore(&mut conn, &auto_dir(&app)?, &name, &photo_dir(&app)?, store::today(), chrono::Local::now().naive_local())
    };
    match &s {
        Ok(x) => crate::gunluk::info(&format!("otomatik yedek geri yüklendi: {} çocuk, {} aşı", x.children, x.doses)),
        Err(e) => crate::gunluk::warn(&format!("otomatik yedek geri yüklenemedi: {e}")),
    }
    let s = s?;
    sweep_photos(&app);
    resync(&app);
    Ok(s)
}

// ---------- Hata kaydı ----------

#[tauri::command]
pub async fn error_log_read() -> Result<String, AppError> {
    Ok(crate::gunluk::read())
}

#[tauri::command]
pub async fn error_log_clear() -> Result<(), AppError> {
    crate::gunluk::clear();
    Ok(())
}

/// Ön yüzde yakalanmamış hata (JS). Metin kısaltılır ve tek satıra indirilir.
#[tauri::command]
pub async fn error_log_client(message: String) -> Result<(), AppError> {
    crate::gunluk::error(&format!("arayüz: {}", message.chars().take(500).collect::<String>()));
    Ok(())
}

/// Kaydı sistem paylaşım menüsüyle düz metin olarak paylaşır (geliştiriciye göndermek için).
#[tauri::command]
pub async fn error_log_share<R: Runtime>(app: AppHandle<R>) -> Result<(), AppError> {
    let log = crate::gunluk::read();
    if log.trim().is_empty() {
        return Err(AppError::validation("Hata kaydı boş."));
    }
    let text = format!("Aşı Takvimi hata kaydı ({} {})\n\n{log}", std::env::consts::OS, env!("CARGO_PKG_VERSION"));
    #[cfg(mobile)]
    {
        use tauri_plugin_asi_share::ShareExt;
        app.share().share_text(&text).map_err(|e| {
            crate::gunluk::warn(&format!("paylaşım menüsü açılamadı: {e}"));
            AppError::validation("Paylaşım menüsü açılamadı.")
        })
    }
    #[cfg(not(mobile))]
    {
        let _ = (app, text);
        Err(AppError::validation(
            "Bu cihazda sistem paylaşım menüsü yok. Raporu kopyalayıp istediğiniz uygulamaya yapıştırın.",
        ))
    }
}
