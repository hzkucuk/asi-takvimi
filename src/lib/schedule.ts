// Doz gruplama ve katalog eşleme yardımcıları (saf fonksiyonlar).
import type { Catalog, CatalogVaccine, Dose } from "./api";

export interface DoseMeta { yasAy: number; yasMetin: string }
export interface CatalogIndex {
  vaccines: Map<string, CatalogVaccine>;
  doses: Map<string, DoseMeta>;
}

export const CUSTOM_CODE = "OZEL";

export function buildIndex(cat: Catalog | null): CatalogIndex {
  const vaccines = new Map<string, CatalogVaccine>();
  const doses = new Map<string, DoseMeta>();
  for (const v of cat?.asilar ?? []) {
    vaccines.set(v.kod, v);
    for (const d of v.dozlar) doses.set(`${v.kod}|${d.etiket}`, { yasAy: d.yas_ay, yasMetin: d.yas_metin });
  }
  return { vaccines, doses };
}

type DoseLike = Pick<Dose, "vaccine_code" | "dose_label" | "vaccine_name" | "is_custom">;

export function doseMeta(idx: CatalogIndex, d: DoseLike): DoseMeta | null {
  if (d.is_custom || d.vaccine_code === CUSTOM_CODE) return null;
  return idx.doses.get(`${d.vaccine_code}|${d.dose_label}`) ?? null;
}

/** Listelerde kullanılan kısa aşı adı ("KKK", "Altılı karma"); katalogda yoksa kayıtlı ad. */
export function shortName(idx: CatalogIndex, d: DoseLike): string {
  if (d.is_custom) return d.vaccine_name;
  return idx.vaccines.get(d.vaccine_code)?.kisa_ad ?? d.vaccine_name;
}

export function isPending(d: Pick<Dose, "status">): boolean {
  return d.status === "planned" || d.status === "postponed";
}

export function isOverdue(d: Pick<Dose, "status" | "due_date">, today: string): boolean {
  return isPending(d) && d.due_date < today;
}

export interface DoseGroup {
  key: string;
  title: string;
  /** Gruptaki en erken planlanan tarih. */
  date: string;
  order: number;
  doses: Dose[];
}

const CUSTOM_ORDER = 1_000_000;

/** Dozları katalogdaki yaş etiketine göre (Doğumda, 2. ay sonu, ...) gruplar; özel aşılar sona gider. */
export function groupDoses(doses: Dose[], idx: CatalogIndex): DoseGroup[] {
  const map = new Map<string, DoseGroup>();
  for (const d of doses) {
    const meta = doseMeta(idx, d);
    let key: string, title: string, order: number;
    if (meta) {
      key = `m${meta.yasAy}`;
      title = meta.yasMetin;
      order = meta.yasAy;
    } else if (d.is_custom || d.vaccine_code === CUSTOM_CODE) {
      key = "ozel";
      title = "Özel aşılar";
      order = CUSTOM_ORDER;
    } else {
      // Katalogda eşleşmeyen (eski takvim sürümü) resmi doz: vade tarihine göre.
      key = `t${d.due_date}`;
      title = "Diğer";
      order = CUSTOM_ORDER - 1;
    }
    let g = map.get(key);
    if (!g) {
      g = { key, title, date: d.due_date, order, doses: [] };
      map.set(key, g);
    }
    g.doses.push(d);
    if (d.due_date < g.date) g.date = d.due_date;
  }
  return [...map.values()].sort((a, b) => a.order - b.order || a.date.localeCompare(b.date));
}

export interface Progress { done: number; total: number; overdue: number }

export function progress(doses: Dose[], today: string): Progress {
  let done = 0, overdue = 0;
  for (const d of doses) {
    if (d.status === "done") done++;
    else if (isOverdue(d, today)) overdue++;
  }
  return { done, total: doses.length, overdue };
}

/** Aynı çocuk + aynı vade tarihine göre gruplar (Bugün ekranındaki "ziyaret" kartları). */
export function visitGroups<T extends { child_id: number; due_date: string }>(list: T[]): T[][] {
  const map = new Map<string, T[]>();
  for (const d of list) {
    const k = `${d.child_id}|${d.due_date}`;
    const a = map.get(k);
    if (a) a.push(d);
    else map.set(k, [d]);
  }
  return [...map.values()];
}

/** Bir dozla aynı ziyarette yapılabilecek diğer bekleyen dozlar (aynı çocuk, aynı vade). */
export function sameVisit(all: Dose[], primary: Dose): Dose[] {
  return all.filter((d) => d.id !== primary.id && d.child_id === primary.child_id && isPending(d) && d.due_date === primary.due_date);
}

/** "KKK 2. doz, Su çiçeği 2. doz" */
export function doseListText(idx: CatalogIndex, doses: Dose[]): string {
  return doses.map((d) => `${shortName(idx, d)} ${d.dose_label.toLocaleLowerCase("tr-TR")}`).join(", ");
}

export type IntervalKind = "weeks" | "months";
export interface Interval { id: string; label: string; kind: IntervalKind; n: number }
export const INTERVALS: Interval[] = [
  { id: "4w", label: "4 hafta", kind: "weeks", n: 4 },
  { id: "8w", label: "8 hafta", kind: "weeks", n: 8 },
  { id: "6m", label: "6 ay", kind: "months", n: 6 },
  { id: "1y", label: "1 yıl", kind: "months", n: 12 },
];

export type RingSeg = "done" | "next" | "late" | "plan";

/**
 * Nazar halkası dilimleri: Bakanlık takvimindeki her yaş dönemi bir dilim. Özel aşılar halkaya girmez.
 * Bekleyen dozu olmayan dönem "done"; gecikmiş dozu olan "late"; ilk bekleyen dönem "next"; kalanlar "plan".
 */
export function ringSegs(groups: DoseGroup[], today: string): RingSeg[] {
  let nextGiven = false;
  return groups
    .filter((g) => g.order < CUSTOM_ORDER - 1)
    .map((g) => {
      if (!g.doses.some(isPending)) return "done";
      if (g.doses.some((d) => isOverdue(d, today))) return "late";
      if (!nextGiven) { nextGiven = true; return "next"; }
      return "plan";
    });
}
