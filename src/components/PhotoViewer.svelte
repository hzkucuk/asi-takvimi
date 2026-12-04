<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { DATA_URL } from "../lib/photos.svelte";
  import { t } from "../lib/i18n.svelte";
  import Icon from "./Icon.svelte";

  // Tam ekran görüntüleyici. Yakınlaştırma: iki parmak (touch-action: pinch-zoom + sistem yakınlaştırması)
  // ya da düğme. Paylaşma yok: paylaşım için dosya yolu API'si bulunmuyor.
  interface Props { id: number; onclose: () => void; ondelete: () => void }
  let { id, onclose, ondelete }: Props = $props();
  let src = $state("");
  let zoomed = $state(false);
  let box = $state<HTMLDivElement>();

  $effect(() => {
    let live = true;
    api.photoData(id, "main").then((b) => { if (live) src = DATA_URL + b; }, () => {});
    return () => { live = false; };
  });
  onMount(() => {
    const opener = document.activeElement;
    box?.focus();
    return () => { if (opener instanceof HTMLElement) opener.focus(); };
  });
  function key(ev: KeyboardEvent) {
    if (ev.key === "Escape") { ev.preventDefault(); onclose(); }
  }
</script>

<div class="viewer" role="dialog" aria-modal="true" aria-label={t("photo.viewer")} tabindex="-1" bind:this={box} onkeydown={key}>
  <div class="bar">
    <button type="button" class="iconbtn" aria-label={t("common.close")} onclick={onclose}><Icon name="close" size={20} stroke={2.2} /></button>
    <span class="grow"></span>
    <button type="button" class="iconbtn" aria-label={zoomed ? t("photo.zoomOut") : t("photo.zoomIn")} aria-pressed={zoomed} onclick={() => (zoomed = !zoomed)}><Icon name="search" size={20} /></button>
    <button type="button" class="iconbtn" aria-label={t("photo.delete")} onclick={ondelete}><Icon name="trash" size={20} /></button>
  </div>
  <div class="stage" class:zoomed>
    {#if src}<img {src} alt={t("photo.viewer")} />{/if}
  </div>
  <p class="hint">{t("photo.zoomHint")}</p>
</div>

<style>
  .viewer { position: fixed; inset: 0; z-index: 60; background: #050b26; color: #ffffff; display: flex; flex-direction: column; outline: none; padding-top: env(safe-area-inset-top, 0px); padding-bottom: env(safe-area-inset-bottom, 0px); }
  .bar { display: flex; align-items: center; gap: 10px; padding: 10px calc(14px + env(safe-area-inset-right, 0px)) 10px calc(14px + env(safe-area-inset-left, 0px)); }
  .grow { flex: 1; }
  .stage { flex: 1; min-height: 0; overflow: auto; touch-action: pan-x pan-y pinch-zoom; display: flex; align-items: center; justify-content: center; }
  .stage img { max-width: 100%; max-height: 100%; object-fit: contain; display: block; }
  .stage.zoomed { display: block; }
  .stage.zoomed img { max-width: none; max-height: none; width: 250%; }
  .hint { color: #c4d6ff; text-align: center; padding: 8px 16px 12px; }
</style>
