// Tarih yardımcıları. Her yerde "YYYY-AA-GG" (yerel tarih). UTC kaydırması yapılmaz:
// `toISOString()` kullanılmaz; ISO metin yerel bileşenlerden üretilir.

const ISO_RE = /^(\d{4})-(\d{2})-(\d{2})$/;

function pad(n: number, w = 2): string {
  return String(n).padStart(w, "0");
}

/** Date -> yerel "YYYY-AA-GG". */
export function toISO(d: Date): string {
  return `${pad(d.getFullYear(), 4)}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

export function todayISO(now: Date = new Date()): string {
  return toISO(now);
}

interface Ymd { y: number; m: number; d: number }

/** Sıkı ayrıştırma: biçim ve takvim geçerliliği (31 Şubat gibi tarihler reddedilir). */
export function parseISO(s: string): Ymd | null {
  const m = ISO_RE.exec(s);
  if (!m) return null;
  const y = +m[1], mo = +m[2], d = +m[3];
  const t = new Date(Date.UTC(y, mo - 1, d));
  if (t.getUTCFullYear() !== y || t.getUTCMonth() !== mo - 1 || t.getUTCDate() !== d) return null;
  return { y, m: mo, d };
}

export function isValidISO(s: string): boolean {
  return parseISO(s) !== null;
}

function fromYmd(v: Ymd): string {
  return `${pad(v.y, 4)}-${pad(v.m)}-${pad(v.d)}`;
}

/** Yerel öğle saatinde Date (gösterim için; saat dilimi/DST kaymasına dayanıklı). */
export function toDate(s: string): Date {
  const v = parseISO(s);
  if (!v) return new Date(NaN);
  return new Date(v.y, v.m - 1, v.d, 12, 0, 0);
}

function dayNumber(s: string): number {
  const v = parseISO(s);
  if (!v) return NaN;
  return Math.floor(Date.UTC(v.y, v.m - 1, v.d) / 86_400_000);
}

/** b - a gün farkı (b sonra ise pozitif). */
export function diffDays(a: string, b: string): number {
  return dayNumber(b) - dayNumber(a);
}

export function addDays(s: string, n: number): string {
  const v = parseISO(s);
  if (!v) return s;
  const t = new Date(Date.UTC(v.y, v.m - 1, v.d + n));
  return fromYmd({ y: t.getUTCFullYear(), m: t.getUTCMonth() + 1, d: t.getUTCDate() });
}

function daysInMonth(y: number, m: number): number {
  return new Date(Date.UTC(y, m, 0)).getUTCDate();
}

/** Ay ekler; ayın günü hedef ayda yoksa ayın son gününe sıkıştırır. */
export function addMonths(s: string, n: number): string {
  const v = parseISO(s);
  if (!v) return s;
  const total = v.y * 12 + (v.m - 1) + n;
  const y = Math.floor(total / 12);
  const m = (total % 12) + 1;
  return fromYmd({ y, m, d: Math.min(v.d, daysInMonth(y, m)) });
}

/** Doğumdan bugüne tamamlanmış tam ay sayısı (negatif olmaz). */
function fullMonths(birth: string, today: string): number {
  const b = parseISO(birth), t = parseISO(today);
  if (!b || !t) return 0;
  let m = (t.y - b.y) * 12 + (t.m - b.m);
  if (addMonths(birth, m) > today) m -= 1;
  return Math.max(0, m);
}

export interface AgeParts { years: number; months: number; weeks: number; days: number; totalMonths: number; totalDays: number }

export function ageParts(birth: string, today: string): AgeParts {
  const totalDays = Math.max(0, diffDays(birth, today));
  const totalMonths = fullMonths(birth, today);
  const rest = Math.max(0, diffDays(addMonths(birth, totalMonths), today));
  return {
    years: Math.floor(totalMonths / 12),
    months: totalMonths % 12,
    weeks: Math.floor(rest / 7),
    days: rest % 7,
    totalMonths,
    totalDays,
  };
}

/** Kısa yaş metni: "5 günlük", "2 haftalık", "8 aylık", "4 yaş". */
export function ageText(birth: string, today: string): string {
  const a = ageParts(birth, today);
  if (a.totalMonths < 1) {
    if (a.totalDays < 1) return "Yeni doğdu";
    if (a.totalDays < 7) return `${a.totalDays} günlük`;
    return `${Math.floor(a.totalDays / 7)} haftalık`;
  }
  if (a.totalMonths < 24) return `${a.totalMonths} aylık`;
  return `${a.years} yaş`;
}

/** Ayrıntılı yaş: "8 aylık, 2 haftalık", "1 yaş, 3 aylık", "4 yaş". */
export function ageDetail(birth: string, today: string): string {
  const a = ageParts(birth, today);
  if (a.totalMonths < 1) return ageText(birth, today);
  const parts: string[] = [];
  if (a.years >= 1) {
    parts.push(`${a.years} yaş`);
    if (a.months > 0) parts.push(`${a.months} aylık`);
  } else {
    parts.push(`${a.months} aylık`);
    if (a.weeks > 0) parts.push(`${a.weeks} haftalık`);
  }
  return parts.join(", ");
}

const trUpper = (s: string) => s.toLocaleUpperCase("tr-TR");

const fmtLong = new Intl.DateTimeFormat("tr-TR", { day: "numeric", month: "long", year: "numeric" });
const fmtShort = new Intl.DateTimeFormat("tr-TR", { day: "numeric", month: "short", year: "numeric" });
const fmtDayMonth = new Intl.DateTimeFormat("tr-TR", { day: "numeric", month: "short" });
const fmtMonthShort = new Intl.DateTimeFormat("tr-TR", { month: "short" });
const fmtDayMonthLong = new Intl.DateTimeFormat("tr-TR", { day: "numeric", month: "long" });
const fmtWeekday = new Intl.DateTimeFormat("tr-TR", { weekday: "long" });
const fmtMonthYear = new Intl.DateTimeFormat("tr-TR", { month: "long", year: "numeric" });

/** "14 Mart 2026" */
export function formatLong(s: string): string {
  return fmtLong.format(toDate(s));
}
/** "14 Mar 2026" */
export function formatShort(s: string): string {
  return fmtShort.format(toDate(s));
}
/** "14 Ara" */
export function formatDayMonth(s: string): string {
  return fmtDayMonth.format(toDate(s));
}
/** Gün numarası ("14"). */
export function dayOf(s: string): string {
  return String(parseISO(s)?.d ?? "");
}
/** "ARA" */
export function monthTag(s: string): string {
  return trUpper(fmtMonthShort.format(toDate(s)).replace(".", ""));
}
/** "3 Aralık, Perşembe" */
export function formatToday(s: string): string {
  const d = toDate(s);
  return `${fmtDayMonthLong.format(d)}, ${fmtWeekday.format(d)}`;
}
/** "2026-09" -> "Eylül 2026" */
export function formatMonthYear(ym: string): string {
  const m = /^(\d{4})-(\d{2})$/.exec(ym);
  if (!m) return ym;
  return fmtMonthYear.format(new Date(+m[1], +m[2] - 1, 1, 12));
}

/** days_left değerinden kısa ifade: "3 gün gecikti", "Bugün", "Yarın", "11 gün sonra". */
export function relativeDays(n: number): string {
  if (n < 0) return `${-n} gün gecikti`;
  if (n === 0) return "Bugün";
  if (n === 1) return "Yarın";
  return `${n} gün sonra`;
}

/** Bir tarihten bu yana geçen gün için ifade ("42 gün önce", "Bugün", "Dün"). */
export function agoText(days: number): string {
  if (days <= 0) return "Bugün";
  if (days === 1) return "Dün";
  return `${days} gün önce`;
}

/** Türkçe-duyarlı küçük harf (arama için). */
export function trLower(s: string): string {
  return s.toLocaleLowerCase("tr-TR");
}

/** İlk harf, büyük (Türkçe İ/I kurallarıyla); boşsa "?". */
export function initialOf(name: string): string {
  const first = Array.from(name.trim())[0];
  return first ? trUpper(first) : "?";
}
