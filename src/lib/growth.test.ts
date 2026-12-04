import { describe, expect, it } from "vitest";
import { cmToMm, kgToG, parseDecimal, pctClass, toField } from "./growth";

describe("parseDecimal", () => {
  it("virgül ve nokta kabul eder", () => {
    expect(parseDecimal("7,5")).toBe(7.5);
    expect(parseDecimal(" 7.5 ")).toBe(7.5);
    expect(parseDecimal("12")).toBe(12);
  });
  it("geçersizleri reddeder", () => {
    for (const s of ["", "abc", "-3", "1e3", "7,5,2", "1.234.5", ",5"]) expect(parseDecimal(s)).toBeNull();
  });
});
describe("birimler", () => {
  it("kg->g, cm->mm yuvarlar", () => {
    expect(kgToG(7.5)).toBe(7500);
    expect(kgToG(3.275)).toBe(3275);
    expect(cmToMm(50.3)).toBe(503);
    expect(toField(7.5)).toBe("7.5");
    expect(toField(null)).toBe("");
  });
  it("persentil sınıfı", () => {
    expect(pctClass(2.9)).toBe("low");
    expect(pctClass(3)).toBe("in");
    expect(pctClass(97)).toBe("in");
    expect(pctClass(97.1)).toBe("high");
  });
});
