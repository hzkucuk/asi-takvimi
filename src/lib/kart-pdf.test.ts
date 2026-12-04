import { describe, expect, it } from "vitest";
import { buildCardHtml, escapeHtml, slugify, type CardModel } from "./kart-pdf";

const base: CardModel = {
  lang: "tr", rtl: false, title: "Aşı Kartı", childName: "Ali", birthLabel: "Doğum", birthText: "1 Ocak 2026",
  headers: ["A", "B"], rows: [["KKK", "1. doz"]], customTitle: "Özel", customRows: [], generated: "g", source: "s", disclaimer: "d",
};

describe("escapeHtml", () => {
  it("tehlikeli karakterleri kaçırır", () => {
    expect(escapeHtml(`<script>alert("x")</script> & 'q' \``)).toBe("&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt; &amp; &#39;q&#39; &#96;");
    expect(escapeHtml("Şeker İçin")).toBe("Şeker İçin");
  });
});

describe("buildCardHtml", () => {
  it("kullanıcı metnini kaçırır", () => {
    const h = buildCardHtml({ ...base, childName: "<img src=x onerror=1>", rows: [["<b>x</b>", "\"'"]] });
    expect(h).not.toContain("<img");
    expect(h).not.toContain("<b>x</b>");
    expect(h).toContain("&lt;img src=x onerror=1&gt;");
  });
  it("Arapçada dir=rtl, diğerlerinde ltr", () => {
    expect(buildCardHtml({ ...base, lang: "ar", rtl: true })).toContain('<html lang="ar" dir="rtl">');
    expect(buildCardHtml(base)).toContain('<html lang="tr" dir="ltr">');
  });
  it("lang özniteliği enjekte edilemez", () => {
    expect(buildCardHtml({ ...base, lang: '"><script>' })).toContain('lang="tr"');
  });
  it("özel aşı tablosu yalnız satır varsa gelir", () => {
    expect(buildCardHtml(base)).not.toContain("<h2>");
    expect(buildCardHtml({ ...base, customRows: [["Y", "1"]] })).toContain("<h2>Özel</h2>");
  });
  it("uzak kaynak yok", () => {
    expect(buildCardHtml(base)).not.toMatch(/https?:\/\//);
  });
});

describe("slugify", () => {
  it("Türkçe harfleri sadeleştirir", () => {
    expect(slugify("Çağlar Şen")).toBe("caglar-sen");
    expect(slugify("علي")).toBe("cocuk");
  });
});
