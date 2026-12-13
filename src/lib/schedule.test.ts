import { describe, expect, it } from "vitest";
import type { Catalog, Dose } from "./api";
import { buildIndex, doseListText, groupDoses, isOverdue, progress, ringSegs, sameVisit, shortName, visitGroups } from "./schedule";

const cat: Catalog = {
  surum: "2026-09", kaynak_ozet: "", kaynak_url: "", ozel_oneriler: [], ulkeler: [],
  asilar: [
    { ulke: "TR", kod: "KKK", ad: "Kızamık", kisa_ad: "KKK", tam_ad: "", aciklama: "", dozlar: [
      { doz: 0, etiket: "Ek doz", yas_ay: 9, yas_metin: "9. ay sonu", min_ara_gun: null, min_ara_not: null },
      { doz: 1, etiket: "1. doz", yas_ay: 12, yas_metin: "12. ay sonu", min_ara_gun: null, min_ara_not: null },
    ] },
    { ulke: "TR", kod: "HEPB", ad: "Hepatit B", kisa_ad: "Hep-B", tam_ad: "", aciklama: "", dozlar: [
      { doz: 1, etiket: "1. doz", yas_ay: 0, yas_metin: "Doğumda", min_ara_gun: null, min_ara_not: null },
    ] },
  ],
};
const idx = buildIndex(cat);
let n = 0;
function dose(p: Partial<Dose>): Dose {
  return {
    id: ++n, child_id: 1, vaccine_code: "KKK", vaccine_name: "Kızamık", dose_label: "1. doz", due_date: "2027-03-14",
    status: "planned", done_date: null, place: null, lot_no: null, note: null, is_custom: false, schedule_version: "2026-09", uid: `u${n}`, updated_at: "", shifted: false, ...p,
  };
}

describe("groupDoses", () => {
  it("yaş etiketine göre sıralar, özel aşılar sona gider", () => {
    const list = [
      dose({ vaccine_code: "OZEL", vaccine_name: "Grip", dose_label: "1. doz", is_custom: true, due_date: "2026-12-21" }),
      dose({ dose_label: "1. doz", due_date: "2027-03-14" }),
      dose({ dose_label: "Ek doz", due_date: "2026-12-14" }),
      dose({ vaccine_code: "HEPB", vaccine_name: "Hepatit B", due_date: "2026-03-14" }),
    ];
    const g = groupDoses(list, idx);
    expect(g.map((x) => x.title)).toEqual(["Doğumda", "9. ay sonu", "12. ay sonu", "Özel aşılar"]);
    expect(g[1].date).toBe("2026-12-14");
  });
  it("aynı yaştaki farklı aşıları birleştirir", () => {
    const list = [
      dose({ vaccine_code: "KKK", dose_label: "1. doz" }),
      dose({ vaccine_code: "HEPB", dose_label: "1. doz", due_date: "2026-03-14" }),
    ];
    expect(groupDoses(list, idx)).toHaveLength(2);
    const same = [dose({ dose_label: "1. doz" }), dose({ dose_label: "1. doz", due_date: "2027-03-20" })];
    const g = groupDoses(same, idx);
    expect(g).toHaveLength(1);
    expect(g[0].date).toBe("2027-03-14");
  });
  it("katalogda olmayan resmi doz 'Diğer' grubuna düşer", () => {
    const g = groupDoses([dose({ dose_label: "9. doz" })], idx);
    expect(g[0].title).toBe("Diğer");
  });
});

describe("progress / isOverdue", () => {
  it("sayar", () => {
    const list = [
      dose({ status: "done" }),
      dose({ due_date: "2026-11-01" }),
      dose({ status: "postponed", due_date: "2026-12-10" }),
      dose({ status: "skipped", due_date: "2026-01-01" }),
    ];
    expect(progress(list, "2026-12-03")).toEqual({ done: 1, total: 4, overdue: 1 });
    expect(isOverdue(list[3], "2026-12-03")).toBe(false);
  });
});

describe("sameVisit / visitGroups / metin", () => {
  it("aynı çocuk ve aynı tarihteki bekleyenleri bulur", () => {
    const a = dose({ due_date: "2026-11-20" });
    const b = dose({ due_date: "2026-11-20", vaccine_code: "HEPB" });
    const c = dose({ due_date: "2026-11-21" });
    const d = dose({ due_date: "2026-11-20", child_id: 2 });
    const e = dose({ due_date: "2026-11-20", status: "done" });
    expect(sameVisit([a, b, c, d, e], a).map((x) => x.id)).toEqual([b.id]);
  });
  it("visitGroups çocuk+tarihe göre böler", () => {
    const v = visitGroups([
      { child_id: 1, due_date: "a" }, { child_id: 1, due_date: "a" }, { child_id: 2, due_date: "a" }, { child_id: 1, due_date: "b" },
    ]);
    expect(v.map((x) => x.length)).toEqual([2, 1, 1]);
  });
  it("kısa ad ve liste metni", () => {
    const a = dose({ dose_label: "Ek doz" });
    const b = dose({ vaccine_code: "OZEL", vaccine_name: "Grip", dose_label: "Rapel", is_custom: true });
    expect(shortName(idx, a)).toBe("KKK");
    expect(doseListText(idx, [a, b])).toBe("KKK ek doz, Grip rapel");
  });
});

describe("ringSegs", () => {
  it("dönemleri yapıldı / gecikti / sıradaki / plan olarak işaretler, özel aşıyı almaz", () => {
    const list = [
      dose({ vaccine_code: "HEPB", dose_label: "1. doz", due_date: "2026-03-14", status: "done" }),
      dose({ dose_label: "Ek doz", due_date: "2026-11-14" }),
      dose({ dose_label: "1. doz", due_date: "2027-03-14" }),
      dose({ vaccine_code: "OZEL", vaccine_name: "Grip", is_custom: true, due_date: "2026-12-21" }),
    ];
    expect(ringSegs(groupDoses(list, idx), "2026-12-03")).toEqual(["done", "late", "next"]);
    expect(ringSegs(groupDoses(list, idx), "2026-11-01")).toEqual(["done", "next", "plan"]);
  });
});
