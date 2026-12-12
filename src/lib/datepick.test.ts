import { describe, expect, it } from "vitest";
import { dayOut, daysInMonth, joinParts, monthOut, splitISO, yearRange } from "./datepick";

describe("datepick", () => {
  it("ay uzunluğu ve artık yıl", () => {
    expect(daysInMonth(2024, 2)).toBe(29);
    expect(daysInMonth(2026, 2)).toBe(28);
    expect(daysInMonth(2026, 12)).toBe(31);
  });
  it("eksik parça boş değer verir", () => {
    expect(joinParts({ y: 2016, m: 3, d: null })).toBe("");
  });
  it("31 Şubat ayın sonuna kırpılır", () => {
    expect(joinParts({ y: 2016, m: 2, d: 31 })).toBe("2016-02-29");
  });
  it("sınır dışı tarih sınıra çekilir", () => {
    expect(joinParts({ y: 2026, m: 12, d: 30 }, undefined, "2026-12-12")).toBe("2026-12-12");
    expect(joinParts({ y: 2020, m: 1, d: 1 }, "2020-05-10")).toBe("2020-05-10");
  });
  it("ayrıştırma", () => {
    expect(splitISO("2016-07-04")).toEqual({ y: 2016, m: 7, d: 4 });
    expect(splitISO("")).toEqual({ y: null, m: null, d: null });
  });
  it("yıl aralığı varsayılanları", () => {
    expect(yearRange(undefined, undefined, "2026-12-12")).toEqual([1926, 2036]);
    expect(yearRange("1900-01-01", "2026-12-12", "2026-12-12")).toEqual([1900, 2026]);
  });
  it("sınır dışı ay ve gün kapatılır", () => {
    expect(monthOut(2026, 12, undefined, "2026-12-12")).toBe(false);
    expect(monthOut(2026, 11, "2026-12-01")).toBe(true);
    expect(dayOut(2026, 12, 13, undefined, "2026-12-12")).toBe(true);
    expect(dayOut(2026, 2, 30)).toBe(true);
    expect(dayOut(null, null, 31)).toBe(false);
  });
});
