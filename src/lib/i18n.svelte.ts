// Bağımlılıksız çeviri modülü. `t(key, params?)` metni, `i18n.lang` reaktif durumuna göre seçer;
// şablonlarda ve $derived içinde çağrılınca dil değişince kendiliğinden yenilenir.
//   - {ad} biçiminde enterpolasyon; sayı parametreleri Intl.NumberFormat ile (Latin rakam) basılır.
//   - Çoğul: ileti `{ one, few, other, ... }` nesnesiyse `params.count` ile Intl.PluralRules kategorisi seçilir
//     (Arapça zero/one/two/few/many/other). Yalnızca `other` zorunlu.
//   - Eksik anahtar önce Türkçeye, o da yoksa anahtarın kendisine düşer.
// Tercih storage.ts üzerinden saklanır (tema ile aynı örüntü).
import tr, { type Key } from "./locales/tr";
import en from "./locales/en";
import ar from "./locales/ar";
import type { Msg, Plural, PluralCat } from "./locales/types";
import { storage } from "./storage";

export type Lang = "tr" | "en" | "ar";
export type LangSetting = "system" | Lang;
export type MessageKey = Key;
export type Params = Record<string, string | number>;

export const LANGS: Lang[] = ["tr", "en", "ar"];
export const LANG_SETTINGS: LangSetting[] = ["system", "tr", "en", "ar"];

const DICTS: Record<Lang, Record<string, Msg>> = { tr, en, ar };

/** Intl için yerel etiketler. Arapçada Miladi takvim ve Latin rakam: tarihler/aşı numaraları kağıt kartla aynı görünür. */
const LOCALE_TAG: Record<Lang, string> = { tr: "tr-TR", en: "en-GB", ar: "ar-u-ca-gregory-nu-latn" };

/** Reaktif dil durumu. `setting` kullanıcının seçimi, `lang` çözülmüş dildir. Başlangıç değeri "tr"; `initI18n()` kaydı okur. */
export const i18n = $state<{ lang: Lang; setting: LangSetting }>({ lang: "tr", setting: "system" });

export function isLang(v: unknown): v is Lang {
  return v === "tr" || v === "en" || v === "ar";
}
export function isLangSetting(v: unknown): v is LangSetting {
  return v === "system" || isLang(v);
}

/** navigator.language: 'ar*' -> ar, 'en*' -> en, aksi halde tr. */
export function detectLang(nav?: string | null): Lang {
  const l = (nav ?? (typeof navigator !== "undefined" ? navigator.language : "") ?? "").toLowerCase();
  if (l.startsWith("ar")) return "ar";
  if (l.startsWith("en")) return "en";
  return "tr";
}

function resolve(s: LangSetting): Lang {
  return s === "system" ? detectLang() : s;
}

export function isRtl(lang: Lang = i18n.lang): boolean {
  return lang === "ar";
}

/** <html lang dir> özniteliklerini yazar (kök bileşen ayrıca $effect ile reaktif tutar). */
export function applyDocumentLang(lang: Lang = i18n.lang): void {
  if (typeof document === "undefined") return;
  const root = document.documentElement;
  root.setAttribute("lang", lang);
  root.setAttribute("dir", isRtl(lang) ? "rtl" : "ltr");
}

/** Kaydedilmiş tercihi okur; yoksa sistem dilini kullanır. main.ts başlangıçta çağırır. */
export function initI18n(): void {
  const saved = storage.lang();
  setLangSetting(isLangSetting(saved) ? saved : "system", false);
}

/** Dil tercihini değiştirir; `persist` ile saklar. */
export function setLangSetting(s: LangSetting, persist = true): void {
  i18n.setting = s;
  i18n.lang = resolve(s);
  if (persist) storage.setLang(s);
  applyDocumentLang(i18n.lang);
}

/** Intl yerel etiketi (geçerli dil). */
export function localeTag(lang: Lang = i18n.lang): string {
  return LOCALE_TAG[lang];
}

const nfCache = new Map<Lang, Intl.NumberFormat>();
/** Sayıyı geçerli dile göre biçimler (Arapçada Latin rakam, binlik ayırıcısız). */
export function formatNumber(n: number, lang: Lang = i18n.lang): string {
  let f = nfCache.get(lang);
  if (!f) {
    f = new Intl.NumberFormat(LOCALE_TAG[lang], { useGrouping: false, maximumFractionDigits: 2 });
    nfCache.set(lang, f);
  }
  return f.format(n);
}

const prCache = new Map<Lang, Intl.PluralRules>();
function pluralCat(n: number, lang: Lang): PluralCat {
  let r = prCache.get(lang);
  if (!r) {
    r = new Intl.PluralRules(lang);
    prCache.set(lang, r);
  }
  return r.select(n) as PluralCat;
}

function pick(m: Msg, params: Params | undefined, lang: Lang): string {
  if (typeof m === "string") return m;
  const n = Number(params?.count);
  if (!Number.isFinite(n)) return m.other;
  const p: Plural = m;
  if (n === 0 && p.zero !== undefined) return p.zero;
  return p[pluralCat(n, lang)] ?? p.other;
}

function fill(s: string, params: Params | undefined, lang: Lang): string {
  if (!params) return s;
  return s.replace(/\{(\w+)\}/g, (whole, k: string) => {
    const v = params[k];
    if (v === undefined) return whole;
    return typeof v === "number" ? formatNumber(v, lang) : v;
  });
}

