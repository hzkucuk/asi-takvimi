<script lang="ts">
  import BabyFace, { HAIRS } from "./BabyFace.svelte";
  import { profileSrc } from "../lib/photos.svelte";

  // Çocuk portresi: renk sırasına göre zemin ve saç; çizim süs, ad yanında yazılı.
  interface Props { name: string; color: number; size?: number; photo?: string; childId?: number }
  let { name, color, size = 40, photo: photoProp, childId }: Props = $props();
  const photo = $derived(photoProp ?? (childId !== undefined ? profileSrc(childId) : undefined));
  const uid = $props.id();
  const tone = $derived(((color % 4) + 4) % 4);
</script>

<svg class="av av{tone}" width={size} height={size} viewBox="0 0 200 200" aria-hidden="true">
  <circle class="bg" cx="100" cy="100" r="100" />
  {#if photo}
    <clipPath id="c{uid}"><circle cx="100" cy="100" r="100" /></clipPath>
    <image href={photo} x="0" y="0" width="200" height="200" preserveAspectRatio="xMidYMid slice" clip-path="url(#c{uid})" />
  {:else}
    <g transform="translate(22 18) scale(0.78)"><BabyFace hair={HAIRS[tone]} sw={size < 48 ? 9 : 7} /></g>
  {/if}
</svg>

<style>
  .av { flex-shrink: 0; display: block; }
  .av0 .bg { fill: var(--av0-bg); }
  .av1 .bg { fill: var(--av1-bg); }
  .av2 .bg { fill: var(--av2-bg); }
  .av3 .bg { fill: var(--av3-bg); }
</style>
