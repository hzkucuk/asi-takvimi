import { describe, expect, it } from "vitest";
import { phoneDisplay } from "./phone";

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
