// Aşı kartı (PDF) için kendi içinde tam bir HTML üretir. Bu HTML ayrı bir yerel web görünümünde çizilir,
// bu yüzden satır içi CSS burada serbesttir (uygulamanın CSP'si geçerli değildir). Kullanıcıdan gelen
// BÜTÜN metinler escapeHtml'den geçer.
import type { Catalog, Child, Dose } from "./api";
import { countryName, countryOf, doseLabel, doseVaccineName, sourceSummary } from "./catalog-i18n";
import { formatLong, formatShort } from "./date";
import { i18n, stripBidi, t } from "./i18n.svelte";

export function escapeHtml(s: string): string {
  return s.replace(/[&<>"'`]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;", "`": "&#96;" })[c] as string);
}

export interface CardModel {
  lang: string;
  rtl: boolean;
  title: string;
  childName: string;
  birthLabel: string;
  birthText: string;
  headers: string[];
  rows: string[][];
  customTitle: string;
  customRows: string[][];
  generated: string;
  source: string;
  disclaimer: string;
}

function table(headers: string[], rows: string[][]): string {
  const th = headers.map((h) => `<th>${escapeHtml(h)}</th>`).join("");
  const tr = rows.map((r) => `<tr>${r.map((c) => `<td>${escapeHtml(c)}</td>`).join("")}</tr>`).join("");
  return `<table><thead><tr>${th}</tr></thead><tbody>${tr}</tbody></table>`;
}

export function buildCardHtml(m: CardModel): string {
  const lang = /^[a-z]{2,3}$/.test(m.lang) ? m.lang : "tr";
  const dir = m.rtl ? "rtl" : "ltr";
  const custom = m.customRows.length ? `<h2>${escapeHtml(m.customTitle)}</h2>${table(m.headers, m.customRows)}` : "";
  return `<!doctype html>
<html lang="${lang}" dir="${dir}"><head><meta charset="utf-8"><title>${escapeHtml(m.title)}</title>
<style>
@page { size: A4; margin: 16mm; }
* { box-sizing: border-box; }
body { margin: 0; color: #000; background: #fff; font: 11pt/1.45 -apple-system, "Segoe UI", Roboto, "Noto Sans", "Noto Naskh Arabic", Arial, sans-serif; }
h1 { color: #1745c8; font-size: 22pt; margin: 0 0 6px; }
h2 { color: #1745c8; font-size: 13pt; margin: 18px 0 6px; }
.meta { margin: 0 0 10px; font-size: 12pt; }
table { width: 100%; border-collapse: collapse; font-size: 9.5pt; page-break-inside: auto; }
tr { page-break-inside: avoid; }
th { background: #dce8ff; color: #0b1e66; text-align: start; }
th, td { border: 1px solid #9fb0e0; padding: 4px 6px; vertical-align: top; overflow-wrap: anywhere; }
.foot { margin-top: 18px; font-size: 9pt; color: #222; }
.disc { margin-top: 8px; font-size: 9.5pt; font-weight: 600; }
</style></head><body>
<h1>${escapeHtml(m.title)}</h1>
<p class="meta"><b>${escapeHtml(m.childName)}</b><br>${escapeHtml(m.birthLabel)}: ${escapeHtml(m.birthText)}</p>
${table(m.headers, m.rows)}
${custom}
<p class="foot">${escapeHtml(m.generated)}<br>${escapeHtml(m.source)}</p>
<p class="disc">${escapeHtml(m.disclaimer)}</p>
</body></html>`;
}

/** Çocuk ve dozlardan, geçerli dildeki metinlerle model kurar. */
export function buildCardModel(child: Child, doses: Dose[], catalog: Catalog | null, today: string): CardModel {
  const dash = "–";
  const row = (d: Dose): string[] => [
    stripBidi(doseVaccineName(d)),
    stripBidi(doseLabel(d.dose_label)),
    formatShort(d.due_date),
    d.status === "done" && d.done_date ? formatShort(d.done_date) : dash,
    d.place ?? dash,
    d.lot_no ?? dash,
  ];
  const sorted = [...doses].sort((a, b) => a.due_date.localeCompare(b.due_date) || a.id - b.id);
  return {
    lang: i18n.lang,
    rtl: i18n.lang === "ar",
    title: t("kart.title"),
    childName: child.name,
    birthLabel: t("kart.birth"),
    birthText: formatLong(child.birth_date),
    headers: [t("kart.col.vaccine"), t("kart.col.dose"), t("kart.col.planned"), t("kart.col.done"), t("kart.col.place"), t("kart.col.lot")].map(stripBidi),
    rows: sorted.filter((d) => !d.is_custom).map(row),
    customTitle: t("kart.custom"),
    customRows: sorted.filter((d) => d.is_custom).map(row),
    generated: stripBidi(t("kart.generated", { date: formatLong(today) })),
    source: stripBidi(
      (child.country ?? "TR") === "TR"
        ? t("kart.source", { source: sourceSummary(catalog) })
        : t("kart.source", { source: `${countryName(countryOf(catalog, child.country))} (${countryOf(catalog, child.country)?.surum ?? ""})` }),
    ),
    disclaimer: stripBidi(t("kart.disclaimer")),
  };
}

/** Dosya adı için ASCII "slug"; Latin harf kalmazsa "cocuk". */
export function slugify(name: string): string {
  const map: Record<string, string> = { ç: "c", ğ: "g", ı: "i", ö: "o", ş: "s", ü: "u" };
  const s = name.toLowerCase().replace(/[çğıöşü]/g, (c) => map[c]).normalize("NFD").replace(/[̀-ͯ]/g, "")
    .replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "").slice(0, 30);
  return s || "cocuk";
}
