import { describe, expect, it } from "vitest";
import { emailValid, phoneDisplay, phoneValid } from "./phone";

describe("phoneDisplay", () => {
  it("Türkiye numarasını gruplar", () => {
    expect(phoneDisplay("+905321234567")).toBe("0532 123 45 67");
    expect(phoneDisplay("+903122223344")).toBe("0312 222 33 44");
  });
  it("diğerlerini olduğu gibi bırakır", () => {
    expect(phoneDisplay("+491512345678")).toBe("+491512345678");
    expect(phoneDisplay("+90532")).toBe("+90532");
    expect(phoneDisplay("")).toBe("");
  });
});

describe("phoneValid / emailValid", () => {
  it("arka uçla aynı telefon kuralları", () => {
    for (const ok of ["0532 123 45 67", "532-123-4567", "+90 (532) 123 45 67", "0090 312 222 33 44", "+49 151 2345678", "0049 1512345678"])
      expect(phoneValid(ok), ok).toBe(true);
    for (const bad of ["", "12345", "0632 123 45 67", "+90 532 123 45", "+0123456789", "+1234567", "05321234567x", "٠٥٣٢١٢٣٤٥٦٧"])
      expect(phoneValid(bad), bad).toBe(false);
  });
  it("arka uçla aynı e-posta kuralları", () => {
    for (const ok of ["abc@ornek.com", "a.b@x.co.uk"]) expect(emailValid(ok), ok).toBe(true);
    for (const bad of ["abc", "a@b", "a@@b.com", ".a@b.com", "a..b@c.com", "a@b..com", "a@-b.com", "a b@c.com", "a@b.com?x", "a@b."])
      expect(emailValid(bad), bad).toBe(false);
  });
});
