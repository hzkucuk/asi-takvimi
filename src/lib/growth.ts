// Büyüme takibi yardımcıları (saf işlevler): ondalık ayrıştırma, birim çevirme, grafik geometrisi.
import type { CurvePoint, GrowthCurves, MeasureResult } from "./api";

export type Measure = "weight" | "length" | "head";

/** "3,5" ya da "3.5" -> 3.5. Geçersiz/boşsa null. Bilimsel gösterim, işaret ve binlik ayırıcı kabul edilmez. */
export function parseDecimal(s: string): number | null {
  // Arapça-Hint (٠-٩) ve Farsça (۰-۹) rakamlar ile Arapça ondalık ayırıcı (٫) Latin karşılığına çevrilir.
  const v = s
    .trim()
    .replace(/\s+/g, "")
    .replace(/[\u0660-\u0669]/g, (d) => String(d.charCodeAt(0) - 0x0660))
    .replace(/[\u06F0-\u06F9]/g, (d) => String(d.charCodeAt(0) - 0x06f0))
    .replace(/\u066B/g, ".");
  if (!/^\d{1,5}([.,]\d{1,3})?$/.test(v)) return null;
  const n = Number(v.replace(",", "."));
  return Number.isFinite(n) ? n : null;
}
export const kgToG = (kg: number): number => Math.round(kg * 1000);
export const cmToMm = (cm: number): number => Math.round(cm * 10);
export const gToKg = (g: number): number => g / 1000;
export const mmToCm = (mm: number): number => mm / 10;

/** Alan değeri metni: kg/cm, bir ondalık, nokta ile (girdi alanı için). */
export function toField(n: number | null): string {
  return n === null ? "" : (Math.round(n * 10) / 10).toString();
}

export type PctClass = "low" | "in" | "high";
/** P3'ün altı ya da P97'nin üstü referans aralığı dışıdır. */
export function pctClass(p: number): PctClass {
  return p < 3 ? "low" : p > 97 ? "high" : "in";
}
export function pctOutside(r: MeasureResult | null | undefined): boolean {
  return !!r && pctClass(r.percentile) !== "in";
}

export interface Pt { x: number; y: number }
export interface ChartGeom {
  w: number; h: number; padL: number; padR: number; padT: number; padB: number;
  xMin: number; xMax: number; yMin: number; yMax: number;
}
/** Çocuğun yaşına göre görünür ay aralığı (0-60): en az 12 ay, bir miktar pay bırakır. */
export function monthWindow(ageMonths: number, pointMonths: number[]): [number, number] {
  const last = Math.max(ageMonths, ...pointMonths, 0);
  const hi = Math.min(60, Math.max(12, Math.ceil((last + 2) / 6) * 6));
  const first = Math.min(ageMonths, ...pointMonths);
  const lo = hi <= 12 ? 0 : Math.max(0, Math.floor((Math.min(first, last) - 6) / 6) * 6);
  return [lo, hi];
}
export function yRange(curve: CurvePoint[], lo: number, hi: number, vals: number[]): [number, number] {
  const c = curve.filter((p) => p.month >= lo && p.month <= hi);
  const all = [...c.map((p) => p.p3), ...c.map((p) => p.p97), ...vals];
  if (all.length === 0) return [0, 1];
  const mn = Math.min(...all), mx = Math.max(...all);
  const pad = (mx - mn) * 0.06 || 1;
  return [Math.floor(mn - pad), Math.ceil(mx + pad)];
}
export function sx(g: ChartGeom, m: number): number {
  return g.padL + ((m - g.xMin) / (g.xMax - g.xMin || 1)) * (g.w - g.padL - g.padR);
}
export function sy(g: ChartGeom, v: number): number {
  return g.padT + (1 - (v - g.yMin) / (g.yMax - g.yMin || 1)) * (g.h - g.padT - g.padB);
}
/** İki eğri arasındaki bant (üst eğri ileri, alt eğri geri). */
export function bandPath(g: ChartGeom, c: CurvePoint[], up: keyof CurvePoint, down: keyof CurvePoint): string {
  const pts = c.filter((p) => p.month >= g.xMin && p.month <= g.xMax);
  if (pts.length < 2) return "";
  const f = (m: number, v: number) => `${sx(g, m).toFixed(1)} ${sy(g, v).toFixed(1)}`;
  return "M" + pts.map((p) => f(p.month, p[up])).join("L") + "L" + [...pts].reverse().map((p) => f(p.month, p[down])).join("L") + "Z";
}
export function linePath(g: ChartGeom, c: CurvePoint[], k: keyof CurvePoint): string {
  const pts = c.filter((p) => p.month >= g.xMin && p.month <= g.xMax);
  return pts.length < 2 ? "" : "M" + pts.map((p) => `${sx(g, p.month).toFixed(1)} ${sy(g, p[k]).toFixed(1)}`).join("L");
}
export function curveOf(c: GrowthCurves, m: Measure): CurvePoint[] {
  return c[m];
}
