<script lang="ts">
  import { family } from "../lib/family.svelte";
  import { onMount } from "svelte";
  import { api, type Photo } from "../lib/api";
  import { errorText, t } from "../lib/i18n.svelte";
  import { NativeUnavailableError } from "../lib/native";
  import { acquirePages, importPages } from "../lib/photos.svelte";
  import { showToast } from "../lib/toast.svelte";
  import Icon from "./Icon.svelte";
  import Hint from "./Hint.svelte";
  import Modal from "./Modal.svelte";
  import PhotoThumb from "./PhotoThumb.svelte";
  import PhotoViewer from "./PhotoViewer.svelte";

  interface Props { childId: number }
  let { childId }: Props = $props();

  let photos = $state<Photo[]>([]);
  let busy = $state(false);
  let viewing = $state<Photo | null>(null);
  let confirmDel = $state(false);

  async function load() {
    try {
      photos = (await api.photoList(childId)).filter((p) => p.kind === "kart").sort((a, b) => a.sort_order - b.sort_order || a.id - b.id);
    } catch (e) {
      showToast(errorText(e), "error");
    }
  }
  onMount(() => void load());

  async function add(mode: "scan" | "pick") {
    if (busy) return;
    busy = true;
    try {
      const pages = await acquirePages(mode);
      if (pages.length === 0) return;
      const added = await importPages(pages, childId, "kart", null);
      await load();
      showToast(t("photo.added", { count: added.length }));
    } catch (e) {
      showToast(e instanceof NativeUnavailableError ? t("photo.unavailable") : errorText(e), "error");
      await load();
    } finally {
      busy = false;
    }
  }

  async function remove() {
    if (!viewing || busy) return;
    busy = true;
    try {
      await api.photoDelete(viewing.id);
      confirmDel = false;
      viewing = null;
      await load();
      showToast(t("photo.deleted"));
    } catch (e) {
      confirmDel = false;
      showToast(errorText(e), "error");
    } finally {
      busy = false;
    }
  }
</script>

<section class="panel" aria-labelledby="pa-t">
  <h2 id="pa-t">{t("detail.tab.card")}</h2>
  <p class="hint">{t("photo.privacy")}</p>
  <div class="btns">
    <button type="button" class="btn small" disabled={busy} onclick={() => add("scan")}><Icon name="file" size={18} />{t("photo.scan")}</button>
    <button type="button" class="btn small outline" disabled={busy} onclick={() => add("pick")}><Icon name="plus" size={18} stroke={2.2} />{t("photo.gallery")}</button>
  </div>
  {#if photos.length === 0}
    <p class="hint">{t("photo.empty")}</p>
  {:else}
    <ul class="grid">
      {#each photos as p, i (p.id)}
        <li>
          <button type="button" class="th" aria-label={t("photo.open", { n: i + 1 })} onclick={() => (viewing = p)}>
            <PhotoThumb id={p.id} alt={t("photo.open", { n: i + 1 })} />
          </button>
        </li>
      {/each}
    </ul>
  {/if}
  <Hint id="hint.photoAlbum" />
</section>

{#if viewing}
  <PhotoViewer id={viewing.id} onclose={() => (viewing = null)} ondelete={() => (confirmDel = true)} />
{/if}

<Modal open={confirmDel} title={t("photo.delTitle")} onclose={() => (confirmDel = false)}>
  <p class="mtext">{t("photo.delText")}{#if family.status?.in_family}{" "}{t("family.deleteNote")}{/if}</p>
  <div class="mbtns">
    <button type="button" class="btn outline" onclick={() => (confirmDel = false)}>{t("common.cancel")}</button>
    <button type="button" class="btn danger solid" disabled={busy} onclick={remove}>{t("common.delete")}</button>
  </div>
</Modal>

<style>
  .panel { display: flex; flex-direction: column; gap: 12px; }
  h2 { font-size: 18px; font-weight: 700; }
  .btns { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
  .btns .btn { padding: 0 8px; }
  .grid { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; }
  .th { width: 100%; aspect-ratio: 3 / 4; padding: 0; border: 1px solid var(--line); border-radius: 14px; overflow: hidden; background: var(--card); min-height: 44px; }
  .mtext { font-size: 15px; line-height: 1.5; color: var(--text-2); margin-bottom: 18px; }
  .mbtns { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
  .mbtns .btn { height: 50px; font-size: 15px; }
  .solid { background: var(--danger-solid); color: var(--on-danger); border-color: transparent; }
</style>
