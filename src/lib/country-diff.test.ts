import { describe, expect, it } from "vitest";
import { diffWithTurkey, vaccineVsTurkey } from "./country-diff";
import type { CatalogVaccine } from "./api";
import tr from "../../src-tauri/data/tr-takvim-2026-09.json";
import de from "../../src-tauri/data/ulkeler/de.json";
import us from "../../src-tauri/data/ulkeler/us.json";

// Rust kataloğu gibi: aşının ülkesi dosyanın ülkesidir.
const load = (f: { asilar: unknown[] }, ulke: string) => (f.asilar as CatalogVaccine[]).map((v) => ({ ...v, ulke }));
const all = [...load(tr, "TR"), ...load(de, "DE"), ...load(us, "US")];
const flat = (rows: { diseases: string[] }[]) => rows.flatMap((r) => r.diseases);

describe("Türkiye ile karşılaştırma", () => {
  it("Türkiye için karşılaştırma yok", () => {
    expect(diffWithTurkey(all, "TR")).toBeNull();
  });

  it("Almanya: rotavirüs, MenB, HPV orada var; BCG ve hepatit A yalnız Türkiye'de", () => {
    const d = diffWithTurkey(all, "DE")!;
    expect(flat(d.onlyThere)).toEqual(expect.arrayContaining(["rota", "menb", "hpv"]));
    expect(flat(d.onlyTR)).toEqual(expect.arrayContaining(["verem", "hepa"]));
    // her hastalık tek bir grupta
    const every = [...flat(d.onlyThere), ...flat(d.onlyTR), ...flat(d.changed), ...flat(d.same)];
    expect(new Set(every).size).toBe(every.length);
    for (const r of d.onlyThere) expect(r.tr).toBeUndefined();
    for (const r of d.changed) expect(r.tr && r.there).toBeTruthy();
  });

  it("aynı sonuçlu hastalıklar tek satırda toplanır", () => {
    const d = diffWithTurkey(all, "US")!;
    const row = [...d.changed, ...d.same].find((r) => r.diseases.includes("difteri"))!;
    // Türkiye'de 13 yaştaki Td boğmaca içermez: difteri ve tetanos bir satır, boğmaca ayrı.
    expect(row.diseases).toEqual(["difteri", "tetanos"]);
    expect(row.tr!.firstText).toBe("2. ay sonu");
    const kkk = [...d.changed, ...d.same].find((r) => r.diseases.includes("kizamik"))!;
    expect(kkk.diseases).toEqual(["kizamik", "kizamikcik", "kabakulak"]);
  });

  it("ülke aşısının Türkiye karşılığı", () => {
    const rota = all.find((v) => v.kod === "US_RV")!;
    expect(vaccineVsTurkey(all, rota)).toEqual([{ diseases: ["rota"], tr: undefined }]);
    const mmr = all.find((v) => v.kod === "US_MMR")!;
    const r = vaccineVsTurkey(all, mmr);
    expect(r).toHaveLength(1);
    expect(r[0].tr!.doses).toBeGreaterThan(0);
    expect(vaccineVsTurkey(all, all.find((v) => v.ulke === "TR")!)).toEqual([]);
  });
});
