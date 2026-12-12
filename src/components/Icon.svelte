<script lang="ts" module>
  type Shape =
    | { t: "p"; d: string }
    | { t: "c"; cx: number; cy: number; r: number }
    | { t: "r"; x: number; y: number; w: number; h: number; rx: number };

  const p = (d: string): Shape => ({ t: "p", d });
  const c = (cx: number, cy: number, r: number): Shape => ({ t: "c", cx, cy, r });
  const r = (x: number, y: number, w: number, h: number, rx: number): Shape => ({ t: "r", x, y, w, h, rx });

  // Tasarımdaki satır içi SVG'ler (stroke tabanlı).
  const ICONS = {
    shield: [p("M12 3l7 3v5c0 4.5-3 8-7 10-4-2-7-5.5-7-10V6l7-3z")],
    shieldCheck: [p("M12 3l7 3v5c0 4.5-3 8-7 10-4-2-7-5.5-7-10V6l7-3z"), p("M9 12l2 2 4-4")],
    back: [p("M15 18l-6-6 6-6")],
    chevron: [p("M9 18l6-6-6-6")],
    bell: [p("M6 8a6 6 0 1 1 12 0c0 7 3 9 3 9H3s3-2 3-9"), p("M10.3 21a1.94 1.94 0 0 0 3.4 0")],
    clock: [c(12, 12, 9), p("M12 7v5l3 2")],
    calendar: [r(3, 4, 18, 18, 2), p("M16 2v4M8 2v4M3 10h18")],
    calendarCheck: [r(3, 4, 18, 18, 2), p("M16 2v4M8 2v4M3 10h18"), p("M9 16l2 2 4-4")],
    home: [p("M3 10.5L12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z")],
    users: [c(9, 8, 3.5), p("M2.5 20c.8-3.5 3.4-5.5 6.5-5.5s5.7 2 6.5 5.5"), c(17.5, 9.5, 2.5), p("M17 14.6c2.3.3 3.9 2 4.5 4.9")],
    book: [p("M4 19.5V5a2 2 0 0 1 2-2h14v16H6.5A2.5 2.5 0 0 0 4 21.5"), p("M9 8h7M9 12h5")],
    settings: [
      c(12, 12, 3),
      p("M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z"),
    ],
    pencil: [p("M12 20h9"), p("M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z")],
    check: [p("M20 6L9 17l-5-5")],
    download: [p("M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"), p("M7 10l5 5 5-5"), p("M12 15V3")],
    info: [c(12, 12, 9), p("M12 8v5"), p("M12 16h.01")],
    phone: [r(5, 2, 14, 20, 3), r(9, 9, 6, 5, 1), p("M10 9V7.5a2 2 0 0 1 4 0V9"), p("M11 18h2")],
    warning: [p("M10.3 3.9L1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0z"), p("M12 9v4M12 17h.01")],
    search: [c(11, 11, 7), p("M20 20l-3.5-3.5")],
    plus: [p("M12 5v14M5 12h14")],
    close: [p("M18 6L6 18M6 6l12 12")],
    trash: [p("M3 6h18"), p("M8 6V4a1 1 0 0 1 1-1h6a1 1 0 0 1 1 1v2"), p("M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"), p("M10 11v6M14 11v6")],
    file: [p("M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"), p("M14 2v6h6M8 13h8M8 17h5")],
    call: [p("M22 16.9v3a2 2 0 0 1-2.2 2 19.8 19.8 0 0 1-8.6-3.1 19.5 19.5 0 0 1-6-6A19.8 19.8 0 0 1 2.1 4.2 2 2 0 0 1 4.1 2h3a2 2 0 0 1 2 1.7c.1 1 .4 1.9.7 2.8a2 2 0 0 1-.5 2.1L8.1 9.9a16 16 0 0 0 6 6l1.3-1.3a2 2 0 0 1 2.1-.4c.9.3 1.8.6 2.8.7a2 2 0 0 1 1.7 2z")],
    message: [p("M21 11.5a8.4 8.4 0 0 1-9 8.4 8.5 8.5 0 0 1-3.8-.9L3 21l1.9-5.2a8.4 8.4 0 0 1-1.4-4.3A8.5 8.5 0 0 1 12 3a8.4 8.4 0 0 1 9 8.5z")],
    mail: [r(3, 5, 18, 14, 2), p("M3 7l9 6 9-6")],
    share: [c(18, 5, 3), c(6, 12, 3), c(18, 19, 3), p("M8.6 13.5l6.8 4M15.4 6.5l-6.8 4")],
    copy: [r(9, 9, 13, 13, 2), p("M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1")],
    user: [c(12, 8, 4), p("M4 21c.8-4 4-6 8-6s7.2 2 8 6")],
  } satisfies Record<string, Shape[]>;

  /** Yöne bağlı simgeler: sağdan sola dilde yatay aynalanır (.rtl-flip, app.css). */
  const DIRECTIONAL = new Set<string>(["back", "chevron"]);
  export type IconName = keyof typeof ICONS;
  export { ICONS };
</script>

<script lang="ts">
  interface Props { name: IconName; size?: number; stroke?: number }
  let { name, size = 22, stroke = 2 }: Props = $props();
  const shapes = $derived(ICONS[name]);
</script>

<svg
  class:rtl-flip={DIRECTIONAL.has(name)}
  width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor"
  stroke-width={stroke} stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false"
  style="flex-shrink: 0"
>
  {#each shapes as s}
    {#if s.t === "p"}<path d={s.d} />
    {:else if s.t === "c"}<circle cx={s.cx} cy={s.cy} r={s.r} />
    {:else}<rect x={s.x} y={s.y} width={s.w} height={s.h} rx={s.rx} />{/if}
  {/each}
</svg>
