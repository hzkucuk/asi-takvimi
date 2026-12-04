// Ana ekran widget'ı için veri: gecikenler önce, ardından yaklaşanlar; en çok 6 kayıt.
import type { Summary } from "./api";
import { vaccineShortName } from "./catalog-i18n";
import { doseLabel } from "./catalog-i18n";
import { i18n, t } from "./i18n.svelte";
import type { WidgetData, WidgetItem } from "./native";

/** Çocuk rengi (0..15) -> "#RRGGBB"; dört portre tonuna göre döner (açık zeminde okunur doygun tonlar). */
const TONES = ["#1745C8", "#D4552E", "#B07A0A", "#6A4BD0"];
export function childHex(color: number): string {
  return TONES[((color % 4) + 4) % 4];
}

export const WIDGET_MAX = 6;

export function buildWidgetData(summary: Summary, now: Date = new Date(), hidden = false): WidgetData {
  const mk = (d: Summary["overdue"][number], state: "late" | "next"): WidgetItem => ({
    childName: hidden ? "" : d.child_name,
    color: childHex(d.child_color),
    vaccineShort: d.is_custom ? d.vaccine_name : vaccineShortName(d.vaccine_code, d.vaccine_name),
    doseLabel: doseLabel(d.dose_label),
    dueDate: d.due_date,
    daysLeft: d.days_left,
    state,
  });
  const items = [
    ...summary.overdue.map((d) => mk(d, "late")),
    ...summary.upcoming.map((d) => mk(d, "next")),
  ].slice(0, WIDGET_MAX);
  return {
    updated: now.toISOString(),
    lang: i18n.lang,
    title: t("app.name"),
    emptyText: t("widget.empty"),
    lateText: t("widget.late"),
    nextText: t("widget.next"),
    todayText: t("widget.today"),
    tomorrowText: t("widget.tomorrow"),
    inDaysText: t("widget.inDays"),
    lateDaysText: t("widget.lateDays"),
    hidden,
    items,
  };
}
