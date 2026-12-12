<script lang="ts">
  import { onMount } from "svelte";
  import { api, type Photo } from "../lib/api";
  import { errorText, t } from "../lib/i18n.svelte";
  import { NativeUnavailableError } from "../lib/native";
  import { acquirePages, importPages } from "../lib/photos.svelte";
  import { showToast } from "../lib/toast.svelte";
  import { family } from "../lib/family.svelte";
  import Icon from "./Icon.svelte";
  import Modal from "./Modal.svelte";
  import PhotoThumb from "./PhotoThumb.svelte";
  import PhotoViewer from "./PhotoViewer.svelte";
  import ReactionForm from "./ReactionForm.svelte";

  // Yapıldı olarak işaretli bir doz için isteğe bağlı ekler: aşı sonrası takip ve etiket fotoğrafı.
  interface Props { childId: number; doseId: number }
  let { childId, doseId }: Props = $props();

  let formOpen = $state(false);
  let savedNote = $state(false);
  let labels = $state<Photo[]>([]);
  let busy = $state(false);
  // Etiket fotoğrafı büyütülüp okunur (seri no) ve yanlış eklendiyse silinir.
  let viewing = $state<Photo | null>(null);
  let confirmDel = $state(false);

  async function load() {
    try {
      labels = (await api.photoList(childId)).filter((p) => p.kind === "etiket" && p.dose_id === doseId);
    } catch { /* sessiz: ek özellik */ }
  }
  onMount(() => void load());

  async function addLabel() {
    if (busy) return;
    busy = true;
    try {
      const pages = await acquirePages("pick");
      if (pages.length === 0) return;
      await importPages(pages, childId, "etiket", doseId);
      await load();
    } catch (e) {
      showToast(e instanceof NativeUnavailableError ? t("photo.unavailable") : errorText(e), "error");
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

<div class="extras">
  {#if formOpen}
    <ReactionForm {childId} {doseId} onsaved={() => { formOpen = false; savedNote = true; showToast(t("after.saved")); }} oncancel={() => (formOpen = false)} />
  {:else}
    <button type="button" class="btn small outline" onclick={() => { formOpen = true; savedNote = false; }}>
      <Icon name="plus" size={18} stroke={2.2} />{savedNote ? t("after.saved") : t("after.add")}
    </button>
  {/if}

  <div class="lab">
    <button type="button" class="btn small outline" disabled={busy} onclick={addLabel}><Icon name="plus" size={18} stroke={2.2} />{t("photo.label.add")}</button>
    {#if labels.length}
      <ul class="thumbs">
        {#each labels as p (p.id)}
          <li><button type="button" class="th" aria-label={t("photo.label.alt")} onclick={() => (viewing = p)}><PhotoThumb id={p.id} alt={t("photo.label.alt")} /></button></li>
        {/each}
      </ul>
    {/if}
    <p class="hint">{t("photo.label.hint")}</p>
  </div>
</div>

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
  .th { display: block; width: 100%; height: 100%; padding: 0; border: 0; background: none; }
  .mtext { font-size: 15px; line-height: 1.5; color: var(--text-2); margin-bottom: 18px; }
  .mbtns { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
  .mbtns .btn { height: 50px; font-size: 15px; }
  .solid { background: var(--danger-solid); color: var(--on-danger); border-color: transparent; }
  .extras { display: flex; flex-direction: column; gap: 12px; }
  .lab { display: flex; flex-direction: column; gap: 8px; }
  .thumbs { list-style: none; margin: 0; padding: 0; display: flex; gap: 8px; flex-wrap: wrap; }
  .thumbs li { width: 64px; height: 64px; border-radius: 12px; overflow: hidden; border: 1px solid var(--line); }
</style>
