// Yardım araması. Türkçe İ/ı doğru işlenir: önce dile özgü küçük harfe çevrilir (İ→i, I→ı),
// sonra Türkçe harfler ASCII karşılıklarına, Arapçada ise harekeler ve elif biçimleri sadeleştirilir;
// böylece "ilk", "İLK" ve "ılk" ya da "asi" ve "aşı" birbirini bulur.
import type { Lang } from "../i18n.svelte";
import { stripRich } from "./types";
import type { Pack, TopicId } from "./index";
import { TOPIC_IDS } from "./index";

const LOCALE: Record<Lang, string> = { tr: "tr-TR", en: "en-GB", ar: "ar" };

const TR_FOLD: Record<string, string> = { ı: "i", ş: "s", ğ: "g", ü: "u", ö: "o", ç: "c", â: "a", î: "i", û: "u" };

/** Arama için normalleştirir. Boşlukları teke indirir. */
export function normalize(s: string, lang: Lang): string {
  let x = s.replace(/[‎‏‪-‮⁦-⁩]/g, "").replace(/‑/g, "-");
  x = x.toLocaleLowerCase(LOCALE[lang]);
  if (lang === "ar") {
    x = x
      .replace(/[ً-ٰٟـ]/g, "")
      .replace(/[أإآٱ]/g, "ا")
      .replace(/ى/g, "ي")
      .replace(/ة/g, "ه");
  } else {
    x = x.normalize("NFD").replace(/̇/g, "").replace(/[̀-ͯ]/g, "").normalize("NFC");
    x = x.replace(/[ışğüöçâîû]/g, (c) => TR_FOLD[c] ?? c);
  }
  return x.replace(/\s+/g, " ").trim();
}

/** Bir konunun aranabilir bütün metni (işaretler atılmış). */
export function topicText(pack: Pack, id: TopicId): { title: string; body: string } {
  const t = pack.topics[id];
  const parts = [t.summary, ...t.steps, ...(t.tips ?? []), ...t.scenarios.flatMap((s) => [s.title, ...s.text])];
  return { title: stripRich(t.title), body: parts.map(stripRich).join(" ") };
}

/**
 * Sorguyu içeren konuların kimlikleri. Sorgunun her sözcüğü (tamamı ya da bir parçası) metinde geçmelidir;
 * başlıkta eşleşenler öne alınır, kendi aralarında özgün sıra korunur.
 */
export function searchTopics(pack: Pack, query: string, lang: Lang, ids: readonly TopicId[] = TOPIC_IDS): TopicId[] {
  const words = normalize(query, lang).split(" ").filter(Boolean);
  if (words.length === 0) return [...ids];
  const hits: { id: TopicId; inTitle: boolean }[] = [];
  for (const id of ids) {
    const { title, body } = topicText(pack, id);
    const nt = normalize(title, lang);
    const nb = normalize(body, lang);
    if (words.every((w) => nt.includes(w) || nb.includes(w))) {
      hits.push({ id, inTitle: words.every((w) => nt.includes(w)) });
    }
  }
  return [...hits.filter((h) => h.inTitle), ...hits.filter((h) => !h.inTitle)].map((h) => h.id);
}
