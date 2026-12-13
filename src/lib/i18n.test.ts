import { afterEach, describe, expect, it } from "vitest";
import tr from "./locales/tr";
import en from "./locales/en";
import ar from "./locales/ar";
import type { Msg, PluralCat } from "./locales/types";
import {
  detectLang, errorText, formatNumber, i18n, isRtl, LANGS, setLangSetting, t, tSplit,
} from "./i18n.svelte";
import { ageDetail, ageText, formatLong, formatShort, formatToday, monthTag, relativeDays } from "./date";
import { doseLabel, localizeSuggestion, localizeVaccine, periodLabel } from "./catalog-i18n";
import type { CatalogVaccine } from "./api";

afterEach(() => setLangSetting("tr", false));

describe("detectLang", () => {
  it("ar* -> ar, en* -> en, aksi halde tr", () => {
    expect(detectLang("ar")).toBe("ar");
    expect(detectLang("ar-SY")).toBe("ar");
    expect(detectLang("AR-sa")).toBe("ar");
    expect(detectLang("en-US")).toBe("en");
    expect(detectLang("en")).toBe("en");
    expect(detectLang("tr-TR")).toBe("tr");
    expect(detectLang("de-DE")).toBe("tr");
    expect(detectLang("")).toBe("tr");
  });
});

describe("t(): enterpolasyon", () => {
  it("{ad} parametrelerini doldurur", () => {
    expect(t("today.next", { name: "Defne" })).toBe("Defne · sıradaki");
    setLangSetting("en", false);
    expect(t("today.next", { name: "Defne" })).toBe("Defne · next");
  });
  it("bilinmeyen parametre yer tutucu olarak kalır", () => {
    expect(t("today.next")).toBe("{name} · sıradaki");
  });
  it("sayılar Latin rakamla biçimlenir (Arapçada da)", () => {
    setLangSetting("ar", false);
    expect(formatNumber(2026)).toBe("2026");
    expect(t("past.step", { n: 2, total: 2 })).toBe("الخطوة 2 / 2");
  });
  it("her dilde anahtarın iletisi sıfır parametre ile bile bozulmaz", () => {
    for (const l of LANGS) {
      setLangSetting(l, false);
      expect(t("common.save").length).toBeGreaterThan(0);
    }
  });
});

describe("çoğul", () => {
  it("Türkçe: tek biçim", () => {
    expect(t("rel.late", { count: 1 })).toBe("1 gün gecikti");
    expect(t("rel.late", { count: 5 })).toBe("5 gün gecikti");
  });
  it("İngilizce: one / other", () => {
    setLangSetting("en", false);
    expect(t("rel.late", { count: 1 })).toBe("1 day overdue");
    expect(t("rel.late", { count: 2 })).toBe("2 days overdue");
    expect(t("rel.late", { count: 0 })).toBe("0 days overdue");
  });
  it("Arapça: zero/one/two/few/many/other", () => {
    setLangSetting("ar", false);
    const cases: [number, string][] = [
      [0, "متأخر 0 يوم"],
      [1, "متأخر يوم واحد"],
      [2, "متأخر يومان"],
      [3, "متأخر 3 أيام"],
      [10, "متأخر 10 أيام"],
      [11, "متأخر 11 يومًا"],
      [99, "متأخر 99 يومًا"],
      [100, "متأخر 100 يوم"],
      [102, "متأخر 102 يوم"],
      [103, "متأخر 103 أيام"],
    ];
    for (const [n, want] of cases) expect(t("rel.late", { count: n })).toBe(want);
  });
  it("Arapça: tamlayan hâlindeki ikil (yaklaşan gün)", () => {
    setLangSetting("ar", false);
    expect(t("rel.in", { count: 2 })).toBe("بعد يومين");
    expect(t("ago.days", { count: 2 })).toBe("منذ يومين");
  });
  it("count yoksa other kullanılır", () => {
    setLangSetting("en", false);
    expect(t("tag.inDays")).toBe("{count} days");
  });
});

