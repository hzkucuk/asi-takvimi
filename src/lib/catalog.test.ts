import { describe, expect, it } from "vitest";
import catalogJson from "../../src-tauri/data/tr-takvim-2026-09.json";
import catalogAr from "./locales/catalog.ar";
import catalogEn from "./locales/catalog.en";

// Rust katalogu (değiştirilmez) ile çeviri tabloları aynı kod ve öneri kümesine sahip olmalı:
// yeni bir aşı kodu eklenirse bu test hangi dilde eksik olduğunu söyler.
const cat = catalogJson as {
  surum: string;
  asilar: { kod: string }[];
  ozel_oneriler: { ad: string }[];
};

describe("katalog çevirileri", () => {
  for (const [name, c] of [["en", catalogEn], ["ar", catalogAr]] as const) {
    it(`${name}: her aşı kodu, öneri ve kaynak çevrilmiş`, () => {
      for (const v of cat.asilar) {
        const o = (c.vaccines as Record<string, { ad: string; kisa_ad: string; tam_ad: string; aciklama: string }>)[v.kod];
        expect(o, `${name}: ${v.kod}`).toBeDefined();
        for (const f of ["ad", "kisa_ad", "tam_ad", "aciklama"] as const) expect(o[f].length, `${name}:${v.kod}.${f}`).toBeGreaterThan(0);
      }
      expect(Object.keys(c.vaccines).sort()).toEqual(cat.asilar.map((v) => v.kod).sort());
      for (const s of cat.ozel_oneriler) {
        const o = (c.suggestions as Record<string, { ad: string; not: string }>)[s.ad];
        expect(o, `${name}: ${s.ad}`).toBeDefined();
        expect(o.not.length).toBeGreaterThan(0);
      }
      expect(Object.keys(c.suggestions).sort()).toEqual(cat.ozel_oneriler.map((s) => s.ad).sort());
      expect(c.sources[cat.surum]).toBeDefined();
    });
  }
});
