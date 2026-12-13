// Katalog (Türkçe, Rust'tan gelir) metinlerinin dile göre görüntü karşılıkları.
// Dil Türkçeyken her şey olduğu gibi döner; en/ar için locales/catalog.*.ts tabloları `kod`a göre bindirilir.
// Veritabanına hiçbir zaman çevrilmiş metin yazılmaz: doz etiketleri ("1. doz", "Rapel") ve yaş dönemleri
// Türkçe saklanır, burada yalnızca gösterilirken çevrilir.
import type { Catalog, CatalogCountry, CatalogVaccine, Dose } from "./api";
import { ineligibleReason } from "./family";
import { bidi, i18n, t, tDynamic } from "./i18n.svelte";
import catalogAr from "./locales/catalog.ar";
import catalogEn from "./locales/catalog.en";
import type { CatalogTexts, SuggestionText, VaccineText } from "./locales/catalog.types";

const TABLES: Partial<Record<string, CatalogTexts>> = { en: catalogEn, ar: catalogAr };

function table(): CatalogTexts | undefined {
  return TABLES[i18n.lang];
}

/** Ülke takvimlerinin çevirileri katalogla gelir (`ceviri`); katalog yüklenince kaydedilir. */
let countryTexts = new Map<string, Partial<Record<"en" | "ar", VaccineText>>>();
export function registerCatalog(cat: Catalog): void {
  countryTexts = new Map(cat.asilar.filter((v) => v.ceviri).map((v) => [v.kod, v.ceviri!]));
}

function vaccineText(code: string): VaccineText | undefined {
  const lang = i18n.lang;
  if (lang === "en" || lang === "ar") {
    const c = countryTexts.get(code)?.[lang];
    if (c) return c;
  }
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

/** Ülke adı geçerli dilde (yoksa Türkçe, o da yoksa kod). */
export function countryName(c: CatalogCountry | undefined | null): string {
  if (!c) return "";
  return c.ulke_ad[i18n.lang] ?? c.ulke_ad.tr ?? c.ulke;
}

/** Ülkenin katalog bilgisi; yoksa Türkiye. */
export function countryOf(cat: Catalog | null | undefined, code: string | undefined): CatalogCountry | undefined {
  return cat?.ulkeler.find((c) => c.ulke === code) ?? cat?.ulkeler[0];
}

const REGIONS = ["turkiye", "avrupa", "orta_dogu", "asya", "amerika", "okyanusya", "afrika", "dunya"];

/** Seçim listesi: bölge sırasıyla, bölge içinde ada göre (Türkiye en başta). */
export function groupCountries(list: CatalogCountry[]): { region: string; countries: CatalogCountry[] }[] {
  const coll = new Intl.Collator(i18n.lang);
  const rank = (r: string) => (REGIONS.indexOf(r) + 1 || REGIONS.length + 1);
  const regions = [...new Set(list.map((c) => c.bolge))].sort((a, b) => rank(a) - rank(b));
  return regions.map((region) => ({
    region,
    countries: list.filter((c) => c.bolge === region).sort((a, b) => coll.compare(countryName(a), countryName(b))),
  }));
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
  const b = /^Rapel (\d+)$/.exec(label);
  if (b) return t("dose.boosterN", { n: +b[1] });
  if (label === "Ek doz") return t("dose.extra");
  if (label === "Tek doz") return t("dose.single");
  if (label === "Doğum dozu") return t("dose.birthDose");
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
  m = /^(\d+)\. ay$/.exec(text);
  if (m) return t("period.month", { n: +m[1] });
  m = /^(\d+)\. hafta$/.exec(text);
  if (m) return t("period.week", { n: +m[1] });
  m = /^(\d+)\. gün$/.exec(text);
  if (m) return t("period.day", { n: +m[1] });
  m = /^(\d+),5 yaş$/.exec(text);
  if (m) return t("period.years", { n: i18n.lang === "ar" ? `${m[1]}٫5` : `${m[1]}.5` });
  m = /^(\d+) yaş \+ (\d+) ay$/.exec(text);
  if (m) return t("period.yearsMonths", { y: +m[1], m: +m[2] });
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

/** Hastalık adları, dile göre "A, B ve C" biçiminde. */
export function diseaseList(diseases: string[]): string {
  const names = diseases.map((d) => tDynamic(`disease.${d}`));
  try {
    return new Intl.ListFormat(i18n.lang, { type: "conjunction" }).format(names);
  } catch {
    return names.join(", ");
  }
}

/** Karşılaştırmadaki bir takvimin özeti: "3 doz · ilk 2. ay sonu". */
export function diffSide(s: { doses: number; firstText: string }): string {
  return t("diff.side", { count: s.doses, age: periodLabel(s.firstText) });
}
