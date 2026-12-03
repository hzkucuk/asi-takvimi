// Uygulama durumu: arka uçtan gelen verinin önbelleği. Her değişiklikten sonra `refresh()` çağrılır.
import {
  api, errorMessage, type Catalog, type Child, type Contact, type Dose, type NotificationPermission, type Settings, type Summary,
} from "./api";
import { buildIndex, type CatalogIndex } from "./schedule";
import { applyTheme } from "./theme";
import { storage } from "./storage";
import { todayISO } from "./date";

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
});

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
    } while (again);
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

export const ROLE_LABELS: Record<Contact["role"], string> = {
  aile_hekimi: "Aile hekimi",
  cocuk_doktoru: "Çocuk doktoru",
  diger: "Diğer",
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
    app.index = buildIndex(catalog);
    app.ready = true;
    void loadPermission();
  } catch (e) {
    app.loadError = errorMessage(e);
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
