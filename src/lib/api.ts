// Tüm Tauri komutları için tipli sarmalayıcılar. Rust tarafındaki alan adları snake_case'tir;
// komutların ÜST DÜZEY argüman adları ise Tauri kuralı gereği camelCase gönderilir (childId, markPastDone...).
import { invoke } from "@tauri-apps/api/core";
import type { VoiceTarget } from "./voice";

export type Gender = "k" | "e" | null;
export type DoseStatus = "planned" | "done" | "postponed" | "skipped";

export interface Child {
  id: number;
  name: string;
  birth_date: string; // YYYY-AA-GG
  gender: Gender;
  color: number; // 0..15
  photo_path: string | null;
  doctor_id: number | null;
  created_at: string;
  uid: string; // kararlı global kimlik
  updated_at: string;
  /** Aşı takviminin ülkesi (ISO kodu, "TR" varsayılan). */
  country: string;
}
export interface ChildInput {
  name: string;
  birth_date: string;
  gender?: Gender;
  color?: number;
  photo_path?: string | null;
  /** Verilmezse eklemede Türkiye, güncellemede değişmez. */
  country?: string | null;
}
export interface Dose {
  id: number;
  child_id: number;
  vaccine_code: string; // katalog kodu ya da "OZEL"
  vaccine_name: string;
  dose_label: string;
  due_date: string;
  status: DoseStatus;
  done_date: string | null;
  place: string | null;
  lot_no: string | null;
  note: string | null;
  is_custom: boolean;
  schedule_version: string;
  uid: string;
  updated_at: string;
  /** Önceki doz geç yapıldığı için vade, doğum + takvim yaşından daha geç (hesaplanır). */
  shifted: boolean;
  /** Doz çocuğun doğum kohortuna uygun değilse Türkçe neden (normalde bu dozlar üretilmez). */
  uygun_degil?: string | null;
}
export interface DoseUpdate {
  status: DoseStatus;
  done_date?: string | null; // status=done için; verilmezse bugün
  due_date?: string | null; // erteleme için yeni vade
  place?: string | null;
  lot_no?: string | null;
  note?: string | null;
}
export interface CustomDoseInput {
  name: string;
  dose_label: string;
  due_date: string;
  note?: string | null;
}
export interface DoseView extends Dose {
  child_name: string;
  child_color: number;
  days_left: number; // geciken için negatif
}
export interface Summary {
  today: string;
  days: number;
  overdue: DoseView[];
  upcoming: DoseView[];
}
export interface CatalogDose {
  doz: number; etiket: string; yas_ay: number; yas_metin: string;
  /** Önceki dozdan en az kaç gün sonra (CDC telafi tablosu); ilk dozlarda null. */
  min_ara_gun: number | null; min_ara_not: string | null;
  /** Aralığın ölçüleceği önceki doz (başka aşıdan olabilir); yoksa aynı aşının bir önceki dozu. */
  onceki?: { kod: string; etiket: string } | null;
  /** Doğum kohortu kuralları: bu tarihten (YYYY-AA-GG) önce doğanlara doz üretilmez. */
  dogum_en_erken?: string | null;
  /** Programın başlangıcı; vade = max(doğum + yas_ay, baslangic). */
  baslangic?: string | null;
  /** baslangic tarihinde bu aydan büyük/eşit çocuğa üretilmez. */
  yas_ust_ay?: number | null;
  kaynak_not?: string | null;
}
export interface CatalogVaccineText { ad: string; kisa_ad: string; tam_ad: string; aciklama: string }
export interface CatalogVaccine {
  /** Takvimin ülkesi ("TR", "DE", ... "WHO"). */
  ulke: string;
  kod: string; ad: string; kisa_ad: string; tam_ad: string; aciklama: string; dozlar: CatalogDose[];
  /** Koruduğu hastalıklar ("difteri", "polio", "hepb"...); Türkiye ile karşılaştırma için. */
  hastaliklar?: string[];
  /** Ülke takvimlerinde "en"/"ar" çevirisi (Türkiye'ninki catalog.en/ar.ts'de). */
  ceviri?: Partial<Record<"en" | "ar", CatalogVaccineText>>;
}
export interface CatalogCountry {
  ulke: string;
  ulke_ad: Partial<Record<"tr" | "en" | "ar", string>>;
  /** "turkiye", "avrupa", "amerika", "orta_dogu", "asya", "okyanusya", "afrika", "dunya" */
  bolge: string;
  surum: string; kaynak_ozet: string; kaynak_url: string;
  /** Kaynak satırının üstündeki kısa not (dile göre). */
  duyuru?: Partial<Record<"tr" | "en" | "ar", string>>;
}
export interface Catalog {
  surum: string; kaynak_ozet: string; kaynak_url: string;
  asilar: CatalogVaccine[];
  ozel_oneriler: { ulke: string; ad: string; not: string }[];
  ulkeler: CatalogCountry[];
}
export type SettingKey =
  | "reminder_days_before" | "reminder_hour" | "overdue_repeat_days" | "theme" | "lock_enabled"
  | "notify_hide_content" | "alarm_enabled" | "grip_hatirlatma" | "takvim_guncelleme_ozeti" | "takvim_bildirim_surum"
  /** Rust metinlerinin dili (bildirim, rapor, takvim olayı, hata iletileri); dil değişince ve açılışta yazın. */
  | "dil";
