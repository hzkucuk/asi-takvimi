import { beforeEach, describe, expect, it } from "vitest";
import type { ScheduleUpdate } from "./api";
import { changeCount, hasScheduleChanges, ineligibleReason, inviteGroups } from "./family";
import { setLangSetting, t } from "./i18n.svelte";

describe("inviteGroups", () => {
  it("25 karakteri 5 gruba böler", () => {
    expect(inviteGroups("ABCDEFGHJKMNPQRSTVWXYZ012")).toEqual(["ABCDE", "FGHJK", "MNPQR", "STVWX", "YZ012"]);
  });
  it("tire/boşluk/küçük harf ve işaretleri normalleştirir", () => {
    expect(inviteGroups("abcde-fghjk mnpqr\n")).toEqual(["ABCDE", "FGHJK", "MNPQR"]);
  });
  it("eksik uzunlukta son grup kısa kalır, boş girdi boş döner", () => {
    expect(inviteGroups("ABCDEFG")).toEqual(["ABCDE", "FG"]);
    expect(inviteGroups("")).toEqual([]);
  });
});

describe("bekleyen değişiklik şeridi çoğulu", () => {
  beforeEach(() => setLangSetting("tr", false));
  it("tr", () => {
    expect(t("family.banner", { count: 1 })).toBe("Eşinizin görmediği 1 değişiklik var");
    expect(t("family.banner", { count: 3 })).toBe("Eşinizin görmediği 3 değişiklik var");
  });
  it("en: tekil ve çoğul", () => {
    setLangSetting("en", false);
    expect(t("family.banner", { count: 1 })).toBe("Your partner has not seen 1 change");
    expect(t("family.banner", { count: 5 })).toBe("Your partner has not seen 5 changes");
  });
  it("ar: tüm kategoriler farklı biçim üretir", () => {
    setLangSetting("ar", false);
    const forms = [1, 2, 3, 11, 100].map((n) => t("family.banner", { count: n }));
    expect(new Set(forms).size).toBe(5);
    expect(forms[0]).toContain("تغييرًا واحدًا");
    expect(forms[1]).toContain("تغييرين");
    expect(forms[2]).toContain("3");
    for (const f of forms) expect(f).not.toContain("{");
  });
  it("gönderilmeyen eş değişikliği çoğulu", () => {
    setLangSetting("en", false);
    expect(t("family.peer.pending", { count: 1 })).toBe("1 change not sent");
    expect(t("family.peer.pending", { count: 2 })).toBe("2 changes not sent");
  });
});

describe("takvim güncelleme özeti", () => {
  const base: ScheduleUpdate = { to_version: "2026-09", date: "2026-12-01", changes: [], disclaimer: "x", kaynak: "k", kaynak_url: "u", surum_tarihi: "2026-09" };
  const dose = { vaccine_code: "KKK", vaccine_name: "KKK", dose_label: "1. doz" };
  it("boş ya da null özet gösterilmez", () => {
    expect(hasScheduleChanges(null)).toBe(false);
    expect(hasScheduleChanges(base)).toBe(false);
    expect(hasScheduleChanges({ ...base, changes: [{ child_id: 1, child_name: "A", added: [], moved: [], orphaned: [], removed: [] }] })).toBe(false);
  });
  it("kalem varsa gösterilir ve sayılır", () => {
    const c = { child_id: 1, child_name: "A", added: [{ dose, due_date: "2027-01-01" }], moved: [], orphaned: [dose], removed: [] };
    expect(changeCount(c)).toBe(2);
    expect(hasScheduleChanges({ ...base, changes: [c] })).toBe(true);
  });
});

describe("ineligibleReason", () => {
  it("yalnızca dolu metni döner", () => {
    expect(ineligibleReason({})).toBeNull();
    expect(ineligibleReason({ uygun_degil: null })).toBeNull();
    expect(ineligibleReason({ uygun_degil: "  " })).toBeNull();
    expect(ineligibleReason({ uygun_degil: "Doğum tarihi uygun değil" })).toBe("Doğum tarihi uygun değil");
  });
});
