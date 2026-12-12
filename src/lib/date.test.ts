import { describe, expect, it } from "vitest";
import {
  addDays, addMonths, ageDetail, ageText, agoText, diffDays, formatLong, formatMonthYear, formatToday,
  initialOf, isValidISO, monthTag, parseISO, relativeDays, toISO, todayISO, trLower,
} from "./date";

describe("toISO / todayISO", () => {
  it("yerel bileşenlerden üretir (UTC kayması yok)", () => {
    // Yerel gece yarısından hemen sonra: toISOString() UTC+ bölgelerde bir önceki günü verirdi.
    expect(toISO(new Date(2026, 0, 1, 0, 5))).toBe("2026-01-01");
    expect(toISO(new Date(2026, 11, 31, 23, 59))).toBe("2026-12-31");
    expect(todayISO(new Date(2027, 2, 9, 0, 0, 1))).toBe("2027-03-09");
  });
});

describe("parseISO", () => {
  it("geçerli tarihi ayrıştırır", () => {
    expect(parseISO("2026-03-14")).toEqual({ y: 2026, m: 3, d: 14 });
  });
  it("biçim ve takvim hatalarını reddeder", () => {
    for (const s of ["", "2026-3-14", "2026-02-30", "2026-13-01", "14.03.2026", "2026-03-14T00:00", "abcd-ef-gh"]) {
      expect(isValidISO(s)).toBe(false);
    }
    expect(isValidISO("2028-02-29")).toBe(true);
    expect(isValidISO("2027-02-29")).toBe(false);
  });
});

describe("diffDays / addDays / addMonths", () => {
  it("gün farkı DST'den etkilenmez", () => {
    expect(diffDays("2026-03-28", "2026-03-30")).toBe(2);
    expect(diffDays("2026-10-24", "2026-10-26")).toBe(2);
    expect(diffDays("2026-12-03", "2026-11-20")).toBe(-13);
  });
  it("gün ekler (ay/yıl taşması)", () => {
    expect(addDays("2026-12-30", 3)).toBe("2027-01-02");
    expect(addDays("2028-02-28", 1)).toBe("2028-02-29");
    expect(addDays("2026-03-01", -1)).toBe("2026-02-28");
  });
  it("ay ekler, ay sonuna sıkıştırır", () => {
    expect(addMonths("2026-03-14", 9)).toBe("2026-12-14");
    expect(addMonths("2026-01-31", 1)).toBe("2026-02-28");
    expect(addMonths("2028-01-31", 1)).toBe("2028-02-29");
    expect(addMonths("2026-11-15", 3)).toBe("2027-02-15");
    expect(addMonths("2026-03-14", 12)).toBe("2027-03-14");
  });
});

describe("ageText", () => {
  const birth = "2026-03-14";
  it("gün / hafta / ay / yaş", () => {
    expect(ageText(birth, "2026-03-14")).toBe("Yeni doğdu");
    expect(ageText(birth, "2026-03-17")).toBe("3 günlük");
    expect(ageText(birth, "2026-03-28")).toBe("2 haftalık");
    expect(ageText(birth, "2026-04-13")).toBe("4 haftalık");
    expect(ageText(birth, "2026-04-14")).toBe("1 aylık");
    expect(ageText(birth, "2026-12-03")).toBe("8 aylık");
    expect(ageText(birth, "2028-03-13")).toBe("23 aylık");
    expect(ageText(birth, "2028-03-14")).toBe("2 yaş");
    expect(ageText("2022-03-14", "2026-12-03")).toBe("4 yaş");
  });
  it("ay sonu doğumlarda tutarlı", () => {
    expect(ageText("2026-01-31", "2026-02-27")).toBe("3 haftalık");
    expect(ageText("2026-01-31", "2026-02-28")).toBe("1 aylık");
  });
  it("gelecekteki doğum tarihinde negatif üretmez", () => {
    expect(ageText("2027-01-01", "2026-12-03")).toBe("Yeni doğdu");
  });
});

describe("ageDetail", () => {
  it("ay + hafta", () => {
    expect(ageDetail("2026-03-14", "2026-12-03")).toBe("8 aylık, 2 haftalık");
    expect(ageDetail("2026-03-14", "2026-12-01")).toBe("8 aylık, 2 haftalık");
    expect(ageDetail("2026-03-14", "2026-11-14")).toBe("8 aylık");
  });
  it("yaş + ay", () => {
    expect(ageDetail("2025-03-14", "2026-12-03")).toBe("1 yaş, 8 aylık");
    expect(ageDetail("2022-03-14", "2026-03-14")).toBe("4 yaş");
  });
  it("yenidoğan", () => {
    expect(ageDetail("2026-12-01", "2026-12-03")).toBe("2 günlük");
  });
});

describe("biçimleme", () => {
  it("uzun tarih ve ay adı", () => {
    expect(formatLong("2026-03-14")).toBe("14 Mart 2026");
    expect(formatMonthYear("2026-09")).toBe("Eylül 2026");
    expect(monthTag("2026-12-14")).toBe("ARA");
  });
  it("bugün başlığı", () => {
    expect(formatToday("2026-12-03")).toBe("3 Aralık, Perşembe");
  });
  it("göreli gün", () => {
    expect(relativeDays(-13)).toBe("13 gün gecikti");
    expect(relativeDays(0)).toBe("Bugün");
    expect(relativeDays(1)).toBe("Yarın");
    expect(relativeDays(11)).toBe("11 gün sonra");
    expect(relativeDays(-59)).toBe("59 gün gecikti");
    expect(relativeDays(-60)).toBe("1 ay gecikti");
    expect(relativeDays(-4670)).toBe("12 yıl gecikti");
    expect(relativeDays(400)).toBe("13 ay sonra");
    expect(agoText(42)).toBe("42 gün önce");
    expect(agoText(1)).toBe("Dün");
  });
});

describe("Türkçe harf kuralları", () => {
  it("trLower İ/I", () => {
    expect(trLower("İĞNE ISI")).toBe("iğne ısı");
  });
  it("initialOf", () => {
    expect(initialOf("  ilke")).toBe("İ");
    expect(initialOf("ışık")).toBe("I");
    expect(initialOf("")).toBe("?");
    expect(initialOf("   ")).toBe("?");
  });
});
