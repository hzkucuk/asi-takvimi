// Bir ülke takvimini Türkiye takvimiyle hastalık bazında karşılaştırır.
// Aşılar ülkeden ülkeye farklı karma ürünlerle yapılır (altılı karma / ayrı DaBT + İPA + Hib); bu yüzden
// karşılaştırma aşı adına değil korunulan hastalığa göredir. Doz sayısı: o hastalığı içeren bütün
// aşıların 18 yaşa kadarki dozları.
import type { CatalogVaccine } from "./api";

/** Gösterim sırası (katalogdaki `hastaliklar` değerleri). */
export const DISEASES = [
  "verem", "hepb", "difteri", "tetanos", "bogmaca", "polio", "hib", "pnomokok", "rota",
  "kizamik", "kizamikcik", "kabakulak", "sucicegi", "hepa", "menacwy", "menb", "menc", "menac", "hpv",
] as const;

export interface DiseaseSide {
  /** O hastalığı içeren dozların sayısı. */
  doses: number;
  /** İlk dozun yaşı (ay) ve katalogdaki yaş metni. */
  firstMonths: number;
  firstText: string;
}

/** Aynı sonuçlu hastalıklar tek satırda: ["difteri", "tetanos", "bogmaca"]. */
export interface DiffRow { diseases: string[]; tr?: DiseaseSide; there?: DiseaseSide }

export interface CountryDiff {
  /** Ülkede var, Türkiye'de yok. */
  onlyThere: DiffRow[];
  /** Türkiye'de var, ülkede yok. */
  onlyTR: DiffRow[];
  /** İkisinde de var; doz sayısı ya da ilk doz yaşı farklı. */
  changed: DiffRow[];
  /** İkisinde de aynı doz sayısı ve başlangıç. */
  same: DiffRow[];
}

const MAX_MONTHS = 216;

function sides(vaccines: CatalogVaccine[]): Map<string, DiseaseSide> {
  const out = new Map<string, DiseaseSide>();
  for (const v of vaccines) {
    for (const h of v.hastaliklar ?? []) {
      for (const d of v.dozlar) {
        if (d.yas_ay > MAX_MONTHS) continue;
        const s = out.get(h);
        if (!s) out.set(h, { doses: 1, firstMonths: d.yas_ay, firstText: d.yas_metin });
        else {
          s.doses += 1;
          if (d.yas_ay < s.firstMonths) { s.firstMonths = d.yas_ay; s.firstText = d.yas_metin; }
        }
      }
    }
  }
  return out;
}

const key = (s?: DiseaseSide) => (s ? `${s.doses}|${s.firstMonths}` : "-");

function group(rows: DiffRow[]): DiffRow[] {
  const out: DiffRow[] = [];
  for (const r of rows) {
    const same = out.find((o) => key(o.tr) === key(r.tr) && key(o.there) === key(r.there));
    if (same) same.diseases.push(...r.diseases);
    else out.push({ ...r, diseases: [...r.diseases] });
  }
  return out;
}

/** `asilar` bütün katalog; Türkiye için `null`. */
export function diffWithTurkey(asilar: CatalogVaccine[], country: string): CountryDiff | null {
  if (country === "TR") return null;
  const tr = sides(asilar.filter((v) => v.ulke === "TR"));
  const there = sides(asilar.filter((v) => v.ulke === country));
  const res: CountryDiff = { onlyThere: [], onlyTR: [], changed: [], same: [] };
  for (const h of DISEASES) {
    const a = tr.get(h), b = there.get(h);
    if (!a && !b) continue;
    const row: DiffRow = { diseases: [h], tr: a, there: b };
    if (!a) res.onlyThere.push(row);
    else if (!b) res.onlyTR.push(row);
    else if (a.doses !== b.doses || Math.abs(a.firstMonths - b.firstMonths) >= 0.5) res.changed.push(row);
    else res.same.push(row);
  }
  return { onlyThere: group(res.onlyThere), onlyTR: group(res.onlyTR), changed: group(res.changed), same: group(res.same) };
}

/** Bir ülke aşısının hastalıkları için Türkiye karşılığı (aşı ayrıntısında tek satır). */
export function vaccineVsTurkey(asilar: CatalogVaccine[], v: CatalogVaccine): DiffRow[] {
  if (v.ulke === "TR") return [];
  const tr = sides(asilar.filter((x) => x.ulke === "TR"));
  const rows = (v.hastaliklar ?? []).map((h) => ({ diseases: [h], tr: tr.get(h) }));
  return group(rows);
}