export type Settings = Record<SettingKey, string>;
export interface RescheduleReport { supported: boolean; permission_granted: boolean; scheduled: number }
export type NotificationPermission = "granted" | "denied" | "prompt" | "unsupported";
/** iOS 26+ AlarmKit yetki durumu; Android, masaüstü ve eski iOS'ta "unsupported". */
export type AlarmStatus = "unsupported" | "not_determined" | "authorized" | "denied";
export interface ImportSummary { children: number; doses: number }

/** Eşitleme öncesi otomatik yedek (bkz. src-tauri/src/oto_yedek.rs). `created` yerel saat: YYYY-AA-GGTSS:DD:ss. */
export interface AutoBackup { name: string; kind: "sync" | "restore"; created: string; bytes: number }

/** e-Nabız aşı kartı önizlemesi (bkz. src-tauri/src/enabiz.rs). */
export type ENabizAction = "mark" | "custom" | "same" | "differs" | "invalid";
export interface ENabizItem {
  name: string;
  label: string;
  date: string;
  dose_id: number | null;
  vaccine_code: string;
  action: ENabizAction;
  existing_date: string | null;
}
export interface ENabizPreview {
  person: string | null;
  birth_date: string | null;
  birth_matches: boolean;
  items: ENabizItem[];
  pending: { name: string; label: string; date: string | null }[];
}
export interface ENabizImportItem { dose_id: number | null; name: string; label: string; date: string }

export type ContactRole = "aile_hekimi" | "cocuk_doktoru" | "diger";
export interface Contact { uid: string; updated_at: string; id: number; name: string; role: ContactRole; phone: string | null; email: string | null; note: string | null; created_at: string }
export interface ContactInput { name: string; role: ContactRole; phone: string | null; email: string | null; note: string | null }
export interface ReportOptions { include_planned: boolean; include_details: boolean }
export type ShareChannel = "system" | "whatsapp" | "email" | "sms";
export type ContactAction = "call" | "whatsapp" | "email";
/** Tıbbi bilginin resmî kaynakları; adresler Rust tarafında sabit (share.rs SourceLink). */
export type SourceLink = "schedule" | "card" | "updates" | "adult" | "who_growth";

// ---------- Büyüme (WHO persentil), tepki günlüğü, fotoğraflar ----------

