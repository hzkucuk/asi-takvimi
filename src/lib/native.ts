// Yerel köprü sarmalayıcıları (iOS/Android): belge tarama, fotoğraf seçme, HTML->PDF, dosya paylaşma,
// eşitleme dosyası (.asitakvimi) ve ana ekran widget'ı. Komutlar src-tauri/plugins/native içindedir
// (eklenti adı "asi-native"; JS izinleri capabilities/default.json'da). Web önizlemesinde `invoke` sahtedir:
// mobil değilse veri döndüren çağrılar `NativeUnavailableError` fırlatır, yan etkili olanlar sessizce geçer.
import { invoke } from "@tauri-apps/api/core";

const PLUGIN = "plugin:asi-native|";

/** `.asitakvimi` eşitleme dosyasının MIME türü (iOS UTI: com.zafersoftware.asitakvimi.sync). */
export const SYNC_MIME = "application/vnd.zafersoftware.asitakvimi";

/** Bir fotoğrafın iki JPEG'i. `mainPath`: uzun kenar <= 1600 px, <= 3 MB. `syncPath`: <= 1200 px, <= 600 KB. */
export interface NativePage {
  mainPath: string;
  syncPath: string;
  width: number;
  height: number;
}

export class NativeUnavailableError extends Error {
  constructor(what: string) {
    super(`${what}: yalnızca mobil uygulamada`);
    this.name = "NativeUnavailableError";
  }
}

/** Mobil kabukta mı (Tauri + iOS/Android)? Web önizlemesinde ve masaüstünde false. */
export function isNativeMobile(): boolean {
  if (typeof window === "undefined" || !("__TAURI_INTERNALS__" in window)) return false;
  return /Android|iPhone|iPad|iPod/i.test(navigator.userAgent) || (navigator.platform === "MacIntel" && navigator.maxTouchPoints > 1);
}

function need(what: string): void {
  if (!isNativeMobile()) throw new NativeUnavailableError(what);
}

/** Cihazda belge tarayıcı yok (iOS simülatörü, Google Play hizmetleri eksik): `pickImage` kullanılmalı. */
export function isScannerUnavailable(e: unknown): boolean {
  const s = typeof e === "string" ? e : e && typeof e === "object" ? JSON.stringify(e) : "";
  return s.includes("scanner_unavailable");
}

/** Belge tarayıcıyı açar; çok sayfalı olabilir. Kullanıcı vazgeçtiyse `null`. */
export async function scanDocument(): Promise<NativePage[] | null> {
  need("scanDocument");
  return invoke<NativePage[] | null>(PLUGIN + "scan_document");
}

/** Yazı tanımanın bir satırı; konum görüntüye göre 0..1 (sol üst köken). */
export interface OcrLine { text: string; x: number; y: number; w: number; h: number }

/** Tarayıcı/seçici çıktısı bir fotoğraftaki yazıyı telefonda okur (Android ML Kit, iOS Vision; ağ yok).
 *  Okumadan sonra `path` ve `remove` silinir: kart fotoğrafı saklanmaz. */
export async function recognizeText(path: string, remove?: string): Promise<OcrLine[]> {
  need("recognizeText");
  const r = await invoke<{ lines: OcrLine[] }>(PLUGIN + "recognize_text", { path, remove });
  return r?.lines ?? [];
}

/** Sistem fotoğraf seçicisi (izin gerekmez). Kullanıcı vazgeçtiyse `null`. */
export async function pickImage(): Promise<NativePage | null> {
  need("pickImage");
  return invoke<NativePage | null>(PLUGIN + "pick_image");
}

/** Kendi içinde tam HTML'i (satır içi CSS) A4 PDF'e çevirir; önbellekteki dosya yolunu döner. */
export async function htmlToPdf(html: string, fileName: string): Promise<string> {
  need("htmlToPdf");
  return invoke<string>(PLUGIN + "html_to_pdf", { html, fileName });
}

/** Önbellekteki bir dosyayı sistem paylaşım menüsüyle paylaşır. */
export async function shareFile(path: string, mime: string, title: string): Promise<void> {
  need("shareFile");
  await invoke<void>(PLUGIN + "share_file", { path, mime, title });
}

/** Rust'ın yazdığı `.asitakvimi` dosyasını doğru MIME türüyle paylaşır. */
export function shareSyncFile(path: string, title: string): Promise<void> {
  return shareFile(path, SYNC_MIME, title);
}

/** Uygulama kapalıyken açılan eşitleme dosyasının yolu (soğuk açılış). Yoksa ya da mobil değilse `null`. */
export async function takePendingSyncFile(): Promise<string | null> {
  if (!isNativeMobile()) return null;
  return (await invoke<string | null>(PLUGIN + "take_pending_sync_file")) ?? null;
}

/**
 * Uygulama çalışırken bir `.asitakvimi` dosyası açıldığında `cb(path)` çağrılır (olay: `sync-file-opened`).
 * Soğuk açılış için ayrıca `takePendingSyncFile()` çağrılmalıdır. Dönen işlev dinleyiciyi kaldırır.
 */
export function onSyncFileOpened(cb: (path: string) => void): () => void {
  if (typeof window === "undefined") return () => {};
  const h = (e: Event) => {
    const p = (e as CustomEvent<{ path?: string }>).detail?.path;
    if (typeof p === "string") cb(p);
  };
  window.addEventListener("sync-file-opened", h);
  return () => window.removeEventListener("sync-file-opened", h);
}

// ---------- Widget ----------

export interface WidgetItem {
  childName: string;
  /** Çocuk rengi, "#RRGGBB". */
  color: string;
  vaccineShort: string;
  doseLabel: string;
  /** "YYYY-AA-GG". Kalan gün widget'ta çizim anında buradan yeniden hesaplanır. */
  dueDate: string;
  /** Bilgi amaçlı; widget kullanmaz (bayat olabilir). */
  daysLeft?: number;
  state?: "late" | "next";
}

/** Widget'ın tüm metinleri buradadır (widget'ın kendi i18n'i yok). `{n}` yer tutucusu gün sayısıyla değişir. */
export interface WidgetData {
  /** ISO zaman damgası. */
  updated: string;
  lang: string;
  title?: string;
  emptyText: string;
  lateText: string;
  nextText?: string;
  todayText?: string;
  tomorrowText?: string;
  inDaysText?: string;
  lateDaysText?: string;
  /** "Bildirimde içeriği gizle" açıksa true: widget çocuk adlarını göstermez (kilit ekranı gizliliği). */
  hidden?: boolean;
  /** Gecikenler önce, en çok 3 kayıt yeterlidir (orta widget 3 satır gösterir). */
  items: WidgetItem[];
}

/** Widget verisini yerele yazar ve widget'ları yeniler. Mobil değilse sessizce geçer. */
export async function widgetUpdate(data: WidgetData | string): Promise<void> {
  if (!isNativeMobile()) return;
  await invoke<void>(PLUGIN + "widget_update", { json: typeof data === "string" ? data : JSON.stringify(data) });
}
