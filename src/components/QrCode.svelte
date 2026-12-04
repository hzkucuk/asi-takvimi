<script lang="ts">
  // Rust'ın ürettiği QR: `size` modül, `path` modül biriminde SVG yolu. Çevresine 4 modül sessiz bölge eklenir
  // (beyaz zemin üzerinde siyah: tarayıcıların güvenle okuması için iki temada da aynı).
  interface Props { size: number; path: string; label: string }
  let { size, path, label }: Props = $props();
  const box = $derived(size + 8);
</script>

<svg class="qr" viewBox="-4 -4 {box} {box}" role="img" aria-label={label} shape-rendering="crispEdges">
  <rect x="-4" y="-4" width={box} height={box} fill="#ffffff" />
  <path d={path} fill="#000000" />
</svg>

<style>
  .qr { display: block; width: min(80vw, 300px); height: auto; aspect-ratio: 1; border-radius: 14px; }
</style>