export interface Growth {
  id: number; uid: string; child_id: number;
  measured_on: string; // YYYY-AA-GG
  weight_g: number | null; length_mm: number | null; head_mm: number | null;
  note: string | null; created_at: string; updated_at: string;
}
/** En az bir ölçüm zorunlu. Kilo 300-40000 g, boy 300-1300 mm, baş 200-600 mm. */
export interface GrowthInput {
  measured_on: string;
  weight_g?: number | null; length_mm?: number | null; head_mm?: number | null;
  note?: string | null;
}
export interface MeasureResult { value: number; z: number; percentile: number } // value: kg ya da cm
export interface GrowthPercentile {
  growth_id: number; measured_on: string; age_months: number;
  weight: MeasureResult | null; length: MeasureResult | null; head: MeasureResult | null; // 0-60 ay dışında null
}
/** `available=false` ise (cinsiyet girilmemiş) `items` boştur ve `reason` kullanıcıya gösterilebilir. */
export interface GrowthPercentiles { available: boolean; reason: string | null; items: GrowthPercentile[] }
export interface CurvePoint { month: number; p3: number; p15: number; p50: number; p85: number; p97: number }
/** Kilo kg, boy ve baş çevresi cm; 0-60 ay, aylık (61 nokta). */
export interface GrowthCurves {
  available: boolean; reason: string | null;
  weight: CurvePoint[]; length: CurvePoint[]; head: CurvePoint[];
}

export type Symptom =
  | "ates" | "kizariklik" | "sislik" | "huzursuzluk" | "uyku" | "istahsizlik" | "kusma" | "dokuntu" | "diger";
export interface Reaction {
  id: number; uid: string; child_id: number; dose_id: number | null;
  observed_on: string;
  fever_c10: number | null; // derece x 10 (36,8 = 368); 340-430
  symptoms: Symptom[]; note: string | null; created_at: string; updated_at: string;
}
/** Ateş, belirti ya da nottan en az biri zorunlu. */
export interface ReactionInput {
  dose_id?: number | null; observed_on: string;
  fever_c10?: number | null; symptoms?: Symptom[]; note?: string | null;
}

export type PhotoKind = "kart" | "etiket" | "profil";
export interface Photo {
  id: number; uid: string; child_id: number;
  dose_id: number | null; // kind=etiket için zorunlu
  kind: PhotoKind; taken_on: string; sort_order: number; note: string | null;
  sha256: string; file_name: string; sync_file_name: string;
  created_at: string; updated_at: string;
}
/** Alanlar verilmezse değişmez; `note: ""` notu siler. */
export interface PhotoUpdate { note?: string | null; taken_on?: string | null; sort_order?: number | null }
export type PhotoVariant = "main" | "sync";

/** Rust'tan gelen hata: `message` kullanıcıya gösterilebilir Türkçe metindir. */
export interface AppError { code: "validation" | "not_found" | "backup" | "internal"; message: string }

export function errorMessage(e: unknown): string {
  if (e && typeof e === "object" && "message" in e) return String((e as AppError).message);
  return "Beklenmeyen bir hata oluştu.";
}

