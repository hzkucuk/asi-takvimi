// Yardım içeriğinin ortak türleri.
// Metinler düz dizgedir; vurgu için yalnızca `**kalın**` işareti kullanılır. Ekranda `parseRich` ile
// { t, b } parçalarına ayrılır ve düz metin olarak basılır: HTML hiçbir yerde üretilmez (katı CSP).

export type SectionId = "baslarken" | "asilar" | "hatirlatmalar" | "paylasim" | "aile" | "fotograf" | "yedek" | "sorun";

export const SECTION_ORDER: SectionId[] = ["baslarken", "asilar", "hatirlatmalar", "paylasim", "aile", "fotograf", "yedek", "sorun"];

/** Kısa bir hikâye: bir ebeveyn ve çocuğu üzerinden özelliğin nasıl kullanıldığı. */
export interface Scenario {
  title: string;
  /** Paragraflar. */
  text: string[];
}

export interface Topic {
  title: string;
  /** Tek cümlelik özet (listede görünür). */
  summary: string;
  /** Numaralı adımlar; en az bir tane. */
  steps: string[];
  /** Örnek senaryolar; en az bir tane. */
  scenarios: Scenario[];
  /** "İpucu" notları. */
  tips?: string[];
}

/** Arayüz metinleri (Yardım ekranı ve ipucu kartı). */
export interface HelpUi {
  title: string;
  searchLabel: string;
  searchPh: string;
  /** `{q}` aranan metindir. */
  noResult: string;
  /** `{count}` konu sayısıdır. */
  topicCount: string;
  stepsHeading: string;
  scenarioHeading: string;
  tipLabel: string;
  relatedHeading: string;
  hintDismiss: string;
  hintMore: string;
  disclaimer: string;
  back: string;
}

/** Bir dilin eksiksiz paketi. Anahtar kümeleri tr.ts'den türetilir. */
export interface HelpPack<T extends string, H extends string> {
  ui: HelpUi;
  sections: Record<SectionId, string>;
  topics: Record<T, Topic>;
  hints: Record<H, string>;
}

/** Zengin metin parçası: düz metin ve kalın bayrağı. */
export interface Seg {
  t: string;
  b: boolean;
}

/** `**kalın**` işaretli dizgeyi parçalara ayırır. İşaretler dengeli olmalıdır (test denetler); boş parça üretilmez. */
export function parseRich(s: string): Seg[] {
  const out: Seg[] = [];
  s.split("**").forEach((t, i) => {
    if (t) out.push({ t, b: i % 2 === 1 });
  });
  return out;
}

/** İşaretleri atılmış düz metin (arama ve testler için). */
export function stripRich(s: string): string {
  return s.split("**").join("");
}
