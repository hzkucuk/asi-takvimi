<script lang="ts" module>
  export type Seg = "done" | "next" | "late" | "plan";
</script>

<script lang="ts">
  import BabyFace, { HAIRS } from "./BabyFace.svelte";
  import { profileSrc } from "../lib/photos.svelte";

  // Nazar boncuğu; gözbebeğinde bebek. `segs` verilirse çevresinde aşı dönemi halkası çizilir:
  // her dönem bir dilim (yapıldı: beyaz yay, sıradaki: pirinç boncuk dizisi, geciken: mercan, plan: ince yarı saydam).
  interface Props { size?: number; tone?: number; segs?: Seg[]; pin?: boolean; eyes?: "open" | "closed"; label?: string; photo?: string; childId?: number }
  let { size = 300, tone = 0, segs = [], pin = false, eyes = "open", label, photo: photoProp, childId }: Props = $props();
  // Profil fotoğrafı (data URL) varsa gözbebeğinde bebek çizimi yerine kırpılmış fotoğraf; yoksa çizim.
  const photo = $derived(photoProp ?? (childId !== undefined ? profileSrc(childId) : undefined));

  const uid = $props.id();
  const ring = $derived(segs.length > 0);
  const H = $derived(pin ? 350 : 300);
  const cx = 150;
  const cy = $derived(pin ? 200 : 150);
  const R = $derived(ring ? 108 : 140);
  const hair = $derived(HAIRS[((tone % 4) + 4) % 4]);

  function arc(r: number, a0: number, a1: number): string {
    const p = (a: number) => {
      const t = ((a - 90) * Math.PI) / 180;
      return `${(cx + r * Math.cos(t)).toFixed(1)} ${(cy + r * Math.sin(t)).toFixed(1)}`;
    };
    return `M${p(a0)}A${r} ${r} 0 ${a1 - a0 > 180 ? 1 : 0} 1 ${p(a1)}`;
  }
  const arcs = $derived.by(() => {
    const n = segs.length;
    if (!n) return [];
    const step = 360 / n, gap = n > 1 ? Math.min(3, step / 6) : 0;
    return segs.map((s, i) => {
      const a0 = n === 1 ? 0 : i * step + gap, a1 = n === 1 ? 359.9 : (i + 1) * step - gap;
      // Sıradaki dönem: yay yerine dizili pirinç boncuklar (en az 3).
      const beads: [number, number][] = [];
      if (s === "next") {
        const m = Math.max(3, Math.round(((a1 - a0) * Math.PI * 136) / 180 / 18));
        for (let j = 0; j < m; j++) {
          const t = (((a0 + ((a1 - a0) * (j + 0.5)) / m) - 90) * Math.PI) / 180;
          beads.push([cx + 136 * Math.cos(t), cy + 136 * Math.sin(t)]);
        }
      }
      return { s, d: arc(136, a0, a1), beads };
    });
  });
  // Yüz: 200 birimlik çizim, baş yarıçapı 62 → gözbebeği halkasının içine sığacak ölçek.
  const k = $derived((R * 0.42) / 62);
</script>

<svg
  class="nz" width={size} height={(size * H) / 300} viewBox="0 0 300 {H}"
  role={label ? "img" : undefined} aria-label={label} aria-hidden={label ? undefined : "true"}
>
  <defs>
    <radialGradient id="g{uid}" cx="0.35" cy="0.3" r="0.8">
      <stop offset="0" class="s0" /><stop offset="0.6" class="s1" /><stop offset="1" class="s2" />
    </radialGradient>
    <clipPath id="c{uid}"><circle cx={cx} cy={cy} r={R * 0.6} /></clipPath>
  </defs>
  {#each arcs as a, i (i)}
    {#if a.s === "next"}
      {#each a.beads as [bx, by], j (j)}<circle class="bead" cx={bx} cy={by} r="7.5" />{/each}
    {:else}
      <path class="seg {a.s}" d={a.d} />
    {/if}
  {/each}
  <circle cx={cx} cy={cy} r={R} fill="url(#g{uid})" class="rim" stroke-width={R * 0.025} />
  <circle class="gl" cx={cx - R * 0.28} cy={cy - R * 0.34} r={R * 0.5} />
  <circle class="wh" cx={cx} cy={cy} r={R * 0.74} />
  <circle class="sk" cx={cx} cy={cy} r={R * 0.6} />
  {#if photo}
    <image href={photo} x={cx - R * 0.6} y={cy - R * 0.6} width={R * 1.2} height={R * 1.2} preserveAspectRatio="xMidYMid slice" clip-path="url(#c{uid})" />
  {:else}
    <g transform="translate({cx - 100 * k} {cy + R * 0.03 - 108 * k}) scale({k})"><BabyFace {hair} {eyes} /></g>
  {/if}
  <path class="shine" stroke-width={R * 0.07} d="M{cx - R * 0.55} {cy - R * 0.62}q{R * 0.2} {-R * 0.18} {R * 0.42} {-R * 0.2}" />
  {#if pin}
    <!-- Askı: boncuğun deliğinden geçen pirinç halka (kapak yok; süs topu çağrışımı olmasın). -->
    <circle class="loop" stroke-width={R * 0.05} cx={cx} cy={cy - R - R * 0.06} r={R * 0.11} />
  {/if}
</svg>

<style>
  .nz { display: block; overflow: visible; }
  .s0 { stop-color: var(--cob-hi); }
  .s1 { stop-color: var(--cob); }
  .s2 { stop-color: var(--cob-lo); }
  .gl { fill: #ffffff; opacity: 0.1; }
  .wh { fill: #ffffff; }
  .sk { fill: var(--sky); }
  .shine { fill: none; stroke: #ffffff; stroke-linecap: round; opacity: 0.8; }
  .rim { stroke: var(--rim); }
  .loop { fill: none; stroke: var(--brass); }
  .seg { fill: none; stroke-linecap: round; }
  .done { stroke: #ffffff; stroke-width: 12; }
  .bead { fill: var(--brass); stroke: var(--deep); stroke-width: 1.5; }
  .late { stroke: var(--coral); stroke-width: 12; }
  .plan { stroke: rgba(255, 255, 255, 0.5); stroke-width: 6; }
</style>