export const api = {
  getCatalog: () => invoke<Catalog>("get_catalog"),
  listChildren: () => invoke<Child[]>("list_children"),
  addChild: (input: ChildInput, markPastDone: boolean) =>
    invoke<Child>("add_child", { input, markPastDone }),
  updateChild: (id: number, input: ChildInput) => invoke<Child>("update_child", { id, input }),
  deleteChild: (id: number) => invoke<void>("delete_child", { id }),
  listDoses: (childId: number) => invoke<Dose[]>("list_doses", { childId }),
  updateDose: (id: number, update: DoseUpdate) => invoke<Dose>("update_dose", { id, update }),
  bulkMarkDoses: (ids: number[], status: DoseStatus, doneDate?: string | null) =>
    invoke<number>("bulk_mark_doses", { ids, status, doneDate: doneDate ?? null }),
  /** PDF seçtirir ve okur; hiçbir şey yazmaz. İptalde `null`. */
  enabizPick: (childId: number) => invoke<ENabizPreview | null>("enabiz_pick", { childId }),
  /** Kâğıt kart: telefonda okunan satırlardan önizleme (yazma yok). */
  cardOcrPreview: (childId: number, lines: import("./native").OcrLine[]) => invoke<ENabizPreview>("card_ocr_preview", { childId, lines }),
  /** Yalnızca debug derlemesi (ekran görüntüleri): kurgu veri / açılış rotası; release'te null. */
  debugBoot: () => invoke<{ route: string | null; lang: "tr" | "en" | "ar" | null } | null>("debug_boot"),
  enabizApply: (childId: number, items: ENabizImportItem[], note: string) =>
    invoke<number>("enabiz_apply", { childId, items, note }),
  addCustomDose: (childId: number, input: CustomDoseInput) =>
    invoke<Dose>("add_custom_dose", { childId, input }),
  getSummary: (days: number) => invoke<Summary>("get_summary", { days }),
  getSettings: () => invoke<Settings>("get_settings"),
  setSetting: (key: SettingKey, value: string) => invoke<void>("set_setting", { key, value }),
  rescheduleNotifications: () => invoke<RescheduleReport>("reschedule_notifications"),
  notificationPermission: (request: boolean) =>
    invoke<NotificationPermission>("notification_permission", { request }),
  alarmStatus: () => invoke<AlarmStatus>("alarm_status"),
  /** Gerekirse sistem yetki penceresini açar; reddedilirse alarm ayarı Rust tarafında kapatılır. */
  alarmRequest: () => invoke<AlarmStatus>("alarm_request"),
  /** Dozu takvime ekleme ekranını açar; başlık/tarih Rust'ta kurulur, yalnızca doz kimliği gider. */
  addDoseToCalendar: (doseId: number) => invoke<void>("add_dose_to_calendar", { doseId }),
  /** Parola ile şifrelenmiş yedek (base64). Parola 8-256 karakter, zorunlu. */
  exportBackup: (password: string) => invoke<string>("export_backup", { password }),
  importBackup: (dataBase64: string, password: string) =>
    invoke<ImportSummary>("import_backup", { dataBase64, password }),
  /** Sistem kaydet penceresi (.asitakvimi); iptalde null, başarıda dosya adı/URI. */
  saveBackupFile: (password: string) => invoke<string | null>("save_backup_file", { password }),
  /** Sistem aç penceresi; iptalde null. Mevcut veriyi DEĞİŞTİRİR - önce kullanıcıdan onay alın. */
  loadBackupFile: (password: string) => invoke<ImportSummary | null>("load_backup_file", { password }),
  /** Eşitleme öncesi otomatik yedekler (yeniden eskiye). */
  autoBackups: () => invoke<AutoBackup[]>("auto_backups"),
  /** Mevcut veriyi DEĞİŞTİRİR (önce şimdiki durum da yedeklenir) - önce kullanıcıdan onay alın. */
  autoBackupRestore: (name: string) => invoke<ImportSummary>("auto_backup_restore", { name }),
  errorLogRead: () => invoke<string>("error_log_read"),
  errorLogClear: () => invoke<void>("error_log_clear"),
  errorLogClient: (message: string) => invoke<void>("error_log_client", { message }),
  errorLogShare: () => invoke<void>("error_log_share"),
  listContacts: () => invoke<Contact[]>("list_contacts"),
  addContact: (input: ContactInput) => invoke<Contact>("add_contact", { input }),
  updateContact: (id: number, input: ContactInput) => invoke<Contact>("update_contact", { id, input }),
  deleteContact: (id: number) => invoke<void>("delete_contact", { id }),
  setChildDoctor: (childId: number, contactId: number | null) =>
    invoke<void>("set_child_doctor", { childId, contactId }),
  buildReport: (childId: number, options: ReportOptions) =>
    invoke<string>("build_report", { childId, options }),
  shareReport: (childId: number, options: ReportOptions, channel: ShareChannel, contactId: number | null) =>
    invoke<void>("share_report", { childId, options, channel, contactId }),
  contactAction: (contactId: number, action: ContactAction) =>
    invoke<void>("contact_action", { contactId, action }),
  openSource: (link: SourceLink) => invoke<void>("open_source", { link }),
  openCountrySource: (country: string) => invoke<void>("open_country_source", { country }),
  listGrowth: (childId: number) => invoke<Growth[]>("list_growth", { childId }),
  addGrowth: (childId: number, input: GrowthInput) => invoke<Growth>("add_growth", { childId, input }),
  updateGrowth: (id: number, input: GrowthInput) => invoke<Growth>("update_growth", { id, input }),
  deleteGrowth: (id: number) => invoke<void>("delete_growth", { id }),
  /** WHO persentilleri; cinsiyet yoksa available=false. */
  growthPercentiles: (childId: number) => invoke<GrowthPercentiles>("growth_percentiles", { childId }),
  /** P3/P15/P50/P85/P97 eğrileri (grafik için). */
  growthCurves: (childId: number) => invoke<GrowthCurves>("growth_curves", { childId }),
  listReactions: (childId: number) => invoke<Reaction[]>("list_reactions", { childId }),
  addReaction: (childId: number, input: ReactionInput) => invoke<Reaction>("add_reaction", { childId, input }),
  updateReaction: (id: number, input: ReactionInput) => invoke<Reaction>("update_reaction", { id, input }),
  deleteReaction: (id: number) => invoke<void>("delete_reaction", { id }),
  /** Yerel katmanın ürettiği iki JPEG'i (ana <= 3 MB, eşitleme <= 600 KB) içe alır; profil ise eskisini değiştirir. */
  photoImport: (
    childId: number, kind: PhotoKind, doseId: number | null,
    mainPath: string, syncPath: string, takenOn?: string | null,
  ) => invoke<Photo>("photo_import", { childId, kind, doseId, mainPath, syncPath, takenOn: takenOn ?? null }),
  photoList: (childId: number) => invoke<Photo[]>("photo_list", { childId }),
  photoUpdate: (id: number, update: PhotoUpdate) => invoke<Photo>("photo_update", { id, update }),
  /** Kaydı ve iki dosyayı siler. */
  photoDelete: (id: number) => invoke<void>("photo_delete", { id }),
  /** Düz base64 JPEG; `data:image/jpeg;base64,` önekiyle gösterin (CSP img-src data: izinli). */
  photoData: (id: number, variant: PhotoVariant) => invoke<string>("photo_data", { id, variant }),
  /** Sesli asistan/kısayol bağlantısından bekleyen hedef (varsa); okunca boşalır. Veri YAZMAZ. */
  takeVoiceLink: () => invoke<VoiceTarget | null>("take_voice_link"),

  // ---- Takvim güncelleme özeti ----
  /** Açılışta yeni katalog sürümü doz ekledi/taşıdıysa özet; kapatılana kadar döner. */
  scheduleUpdateSummary: () => invoke<ScheduleUpdate | null>("schedule_update_summary"),
  scheduleUpdateDismiss: () => invoke<void>("schedule_update_dismiss"),

  // ---- Aile eşitlemesi ----
  familyCreate: (deviceName: string) => invoke<InviteOut>("family_create", { deviceName }),
  familyInvite: () => invoke<InviteOut>("family_invite"),
  /** Kod ya da asitakvimi://aile#KOD bağlantısı; kaydetmez, yalnızca doğrular. Katılmadan önce kullanıcıya onaylatın. */
  familyJoinPreview: (codeOrUrl: string) => invoke<JoinPreview>("family_join_preview", { codeOrUrl }),
  familyJoin: (codeOrUrl: string, deviceName: string) => invoke<void>("family_join", { codeOrUrl, deviceName }),
  familyStatus: () => invoke<FamilyStatus>("family_status"),
  /** Anahtar silinir, veri kalır. */
  familyLeave: () => invoke<void>("family_leave"),
  familyRemovePeer: (deviceId: string) => invoke<void>("family_remove_peer", { deviceId }),
  /** Şifreli .asitakvimi dosya(lar)ını uygulama önbelleğine yazar; yolu native shareSyncFile'a verin. */
  syncExport: (peer?: string | null) => invoke<ExportResult>("sync_export", { peer: peer ?? null }),
  /** Dosyayı açar ama uygulamaz (yalnızca uygulama önbelleğindeki dosyalar kabul edilir). */
  syncPreview: (path: string) => invoke<SyncPreview>("sync_preview", { path }),
  /** Uygular; başarıdan ya da geçersiz dosya hatasından sonra dosya silinir. */
  syncApply: (path: string) => invoke<ApplyResult>("sync_apply", { path }),
  /** Kullanıcı dosyayı uygulamadan reddetti: dosyayı siler. */
  syncDiscard: (path: string) => invoke<void>("sync_discard", { path }),
  syncConfirmMatch: (incomingUid: string, merge: boolean) =>
    invoke<ApplyResult>("sync_confirm_match", { incomingUid, merge }),
};

