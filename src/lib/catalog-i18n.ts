// Katalog (Türkçe, Rust'tan gelir) metinlerinin dile göre görüntü karşılıkları.
// Dil Türkçeyken her şey olduğu gibi döner; en/ar için locales/catalog.*.ts tabloları `kod`a göre bindirilir.
// Veritabanına hiçbir zaman çevrilmiş metin yazılmaz: doz etiketleri ("1. doz", "Rapel") ve yaş dönemleri
// Türkçe saklanır, burada yalnızca gösterilirken çevrilir.
import type { Catalog, CatalogVaccine, Dose } from "./api";
import { ineligibleReason } from "./family";
import { bidi, i18n, t } from "./i18n.svelte";
import catalogAr from "./locales/catalog.ar";
import catalogEn from "./locales/catalog.en";
import type { CatalogTexts, SuggestionText, VaccineText } from "./locales/catalog.types";

const TABLES: Partial<Record<string, CatalogTexts>> = { en: catalogEn, ar: catalogAr };

function table(): CatalogTexts | undefined {
  return TABLES[i18n.lang];
}

function vaccineText(code: string): VaccineText | undefined {
  return (table()?.vaccines as Record<string, VaccineText> | undefined)?.[code];
}

/** Aşıyı (ad, kısa ad, tam ad, açıklama) geçerli dilde döndürür; çeviri yoksa kendisini. */
export function localizeVaccine(v: CatalogVaccine): CatalogVaccine {
  const o = vaccineText(v.kod);
  if (!o) return v;
  return { ...v, ...o, ad: bidi(o.ad), kisa_ad: bidi(o.kisa_ad), tam_ad: bidi(o.tam_ad), aciklama: bidi(o.aciklama) };
}

/** Kayıtlı doz için tam aşı adı (listelerde `vaccine_name`); özel aşılarda kullanıcının yazdığı ad. */
export function doseVaccineName(d: Pick<Dose, "vaccine_code" | "vaccine_name" | "is_custom">): string {
  if (d.is_custom) return d.vaccine_name;
  return bidi(vaccineText(d.vaccine_code)?.ad ?? d.vaccine_name);
}

/** Kısa ad ("KKK", "Altılı karma"). */
export function vaccineShortName(code: string, fallback: string): string {
  return bidi(vaccineText(code)?.kisa_ad ?? fallback);
}

/** Özel aşı önerisi (anahtar: katalogdaki Türkçe `ad`). */
export function localizeSuggestion(s: { ad: string; not: string }): { ad: string; not: string } {
  const o = (table()?.suggestions as Record<string, SuggestionText> | undefined)?.[s.ad];
  return o ? { ad: o.ad, not: bidi(o.not) } : s;
}

/** Katalog kaynak özeti (`kaynak_ozet`). */
export function sourceSummary(c: Pick<Catalog, "surum" | "kaynak_ozet"> | null | undefined): string {
  if (!c) return "";
  return table()?.sources[c.surum] ?? c.kaynak_ozet;
}

/** Doz etiketi: "1. doz", "Rapel", "Ek doz", "Tek doz" -> geçerli dil. Başka metin (kullanıcı yazısı) olduğu gibi kalır. */
export function doseLabel(label: string): string {
  if (i18n.lang === "tr") return label;
  const m = /^(\d+)\. doz$/.exec(label);
  if (m) return t("dose.nth", { n: +m[1] });
  if (label === "Rapel") return t("dose.booster");
  if (label === "Ek doz") return t("dose.extra");
  if (label === "Tek doz") return t("dose.single");
  return label;
}

/** Katalogdaki yaş dönemi metni ("Doğumda", "2. ay sonu", "48. ay (4 yaş)", "13 yaş") -> geçerli dil. */
export function periodLabel(text: string): string {
  if (i18n.lang === "tr") return text;
  if (text === "Doğumda") return t("period.birth");
  let m = /^(\d+)\. ay sonu$/.exec(text);
  if (m) return t("period.monthEnd", { n: +m[1] });
  m = /^(\d+)\. ay \((\d+) yaş\)$/.exec(text);
  if (m) return t("period.monthYears", { n: +m[1], y: +m[2] });
  m = /^(\d+) yaş$/.exec(text);
  if (m) return t("period.years", { n: +m[1] });
  return text;
}

/** Aşı kartı etiketini kaydederken kullanılan Türkçe biçim ("Tek doz", "N. doz"); DB'ye hep Türkçe yazılır. */
export function storedDoseLabel(index: number, total: number): string {
  return total === 1 ? "Tek doz" : `${index + 1}. doz`;
}

/**
 * Dozun "uygun değil" notu (yalnızca gösterim; normalde bu dozlar üretilmez). Neden Rust'tan Türkçe gelir:
 * Türkçede olduğu gibi, diğer dillerde genel çevrilmiş cümle gösterilir.
 */
export function ineligibleText(d: { uygun_degil?: string | null }): string | null {
  const r = ineligibleReason(d);
  if (r === null) return null;
  return i18n.lang === "tr" ? r : t("dose.ineligible");
}
