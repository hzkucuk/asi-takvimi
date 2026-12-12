<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { errorText, t } from "../lib/i18n.svelte";
  import { showToast } from "../lib/toast.svelte";
  import BackButton from "../components/BackButton.svelte";
  import Icon from "../components/Icon.svelte";

  let text = $state("");
  let loaded = $state(false);
  let busy = $state(false);
  // En yeni satır üstte.
  const lines = $derived(text.split("\n").filter((l) => l.trim() !== "").reverse());

  async function load() {
    try {
      text = await api.errorLogRead();
    } catch (e) {
      showToast(errorText(e), "error");
    } finally {
      loaded = true;
    }
  }
  onMount(load);

  async function share() {
    if (busy) return;
    busy = true;
    try {
      await api.errorLogShare();
    } catch (e) {
      showToast(errorText(e), "error");
    } finally {
      busy = false;
    }
  }

  async function clear() {
    if (busy) return;
    busy = true;
    try {
      await api.errorLogClear();
      text = "";
      showToast(t("errlog.cleared"));
    } catch (e) {
      showToast(errorText(e), "error");
    } finally {
      busy = false;
    }
  }
</script>

<main class="screen">
  <div class="scroll body">
    <header>
      <BackButton fallback="/ayarlar" />
      <h1>{t("settings.errorLog")}</h1>
    </header>

    <p class="hint intro">{t("errlog.intro")}</p>

    {#if !loaded}
      <p class="hint" aria-busy="true">{t("common.loading")}</p>
    {:else if lines.length === 0}
      <div class="banner" role="status"><Icon name="check" size={20} stroke={2.2} /><span>{t("errlog.empty")}</span></div>
    {:else}
      <div class="btns">
        <button type="button" class="btn small" disabled={busy} onclick={share}><Icon name="share" size={20} />{t("errlog.share")}</button>
        <button type="button" class="btn small outline" disabled={busy} onclick={clear}>{t("errlog.clear")}</button>
      </div>
      <ol class="card log" dir="ltr">
        {#each lines as l, i (i)}
          <li class:err={/ HATA /.test(l)} class:warn={/ UYARI /.test(l)}>{l}</li>
        {/each}
      </ol>
    {/if}
  </div>
</main>

<style>
  .body { gap: 16px; padding-bottom: calc(var(--inset-bottom) + 28px); }
  header { display: flex; align-items: center; gap: 12px; }
  h1 { font-weight: 800; font-size: 20px; }
  .intro { font-size: 14px; line-height: 1.5; }
  .btns { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
  .log {
    list-style: none; margin: 0; padding: 12px 14px; border-radius: 16px; display: flex; flex-direction: column; gap: 8px;
    font-family: ui-monospace, "SF Mono", Menlo, Consolas, monospace; font-size: 12px; line-height: 1.45;
    user-select: text; -webkit-user-select: text; overflow-wrap: anywhere;
  }
  .log li + li { border-top: 1px solid var(--line-soft); padding-top: 8px; }
  .log li.err { color: var(--warn); }
  .log li.warn { color: var(--amber); }
</style>
