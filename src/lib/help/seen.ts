// Gösterilmiş ipuçlarının kaydı. storage.ts ile aynı örüntü (erişim hatasında sessizce varsayılan);
// yalnızca arayüz tercihi tutar, sağlık verisi değil. Anahtar: help_seen = kimliklerin JSON dizisi.
const KEY = "help_seen";

function read(): string[] {
  try {
    const raw = localStorage.getItem(KEY);
    if (!raw) return [];
    const v: unknown = JSON.parse(raw);
    return Array.isArray(v) ? v.filter((x): x is string => typeof x === "string") : [];
  } catch {
    return [];
  }
}

function write(ids: string[]): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(ids));
  } catch {
    /* yok say */
  }
}

export function hintSeen(id: string): boolean {
  return read().includes(id);
}

export function markHintSeen(id: string): void {
  const ids = read();
  if (!ids.includes(id)) write([...ids, id]);
}

/** Ayarlar'da "İpuçlarını yeniden göster" için. */
export function resetHints(): void {
  try {
    localStorage.removeItem(KEY);
  } catch {
    /* yok say */
  }
}
