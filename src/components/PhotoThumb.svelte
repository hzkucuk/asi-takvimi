<script lang="ts">
  import { api, type PhotoVariant } from "../lib/api";
  import { DATA_URL } from "../lib/photos.svelte";

  // Fotoğrafı Rust'tan base64 olarak okuyup data: adresiyle gösterir (CSP img-src data: izinli).
  interface Props { id: number; variant?: PhotoVariant; alt: string }
  let { id, variant = "sync", alt }: Props = $props();
  let src = $state("");
  $effect(() => {
    let live = true;
    src = "";
    api.photoData(id, variant).then((b) => { if (live) src = DATA_URL + b; }, () => {});
    return () => { live = false; };
  });
</script>

{#if src}<img {src} {alt} />{:else}<span class="ph" aria-hidden="true"></span>{/if}

<style>
  img, .ph { display: block; width: 100%; height: 100%; object-fit: cover; }
  .ph { background: var(--chip); }
</style>
