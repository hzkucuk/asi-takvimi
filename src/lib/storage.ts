// localStorage sarmalayıcısı: erişim hatalarında (kapalı depolama) sessizce varsayılana döner.
import { diffDays, isValidISO, todayISO } from "./date";

const KEY_ONBOARDING = "onboarding_done";
const KEY_BACKUP = "last_backup";
const KEY_THEME = "theme";
const KEY_LANG = "lang";

function get(k: string): string | null {
  try { return localStorage.getItem(k); } catch { return null; }
}
function set(k: string, v: string): void {
  try { localStorage.setItem(k, v); } catch { /* yok say */ }
}

export const storage = {
  onboardingDone: () => get(KEY_ONBOARDING) === "1",
  setOnboardingDone: () => set(KEY_ONBOARDING, "1"),
  /** Son başarılı yedeğin yerel tarihi ("YYYY-AA-GG") ya da null. */
  lastBackup: (): string | null => {
    const v = get(KEY_BACKUP);
    return v && isValidISO(v) ? v : null;
  },
  setLastBackup: (iso: string = todayISO()) => set(KEY_BACKUP, iso),
  /** Tema aynası: ilk boyamada yanıp sönmeyi önlemek için. Asıl kaynak arka uç ayarıdır. */
  theme: () => get(KEY_THEME),
  setTheme: (t: string) => set(KEY_THEME, t),
  /** Uygulama dili tercihi ("system" | "tr" | "en" | "ar"); yoksa null. Yalnızca arayüz tercihi, sağlık verisi değil. */
  lang: () => get(KEY_LANG),
  setLang: (l: string) => set(KEY_LANG, l),
};

export const BACKUP_WARN_DAYS = 30;

/** Son yedekten bu yana geçen gün; hiç yedek yoksa null. */
export function daysSinceBackup(today: string = todayISO()): number | null {
  const b = storage.lastBackup();
  return b ? Math.max(0, diffDays(b, today)) : null;
}