/** Düz metin çevirisi. Anahtar türü `MessageKey`'dir: yazım hatası derleme hatasıdır. */
export function t(key: MessageKey, params?: Params): string {
  const lang = i18n.lang;
  const m = DICTS[lang][key] ?? DICTS.tr[key];
  if (m === undefined) return key;
  return bidi(fill(pick(m, params, lang), params, lang));
}

// Arapça metin içindeki Latin harfli parçalar (aşı adları, çocuk adları, "DTaP-IPV-Hib-HepB")
// sağdan sola akışta parçalanmasın diye Unicode yön yalıtımına (FSI … PDI) alınır.
// Boşluksuz kodlarda (DTaP-IPV-Hib-HepB) tire bölünmez tireye çevrilir, satır sonunda kopmaz.
// Yalnız en az bir Latin harfi içeren diziler sarılır; zaten sarılmış metin yeniden sarılmaz.
const FSI = "\u2068", PDI = "\u2069";
const LATIN_RUN = /[A-Za-zÇĞİÖŞÜçğıöşüÂâÎîÛû0-9][A-Za-zÇĞİÖŞÜçğıöşüÂâÎîÛû0-9 .,'’:\/+-]*[A-Za-zÇĞİÖŞÜçğıöşüÂâÎîÛû0-9.]|[A-Za-zÇĞİÖŞÜçğıöşü]/g;
const HAS_LETTER = /[A-Za-zÇĞİÖŞÜçğıöşü]/;
export function isolateLatin(s: string): string {
  if (s.includes(FSI)) return s;
  return s.replace(LATIN_RUN, (run) => (HAS_LETTER.test(run) ? FSI + (run.includes(" ") ? run : run.replace(/-/g, "\u2011")) + PDI : run));
}
/** Yalnız sağdan sola dilde yön yalıtımı uygular. */
export function bidi(s: string): string {
  return i18n.lang === "ar" ? isolateLatin(s) : s;
}
/** Kullanıcıya yazdırılacak/kaydedilecek metinden yön yalıtım işaretlerini temizler. */
export function stripBidi(s: string): string {
  return s.replace(/[\u2066-\u2069]/g, "");
}

/** Anahtar çalışma zamanında üretiliyorsa (`role.${x}`); yoksa anahtarın kendisini döndürür. */
export function tDynamic(key: string, params?: Params): string {
  return DICTS.tr[key] === undefined ? key : t(key as MessageKey, params);
}

/** Geçerli dilde küçük harf (arama için). Türkçede İ/I kuralları. */
export function lowerLocale(s: string): string {
  // Yön yalıtım işaretleri ve bölünmez tire aramayı bozmasın.
  return stripBidi(s).replace(/\u2011/g, "-").toLocaleLowerCase(LOCALE_TAG[i18n.lang]);
}
export function upperLocale(s: string): string {
  return s.toLocaleUpperCase(LOCALE_TAG[i18n.lang]);
}

// Arka uçtan gelen sabit Türkçe hata iletileri -> çeviri anahtarı (yalnızca Türkçe dışı dillerde kullanılır).
const BACKEND_ERRORS: Record<string, MessageKey> = {};
for (const k of Object.keys(tr)) {
  const m = (tr as Record<string, Msg>)[k];
  if (k.startsWith("be.") && typeof m === "string") BACKEND_ERRORS[m] = k as MessageKey;
}

/**
 * Kullanıcıya gösterilecek hata metni. Arka uç iletileri Türkçedir; Türkçe dışı dillerde bilinen sabit
 * iletiler çevrilir, bilinmeyenler `code`'a göre genel bir iletiye döner (Türkçe metin yabancı dilde gösterilmez).
 */
export function errorText(e: unknown): string {
  if (e && typeof e === "object" && "message" in e) {
    const msg = String((e as { message: unknown }).message);
    if (i18n.lang === "tr") return msg;
    const known = BACKEND_ERRORS[msg];
    if (known) return t(known);
    // Arka uç iletileri artık `dil` ayarına göre kendisi çevirir: eşleşme yoksa gelen metni göster.
    // İç hatalar (teknik ayrıntı olabilir), boş iletiler ve hâlâ çevrilmemiş görünenler genel metne düşer:
    // Arapçada Arap harfi içermeyen, İngilizcede Türkçe harf içeren ileti çevrilmemiş sayılır.
    const code = (e as { code?: unknown }).code;
    const translated = i18n.lang === "ar" ? /[\u0600-\u06FF]/.test(msg) : !/[çğışöüÇĞİŞÖÜ]/.test(msg);
    if (code !== "internal" && msg.trim() && translated) return msg;
    if (code === "validation" || code === "not_found" || code === "backup" || code === "internal") return t(`error.${code}`);
    return t("error.unknown");
  }
  return t("error.unknown");
}

/**
 * {link} yer tutuculu cümleyi [önce, sonra] diye ikiye böler (içinde bağlantı bulunan cümleler için).
 * Ayraç Latin harfi içermemelidir: Arapçada `bidi()` Latin dizileri yön yalıtımına sarar, "{link}" gibi
 * bir ayraç sarılıp bulunamaz olurdu. Varsayılan ayraç özel kullanım alanında tek bir karakterdir.
 */
export function tSplit(key: MessageKey, marker = "\uE000"): [string, string] {
  const s = t(key, { link: marker });
  const i = s.indexOf(marker);
  return i < 0 ? [s, ""] : [s.slice(0, i), s.slice(i + marker.length)];
}
