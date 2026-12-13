// Uygulama durumu: arka uçtan gelen verinin önbelleği. Her değişiklikten sonra `refresh()` çağrılır.
import { registerCatalog } from "./catalog-i18n";
import {
  api, type Catalog, type Child, type Contact, type Dose, type NotificationPermission, type Settings, type Summary,
} from "./api";
import { buildIndex, type CatalogIndex } from "./schedule";
import { applyTheme } from "./theme";
import { storage } from "./storage";
import { todayISO } from "./date";
import { errorText, i18n, t } from "./i18n.svelte";
import { isNativeMobile, widgetUpdate } from "./native";
import { buildWidgetData } from "./widget-feed";
import { loadProfilePhotos } from "./photos.svelte";
import { refreshFamily } from "./family.svelte";

/** Bugün ekranı için ileriye bakış (gün). */
export const SUMMARY_DAYS = 180;

interface AppState {
  ready: boolean;
  loadError: string;
  today: string;
  children: Child[];
  contacts: Contact[];
  doses: Record<number, Dose[]>;
  summary: Summary | null;
  catalog: Catalog | null;
  index: CatalogIndex;
  settings: Settings | null;
  permission: NotificationPermission | null;
  onboardingDone: boolean;
  /** Uygulamanın renk teması bu çocuğa göre (kız: pembe). Bugün seçicisi ya da açık çocuk ekranı yazar. */
  activeChildId: number | null;
}

export const app = $state<AppState>({
  ready: false,
  loadError: "",
  today: todayISO(),
  children: [],
  contacts: [],
  doses: {},
  summary: null,
  catalog: null,
  index: buildIndex(null),
  settings: null,
  permission: null,
  onboardingDone: storage.onboardingDone(),
  activeChildId: null,
});

// Widget: değişikliklerden sonra 1,5 sn bekleyip (birleştirerek) yazılır; mobil dışında hiçbir şey yapmaz.
let widgetTimer: ReturnType<typeof setTimeout> | undefined;
export function scheduleWidget(): void {
  if (!isNativeMobile()) return;
  clearTimeout(widgetTimer);
  widgetTimer = setTimeout(() => {
    const hidden = app.settings?.notify_hide_content === "1";
    if (app.summary) void widgetUpdate(buildWidgetData(app.summary, new Date(), hidden)).catch(() => {});
  }, 1500);
}
// Dil değişince widget metinleri de yenilenir.
$effect.root(() => {
  $effect(() => {
    void i18n.lang;
    void app.settings?.notify_hide_content;
    if (app.summary) scheduleWidget();
  });
});

let photosLoaded = false;
let refreshing: Promise<void> | null = null;
let again = false;

/** Çocuklar, dozlar ve özet yeniden yüklenir. Eşzamanlı çağrılar birleştirilir. */
export function refresh(): Promise<void> {
  if (refreshing) {
    again = true;
    return refreshing;
  }
  refreshing = (async () => {
    do {
      again = false;
      const children = await api.listChildren();
      const [summary, lists] = await Promise.all([
        api.getSummary(SUMMARY_DAYS),
        Promise.all(children.map((c) => api.listDoses(c.id))),
      ]);
      const doses: Record<number, Dose[]> = {};
      children.forEach((c, i) => (doses[c.id] = lists[i]));
      app.children = children;
      app.doses = doses;
      app.summary = summary;
      app.today = summary.today;
      scheduleWidget();
      // Profil fotoğrafları ilk yüklemede bir kez okunur; sonrası photos.svelte.ts'te güncellenir.
      if (children.length > 0 && !photosLoaded) { photosLoaded = true; void loadProfilePhotos(children.map((c) => c.id)); }
    } while (again);
    // Bekleyen eş değişikliği sayısı her veri değişikliğinden sonra güncellenir (şerit için).
    void refreshFamily();
  })().finally(() => {
    refreshing = null;
  });
  return refreshing;
}

/** Doktor / aile hekimi kişilerini yeniden yükler. */
export async function refreshContacts(): Promise<void> {
  app.contacts = await api.listContacts();
}

export function contactById(id: number | null | undefined): Contact | undefined {
  return id === null || id === undefined ? undefined : app.contacts.find((c) => c.id === id);
}

/** Kişi rolünün görünen adı. Getter'lar sayesinde şablonlarda dil değişince yenilenir. */
export const ROLE_LABELS: Record<Contact["role"], string> = {
  get aile_hekimi() { return t("role.aile_hekimi"); },
  get cocuk_doktoru() { return t("role.cocuk_doktoru"); },
  get diger() { return t("role.diger"); },
};

export async function loadSettings(): Promise<void> {
  app.settings = await api.getSettings();
  applyTheme(app.settings.theme);
}

export async function loadPermission(): Promise<void> {
  try {
    app.permission = await api.notificationPermission(false);
  } catch {
    app.permission = null;
  }
}

export async function init(): Promise<void> {
  app.loadError = "";
  try {
    const [catalog] = await Promise.all([api.getCatalog(), loadSettings(), refresh(), refreshContacts()]);
    app.catalog = catalog;
    registerCatalog(catalog);
    app.index = buildIndex(catalog);
    app.ready = true;
    void loadPermission();
  } catch (e) {
    app.loadError = errorText(e);
  }
}

export function finishOnboarding(): void {
  storage.setOnboardingDone();
  app.onboardingDone = true;
}

export function childById(id: number | null): Child | undefined {
  return id === null ? undefined : app.children.find((c) => c.id === id);
}

export function dosesOf(childId: number): Dose[] {
  return app.doses[childId] ?? [];
}

export function findDose(id: number): Dose | undefined {
  for (const list of Object.values(app.doses)) {
    const d = list.find((x) => x.id === id);
    if (d) return d;
  }
  return undefined;
}

/** Ayar değerini okur (varsayılanlı). */
export function setting(key: keyof Settings, fallback = ""): string {
  return app.settings?.[key] ?? fallback;
}
