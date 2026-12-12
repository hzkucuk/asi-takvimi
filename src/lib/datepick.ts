// Gün · Ay · Yıl seçicisinin saf mantığı (DatePick.svelte kullanır). Tarihler "YYYY-AA-GG".
import { parseISO } from "./date";

export interface Parts { y: number | null; m: number | null; d: number | null }

const pad = (n: number, w = 2) => String(n).padStart(w, "0");

export function daysInMonth(y: number, m: number): number {
  return new Date(Date.UTC(y, m, 0)).getUTCDate();
}

export function splitISO(s: string): Parts {
  const v = parseISO(s);
  return v ? { y: v.y, m: v.m, d: v.d } : { y: null, m: null, d: null };
}

/** Yıl aralığı: verilmeyen alt sınır bugünden 100 yıl önce, üst sınır 10 yıl sonra. */
export function yearRange(min: string | undefined, max: string | undefined, today: string): [number, number] {
  const ty = parseISO(today)?.y ?? new Date().getFullYear();
  const lo = (min && parseISO(min)?.y) || ty - 100;
  const hi = (max && parseISO(max)?.y) || ty + 10;
  return lo <= hi ? [lo, hi] : [hi, lo];
}

/** Seçilen parçalar tamsa geçerli, sınırlar içine çekilmiş ISO tarih; eksikse "". Gün ayın sonuna kırpılır. */
export function joinParts(p: Parts, min?: string, max?: string): string {
  if (p.y === null || p.m === null || p.d === null) return "";
  const d = Math.min(p.d, daysInMonth(p.y, p.m));
  let s = `${pad(p.y, 4)}-${pad(p.m)}-${pad(d)}`;
  if (min && parseISO(min) && s < min) s = min;
  if (max && parseISO(max) && s > max) s = max;
  return s;
}

/** Bu yıl/ay seçiliyken sınır dışında kalan ay mı? */
export function monthOut(y: number | null, m: number, min?: string, max?: string): boolean {
  if (y === null) return false;
  const ym = `${pad(y, 4)}-${pad(m)}`;
  return (!!min && ym < min.slice(0, 7)) || (!!max && ym > max.slice(0, 7));
}

/** Bu yıl/ay seçiliyken sınır dışında kalan gün mü? */
export function dayOut(y: number | null, m: number | null, d: number, min?: string, max?: string): boolean {
  if (y === null || m === null) return false;
  if (d > daysInMonth(y, m)) return true;
  const s = `${pad(y, 4)}-${pad(m)}-${pad(d)}`;
  return (!!min && s < min) || (!!max && s > max);
}
