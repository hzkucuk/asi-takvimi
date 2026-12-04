import { describe, expect, it } from "vitest";
import tr from "./tr";
import en from "./en";
import ar from "./ar";
import { groupTopics, HINT_TOPIC, isTopicId, TOPIC_IDS, TOPIC_SECTION } from "./index";
import type { Pack } from "./index";
import { searchTopics, normalize } from "./search";
import { parseRich, SECTION_ORDER, stripRich } from "./types";
import type { Lang } from "../i18n.svelte";

const PACKS: [Lang, Pack][] = [["tr", tr], ["en", en], ["ar", ar]];

/** Bir paketin bütün metin dizgeleri. */
function allStrings(p: Pack): string[] {
  const out: string[] = [...Object.values(p.ui), ...Object.values(p.sections), ...Object.values(p.hints)];
  for (const t of Object.values(p.topics)) {
    out.push(t.title, t.summary, ...t.steps, ...(t.tips ?? []));
    for (const s of t.scenarios) out.push(s.title, ...s.text);
  }
  return out;
}

describe("konu eşliği", () => {
  it("üç dilde aynı konu ve ipucu kimlikleri var", () => {
    const ids = Object.keys(tr.topics).sort();
    expect(Object.keys(en.topics).sort()).toEqual(ids);
    expect(Object.keys(ar.topics).sort()).toEqual(ids);
    const hints = Object.keys(tr.hints).sort();
    expect(Object.keys(en.hints).sort()).toEqual(hints);
    expect(Object.keys(ar.hints).sort()).toEqual(hints);
  });

  it("her konunun bir bölümü var ve sıra listesi eksiksiz", () => {
    expect([...TOPIC_IDS].sort()).toEqual(Object.keys(tr.topics).sort());
    for (const id of TOPIC_IDS) expect(SECTION_ORDER).toContain(TOPIC_SECTION[id]);
    for (const s of SECTION_ORDER) expect(TOPIC_IDS.some((id) => TOPIC_SECTION[id] === s)).toBe(true);
  });

  it("her ipucu geçerli bir konuya bağlanır", () => {
    for (const [h, topic] of Object.entries(HINT_TOPIC)) {
      expect(isTopicId(topic), h).toBe(true);
      expect(Object.keys(tr.hints)).toContain(h);
    }
    expect(Object.keys(HINT_TOPIC).sort()).toEqual(Object.keys(tr.hints).sort());
  });

  it("gruplama bütün konuları bir kez içerir", () => {
    const ids = groupTopics(tr).flatMap((g) => g.topics.map((t) => t.id));
    expect([...ids].sort()).toEqual([...TOPIC_IDS].sort());
  });
});

describe.each(PACKS)("içerik bütünlüğü (%s)", (_lang, p) => {
  it("her konuda en az bir adım ve bir senaryo var", () => {
    for (const [id, t] of Object.entries(p.topics)) {
      expect(t.title.trim(), id).not.toBe("");
      expect(t.summary.trim(), id).not.toBe("");
      expect(t.steps.length, `${id} adım`).toBeGreaterThanOrEqual(1);
      expect(t.scenarios.length, `${id} senaryo`).toBeGreaterThanOrEqual(1);
      for (const s of t.scenarios) {
        expect(s.title.trim(), id).not.toBe("");
        expect(s.text.length, id).toBeGreaterThanOrEqual(1);
      }
    }
  });

  it("HTML yok ve kalın işaretleri dengeli", () => {
    for (const s of allStrings(p)) {
      expect(s, s).not.toMatch(/<\/?[a-z!][^>]*>/i);
      expect(s, s).not.toMatch(/&(?:[a-z]+|#\d+);/i);
      expect(s.split("**").length % 2, `dengesiz ** : ${s}`).toBe(1);
      expect(s).not.toContain("{@html");
    }
  });

  it("ipuçları 1-2 cümle ve boş değil", () => {
    for (const [id, h] of Object.entries(p.hints)) {
      const plain = stripRich(h);
      expect(plain.length, id).toBeGreaterThan(20);
      expect(plain.length, id).toBeLessThan(260);
    }
  });
});

describe("parseRich", () => {
  it("kalın parçaları ayırır", () => {
    expect(parseRich("a **b** c")).toEqual([
      { t: "a ", b: false },
      { t: "b", b: true },
      { t: " c", b: false },
    ]);
    expect(parseRich("**x**")).toEqual([{ t: "x", b: true }]);
    expect(parseRich("düz")).toEqual([{ t: "düz", b: false }]);
  });
});

describe("arama", () => {
  it("Türkçe İ/ı doğru eşleşir", () => {
    // "İ" -> i, "I" -> ı; ikisi de ASCII "i" ile eşleşir.
    expect(normalize("İLK ÇOCUK", "tr")).toBe("ilk cocuk");
    expect(normalize("ILIK", "tr")).toBe("ilik");
    expect(normalize("ışık", "tr")).toBe("isik");
    expect(searchTopics(tr, "İLK ÇOCUK", "tr")).toContain("ilk-cocuk");
    expect(searchTopics(tr, "ilk çocuk", "tr")).toContain("ilk-cocuk");
    expect(searchTopics(tr, "ILK COCUK", "tr")).toContain("ilk-cocuk");
    // Başlıkta geçen "Şifreli yedek" hem büyük hem küçük yazımla bulunur.
    expect(searchTopics(tr, "ŞİFRELİ", "tr")).toContain("yedek");
    expect(searchTopics(tr, "şifreli", "tr")).toContain("yedek");
    expect(searchTopics(tr, "sifreli", "tr")).toContain("yedek");
  });

  it("İ'nin birleşik nokta işaretini bırakmaz (İngilizce yerel ayarında bile)", () => {
    expect(normalize("İ", "en")).toBe("i");
    expect(normalize("İstanbul", "tr")).toBe("istanbul");
  });

  it("aşı / asi aynı sonucu verir", () => {
    expect(searchTopics(tr, "aşı kartı", "tr")).toEqual(searchTopics(tr, "asi karti", "tr"));
    expect(searchTopics(tr, "aşı kartı", "tr").length).toBeGreaterThan(0);
  });

  it("başlıkta eşleşen konular öne gelir", () => {
    const hits = searchTopics(tr, "yedek", "tr");
    expect(hits[0]).toBe("yedek");
  });

  it("boş sorgu hepsini, anlamsız sorgu hiçbirini döndürür", () => {
    expect(searchTopics(tr, "  ", "tr").length).toBe(TOPIC_IDS.length);
    expect(searchTopics(tr, "zzzzqqq", "tr")).toEqual([]);
  });

  it("İngilizce ve Arapça aramalar çalışır", () => {
    expect(searchTopics(en, "WhatsApp", "en")).toContain("aile-gonder-ac");
    expect(searchTopics(en, "backup", "en")[0]).toBe("yedek");
    expect(searchTopics(ar, "نسخة احتياطية", "ar")).toContain("yedek");
    // Harekeler ve elif biçimleri sonucu bozmaz.
    expect(normalize("أَحْتِياطيّة", "ar")).toBe(normalize("احتياطيّة", "ar"));
  });
});
