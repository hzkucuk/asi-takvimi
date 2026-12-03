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
}
export interface ChildInput {
  name: string;
  birth_date: string;
  gender?: Gender;
  color?: number;
  photo_path?: string | null;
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
export interface CatalogDose { doz: number; etiket: string; yas_ay: number; yas_metin: string }
export interface CatalogVaccine {
  kod: string; ad: string; kisa_ad: string; tam_ad: string; aciklama: string; dozlar: CatalogDose[];
}
export interface Catalog {
  surum: string; kaynak_ozet: string; kaynak_url: string;
  asilar: CatalogVaccine[];
  ozel_oneriler: { ad: string; not: string }[];
}
export type SettingKey =
  | "reminder_days_before" | "reminder_hour" | "overdue_repeat_days" | "theme" | "lock_enabled"
  | "notify_hide_content" | "alarm_enabled";
export type Settings = Record<SettingKey, string>;
export interface RescheduleReport { supported: boolean; permission_granted: boolean; scheduled: number }
export type NotificationPermission = "granted" | "denied" | "prompt" | "unsupported";
/** iOS 26+ AlarmKit yetki durumu; Android, masaüstü ve eski iOS'ta "unsupported". */
export type AlarmStatus = "unsupported" | "not_determined" | "authorized" | "denied";
export interface ImportSummary { children: number; doses: number }

export type ContactRole = "aile_hekimi" | "cocuk_doktoru" | "diger";
export interface Contact { id: number; name: string; role: ContactRole; phone: string | null; email: string | null; note: string | null; created_at: string }
export interface ContactInput { name: string; role: ContactRole; phone: string | null; email: string | null; note: string | null }
export interface ReportOptions { include_planned: boolean; include_details: boolean }
export type ShareChannel = "system" | "whatsapp" | "email" | "sms";
export type ContactAction = "call" | "whatsapp" | "email";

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
  /** Sesli asistan/kısayol bağlantısından bekleyen hedef (varsa); okunca boşalır. Veri YAZMAZ. */
  takeVoiceLink: () => invoke<VoiceTarget | null>("take_voice_link"),
};
