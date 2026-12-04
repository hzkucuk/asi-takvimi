<script lang="ts">
  import type { CurvePoint } from "../lib/api";
  import { bandPath, linePath, monthWindow, sx, sy, yRange, type ChartGeom } from "../lib/growth";
  import { formatNumber, t } from "../lib/i18n.svelte";

  // WHO persentil bantları (P3-P97) + çocuğun ölçümleri. Elle çizilmiş SVG; x ekseni (ay) sayısaldır, RTL'de de soldan sağa.
  interface Pt { month: number; value: number; outside: boolean }
  interface Props { curve: CurvePoint[]; points: Pt[]; ageMonths: number; label: string }
  let { curve, points, ageMonths, label }: Props = $props();

  const W = 340, H = 220;
  const win = $derived(monthWindow(ageMonths, points.map((p) => p.month)));
  const yr = $derived(yRange(curve, win[0], win[1], points.map((p) => p.value)));
  const g = $derived<ChartGeom>({ w: W, h: H, padL: 34, padR: 10, padT: 10, padB: 28, xMin: win[0], xMax: win[1], yMin: yr[0], yMax: yr[1] });
  const xTicks = $derived.by(() => {
    const span = win[1] - win[0];
    const step = span <= 12 ? 3 : span <= 24 ? 6 : 12;
    const out: number[] = [];
    for (let m = Math.ceil(win[0] / step) * step; m <= win[1]; m += step) out.push(m);
    return out;
  });
  const yTicks = $derived.by(() => {
    const span = yr[1] - yr[0];
    const step = span <= 6 ? 1 : span <= 14 ? 2 : span <= 30 ? 5 : 10;
    const out: number[] = [];
    for (let v = Math.ceil(yr[0] / step) * step; v <= yr[1]; v += step) out.push(v);
    return out;
  });
  const own = $derived(points.filter((p) => p.month >= win[0] && p.month <= win[1]).sort((a, b) => a.month - b.month));
  const trail = $derived(own.length > 1 ? "M" + own.map((p) => `${sx(g, p.month).toFixed(1)} ${sy(g, p.value).toFixed(1)}`).join("L") : "");
</script>

<svg class="chart" viewBox="0 0 {W} {H}" role="img" aria-label={label}>
  {#each yTicks as v (v)}
    <line class="grid" x1={g.padL} x2={W - g.padR} y1={sy(g, v)} y2={sy(g, v)} />
    <text class="tick" x={g.padL - 5} y={sy(g, v) + 4} text-anchor="end">{formatNumber(v)}</text>
  {/each}
  {#each xTicks as m (m)}
    <text class="tick" x={sx(g, m)} y={H - 12} text-anchor="middle">{formatNumber(m)}</text>
  {/each}
  <text class="tick axis" x={(g.padL + W - g.padR) / 2} y={H - 1} text-anchor="middle">{t("growth.axisX")}</text>
  <path class="band outer" d={bandPath(g, curve, "p97", "p3")} />
  <path class="band inner" d={bandPath(g, curve, "p85", "p15")} />
  <path class="edge" d={linePath(g, curve, "p3")} />
  <path class="edge" d={linePath(g, curve, "p97")} />
  <path class="mid" d={linePath(g, curve, "p50")} />
  {#if trail}<path class="trail" d={trail} />{/if}
  {#each own as p (p.month + ":" + p.value)}
    {#if p.outside}
      <rect class="pt out" x={sx(g, p.month) - 5} y={sy(g, p.value) - 5} width="10" height="10" rx="2" />
    {:else}
      <circle class="pt" cx={sx(g, p.month)} cy={sy(g, p.value)} r="5" />
    {/if}
  {/each}
</svg>

<style>
  .chart { width: 100%; height: auto; display: block; direction: ltr; }
  .grid { stroke: var(--line-soft); stroke-width: 1; }
  .tick { fill: var(--text-2); font-size: 11px; font-family: var(--font-body); }
  .axis { font-size: 11px; }
  .band.outer { fill: var(--primary-soft); opacity: 0.55; }
  .band.inner { fill: var(--primary-soft); opacity: 0.95; }
  .edge { fill: none; stroke: var(--ring); stroke-width: 1; stroke-dasharray: 3 3; }
  .mid { fill: none; stroke: var(--primary); stroke-width: 1.5; opacity: 0.8; }
  .trail { fill: none; stroke: var(--text); stroke-width: 1.5; opacity: 0.55; }
  .pt { fill: var(--text); stroke: var(--card); stroke-width: 2; }
  .pt.out { fill: var(--warn); stroke: var(--card); }
</style>