export interface DoseRefInfo { vaccine_code: string; vaccine_name: string; dose_label: string }
export interface ChildChanges {
  child_id: number; child_name: string;
  added: { dose: DoseRefInfo; due_date: string }[];
  moved: { dose: DoseRefInfo; old_due: string; new_due: string }[];
  /** Güncel takvimde olmayan, silinmeyip notla işaretlenen planlı dozlar. */
  orphaned: DoseRefInfo[];
  /** Doğum kohortuna uygun olmadığı için kaldırılan boş planlı dozlar. */
  removed: DoseRefInfo[];
}
export interface ScheduleUpdate {
  to_version: string; date: string; changes: ChildChanges[];
  /** Ayrıntıların altında olduğu gibi gösterilecek sabit uyarı. */
  disclaimer: string;
  kaynak: string; kaynak_url: string; surum_tarihi: string;
}

export interface InviteOut {
  /** 24 karakter, 6x4 gruplu. Ekran görüntüsüne karşı uyarın. */
  code: string;
  /** asitakvimi://aile#KOD */
  deep_link_url: string;
  /** QR: `<path d={qr.path}>`; viewBox = `-4 -4 ${qr.size + 8} ${qr.size + 8}` (4 modül sessiz bölge). */
  qr: { size: number; path: string } | null;
}
export interface JoinPreview { fingerprint: string; already_in_family: boolean; same_family: boolean }
export interface PeerInfo { device_id: string; name: string; last_sync: string | null; pending_ops: number; pending_changes: number }
export interface ChildProposal {
  incoming_uid: string; incoming_name: string; birth_date: string; local_child_id: number; local_name: string;
}
export interface FamilyStatus {
  in_family: boolean; device_name: string | null; device_id: string | null; fingerprint: string | null;
  peers: PeerInfo[]; pending_ops: number;
  /** "Eşinizin görmediği N değişiklik" */
  pending_changes: number;
  pending_matches: ChildProposal[];
}
export interface ExportResult { paths: string[]; op_count: number; photo_count: number }
export interface SyncPreview {
  from_name: string; created: string; op_count: number; new_op_count: number; new_change_count: number; already_applied: boolean;
  lines: string[]; new_photos: number; invalid_ops: number; delete_wins: number; pending_rows: number; proposals: ChildProposal[];
}
export interface ApplyResult {
  from_name: string; applied_ops: number; applied_changes: number; duplicate_ops: number; duplicate_changes: number; rejected_ops: number; rejected_rows: number;
  pending_rows: number; delete_wins: number; new_photos: number; device_rotated: boolean;
  /** "Geri gönder": gönderenin görmediği yerel değişiklik sayısı. */
  send_back_count: number; send_back_changes: number;
  proposals: ChildProposal[];
}