describe("yedek (fallback)", () => {
  it("eksik anahtar Türkçeye, o da yoksa anahtarın kendisine düşer", () => {
    const en2 = en as Record<string, Msg>;
    const saved = en2["common.save"];
    delete en2["common.save"];
    try {
      setLangSetting("en", false);
      expect(t("common.save")).toBe("Kaydet");
    } finally {
      en2["common.save"] = saved;
    }
    // @ts-expect-error: var olmayan anahtar derleme hatasıdır; çalışma zamanında anahtarın kendisi döner
    expect(t("yok.boyle.bir.anahtar")).toBe("yok.boyle.bir.anahtar");
  });
});

describe("yerel dosyalar", () => {
  const keys = Object.keys(tr).sort();
  const params = (s: string) => [...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort().join(",");
  const forms = (m: Msg): string[] => (typeof m === "string" ? [m] : Object.values(m as Record<PluralCat, string>));

  it("en ve ar, tr ile aynı anahtarlara sahip", () => {
    expect(Object.keys(en).sort()).toEqual(keys);
    expect(Object.keys(ar).sort()).toEqual(keys);
  });
  it("her iletide aynı {parametre} kümesi bulunur (çoğul biçimler dâhil)", () => {
    for (const [name, dict] of [["en", en], ["ar", ar]] as const) {
      for (const k of keys) {
        const want = params(forms((tr as Record<string, Msg>)[k]).join(" "));
        for (const f of forms((dict as Record<string, Msg>)[k])) {
          const got = params(f);
          // Arapçada bazı çoğul biçimlerde sayı sözcükle yazılır ("يوم واحد"): count olmayabilir, fazlası olamaz.
          const gotSet = new Set(got.split(",").filter(Boolean));
          const wantSet = new Set(want.split(",").filter(Boolean));
          for (const g of gotSet) expect(wantSet.has(g), `${name}:${k} fazla {${g}}`).toBe(true);
          for (const w of wantSet) {
            if (w === "count" && typeof (dict as Record<string, Msg>)[k] !== "string") continue;
            expect(gotSet.has(w), `${name}:${k} eksik {${w}}`).toBe(true);
          }
        }
      }
    }
  });
  it("Arapça çoğul iletilerde other zorunlu, kategori adları geçerli", () => {
    for (const m of Object.values(ar as Record<string, Msg>)) {
      if (typeof m === "string") continue;
      expect(typeof m.other).toBe("string");
      for (const k of Object.keys(m)) expect(["zero", "one", "two", "few", "many", "other"]).toContain(k);
    }
  });
});

describe("dil ve yön", () => {
  it("yalnızca Arapça sağdan sola", () => {
    expect(isRtl("ar")).toBe(true);
    expect(isRtl("tr")).toBe(false);
    expect(isRtl("en")).toBe(false);
    setLangSetting("ar", false);
    expect(i18n.lang).toBe("ar");
    expect(isRtl()).toBe(true);
  });
});

describe("tarih ve yaş biçimleri dile göre", () => {
  it("İngilizce", () => {
    setLangSetting("en", false);
    expect(formatLong("2026-03-14")).toBe("14 March 2026");
    expect(monthTag("2026-12-14")).toBe("DEC");
    expect(formatToday("2026-12-03")).toMatch(/^Thursday, 3 December$/);
    expect(ageText("2026-03-14", "2026-12-03")).toBe("8 months old");
    expect(ageDetail("2026-03-14", "2026-12-03")).toBe("8 months, 2 weeks");
    expect(relativeDays(1)).toBe("Tomorrow");
  });
  it("Arapça: Miladi takvim, Latin rakam", () => {
    setLangSetting("ar", false);
    const s = formatLong("2026-03-14");
    expect(s).toMatch(/^14 .+ 2026$/);
    expect(s).not.toMatch(/[٠-٩]/); // Arap-Hint rakamı yok
    expect(formatShort("2026-03-14")).not.toMatch(/[٠-٩]/);
    expect(ageText("2026-03-14", "2026-12-03")).toBe("8 أشهر");
    expect(ageDetail("2026-03-14", "2026-12-03")).toBe("8 أشهر، أسبوعان");
  });
});

describe("katalog bindirmesi", () => {
  const altili: CatalogVaccine = {
    ulke: "TR", kod: "ALTILI", ad: "Altılı karma", kisa_ad: "Altılı karma", tam_ad: "x", aciklama: "y", dozlar: [],
  };
  it("Türkçede olduğu gibi döner", () => {
    expect(localizeVaccine(altili)).toBe(altili);
    expect(doseLabel("2. doz")).toBe("2. doz");
    expect(periodLabel("2. ay sonu")).toBe("2. ay sonu");
  });
  it("yerel ad + kısa açıklama korunur", () => {
    setLangSetting("en", false);
    expect(localizeVaccine(altili).ad).toBe("Altılı karma (6-in-1: DTaP-IPV-Hib-HepB)");
    expect(localizeVaccine(altili).kisa_ad).toBe("Altılı karma");
    setLangSetting("ar", false);
    expect(localizeVaccine(altili).ad).toContain("Altılı karma");
  });
  it("doz etiketi ve yaş dönemi çevrilir; bilinmeyen metin olduğu gibi kalır", () => {
    setLangSetting("en", false);
    expect(doseLabel("2. doz")).toBe("Dose 2");
    expect(doseLabel("Rapel")).toContain("Booster");
    expect(doseLabel("Benim notum")).toBe("Benim notum");
    expect(periodLabel("Doğumda")).toBe("At birth");
    expect(periodLabel("12. ay sonu")).toBe("End of month 12");
    expect(periodLabel("48. ay (4 yaş)")).toBe("Month 48 (age 4)");
    expect(periodLabel("13 yaş")).toBe("Age 13");
    setLangSetting("ar", false);
    expect(doseLabel("1. doz")).toBe("الجرعة 1");
    expect(periodLabel("2. ay sonu")).toBe("نهاية الشهر 2");
  });
  it("öneri adı Türkçe anahtarla bulunur", () => {
    setLangSetting("en", false);
    expect(localizeSuggestion({ ad: "Rotavirüs", not: "x" }).ad).toContain("Rotavirus");
    expect(localizeSuggestion({ ad: "Bilinmeyen", not: "n" })).toEqual({ ad: "Bilinmeyen", not: "n" });
  });
});

describe("errorText", () => {
  it("Türkçede arka uç iletisi olduğu gibi", () => {
    expect(errorText({ code: "validation", message: "Geçerli bir e-posta adresi girin." })).toBe("Geçerli bir e-posta adresi girin.");
    expect(errorText(null)).toBe(tr["error.unknown"]);
  });
  it("diğer dillerde bilinen ileti çevrilir, bilinmeyen koda göre genel ileti olur", () => {
    setLangSetting("en", false);
    expect(errorText({ code: "validation", message: "Geçerli bir e-posta adresi girin." })).toBe("Enter a valid email address.");
    expect(errorText({ code: "backup", message: "Bir şey oldu: ayrıntı" })).toBe(en["error.backup"]);
    setLangSetting("ar", false);
    expect(errorText({ code: "internal", message: "x" })).toBe(ar["error.internal"]);
  });
});

describe("tSplit", () => {
  it("bağlantılı cümleyi ikiye böler", () => {
    expect(tSplit("report.noContacts")).toEqual(["Raporu doğrudan bir doktora göndermek için ", "."]);
  });
  it("her dilde bölünür (Arapçada yön yalıtımı ayracı bozmaz)", () => {
    for (const l of ["tr", "en", "ar"] as const) {
      setLangSetting(l, false);
      const [a, b] = tSplit("report.noContacts");
      expect(a.length, l).toBeGreaterThan(5);
      expect(b, l).toBe(".");
      expect(a + b, l).not.toContain("link");
    }
    setLangSetting("tr", false);
  });
});

import { isolateLatin, stripBidi } from "./i18n.svelte";
describe("isolateLatin", () => {
  it("Latin dizileri yalıtır, rakamlara dokunmaz", () => {
    const s = isolateLatin("الجرعة 2 · KKK");
    expect(s).toBe("الجرعة 2 · \u2068KKK\u2069");
  });
  it("boşluksuz kodda tire bölünmez", () => {
    expect(isolateLatin("السداسي: DTaP-IPV")).toBe("السداسي: \u2068DTaP\u2011IPV\u2069");
  });
  it("iki kez uygulanınca değişmez, stripBidi temizler", () => {
    const once = isolateLatin("Ali Kerem");
    expect(isolateLatin(once)).toBe(once);
    expect(stripBidi(once)).toBe("Ali Kerem");
  });
});
