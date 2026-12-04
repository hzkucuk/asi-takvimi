<script lang="ts">
  import { onMount } from "svelte";
  import { api, type Photo } from "../lib/api";
  import { errorText, t } from "../lib/i18n.svelte";
  import { NativeUnavailableError } from "../lib/native";
  import { acquirePages, importPages } from "../lib/photos.svelte";
  import { showToast } from "../lib/toast.svelte";
  import Icon from "./Icon.svelte";
  import PhotoThumb from "./PhotoThumb.svelte";
  import ReactionForm from "./ReactionForm.svelte";

  // Yapıldı olarak işaretli bir doz için isteğe bağlı ekler: aşı sonrası takip ve etiket fotoğrafı.
  interface Props { childId: number; doseId: number }
  let { childId, doseId }: Props = $props();

  let formOpen = $state(false);
  let savedNote = $state(false);
  let labels = $state<Photo[]>([]);
  let busy = $state(false);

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
        {#each labels as p (p.id)}<li><PhotoThumb id={p.id} alt={t("photo.label.alt")} /></li>{/each}
      </ul>
    {/if}
    <p class="hint">{t("photo.label.hint")}</p>
  </div>
</div>

<style>
  .extras { display: flex; flex-direction: column; gap: 12px; }
  .lab { display: flex; flex-direction: column; gap: 8px; }
  .thumbs { list-style: none; margin: 0; padding: 0; display: flex; gap: 8px; flex-wrap: wrap; }
  .thumbs li { width: 64px; height: 64px; border-radius: 12px; overflow: hidden; border: 1px solid var(--line); }
</style>
