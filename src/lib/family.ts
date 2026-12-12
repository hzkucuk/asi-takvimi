// Aile eşitlemesi ve takvim güncelleme özeti için saf (durumsuz) yardımcılar. Testler family.test.ts'te.
import type { ChildChanges, ScheduleUpdate } from "./api";

/** Davet kodunu 5'er karakterlik gruplara böler ("ABCDE FGHJK ..."). Boşluk, tire ve diğer işaretler atılır, harf büyütülür. */
export function inviteGroups(code: string): string[] {
  const clean = code.replace(/[^0-9A-Za-z]/g, "").toUpperCase();
  const out: string[] = [];
  for (let i = 0; i < clean.length; i += 5) out.push(clean.slice(i, i + 5));
  return out;
}

/** Bir çocuğun güncelleme özetindeki toplam kalem sayısı. */
export function changeCount(c: ChildChanges): number {
  return c.added.length + c.moved.length + c.orphaned.length + c.removed.length;
}

/** Özet gösterilmeye değer mi (boş değişiklik listesi ya da null gösterilmez). */
export function hasScheduleChanges(u: ScheduleUpdate | null | undefined): u is ScheduleUpdate {
  return !!u && u.changes.some((c) => changeCount(c) > 0);
}

/** Dozun bilgi amaçlı "uygun değil" nedeni; yoksa null. */
export function ineligibleReason(d: { uygun_degil?: string | null }): string | null {
  return typeof d.uygun_degil === "string" && d.uygun_degil.trim() !== "" ? d.uygun_degil : null;
}
