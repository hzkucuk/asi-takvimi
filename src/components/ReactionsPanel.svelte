<script lang="ts">
  import { family } from "../lib/family.svelte";
  import { onMount } from "svelte";
  import { api, type Reaction } from "../lib/api";
  import { doseLabel, doseVaccineName } from "../lib/catalog-i18n";
  import { formatLong } from "../lib/date";
  import { errorText, formatNumber, t, type MessageKey } from "../lib/i18n.svelte";
  import { findDose } from "../lib/state.svelte";
  import { showToast } from "../lib/toast.svelte";
  import Icon from "./Icon.svelte";
  import Hint from "./Hint.svelte";
  import Modal from "./Modal.svelte";
  import ReactionForm from "./ReactionForm.svelte";

  interface Props { childId: number }
  let { childId }: Props = $props();

  let list = $state<Reaction[]>([]);
  let loadError = $state("");
  let open = $state(false);
  let editing = $state<Reaction | null>(null);
  let del = $state<Reaction | null>(null);
  let busy = $state(false);

  async function load() {
    try {
      list = [...(await api.listReactions(childId))].sort((a, b) => b.observed_on.localeCompare(a.observed_on) || b.id - a.id);
      loadError = "";
    } catch (e) {
      loadError = errorText(e);
    }
  }
  onMount(() => void load());

  function start(r: Reaction | null) { editing = r; open = true; }
  async function saved() {
    open = false;
    await load();
    showToast(t("after.saved"));
  }
  async function remove() {
    if (!del || busy) return;
    busy = true;
    try {
      await api.deleteReaction(del.id);
      del = null;
      open = false;
      await load();
      showToast(t("after.deleted"));
    } catch (e) {
      del = null;
      showToast(errorText(e), "error");
    } finally {
      busy = false;
    }
  }
  function doseText(r: Reaction): string {
    const d = r.dose_id === null ? undefined : findDose(r.dose_id);
    return d ? `${doseVaccineName(d)} · ${doseLabel(d.dose_label)}` : "";
  }
</script>

<section class="panel" aria-labelledby="rp-t">
  <div class="top">
    <h2 id="rp-t">{t("after.title")}</h2>
  </div>
  <p class="hint">{t("after.intro")}</p>
  <button type="button" class="btn small" onclick={() => start(null)}><Icon name="plus" size={18} stroke={2.2} />{t("after.add")}</button>
  {#if loadError}<p class="err" role="alert">{loadError}</p>{/if}
  {#if list.length === 0 && !loadError}<p class="hint">{t("after.empty")}</p>{/if}
  <ul class="rows">
    {#each list as r (r.id)}
      <li>
        <button type="button" class="row-b" onclick={() => start(r)}>
          <span class="rd">{formatLong(r.observed_on)}</span>
          {#if doseText(r)}<span class="mut">{doseText(r)}</span>{/if}
          {#if r.fever_c10 !== null}<span>{t("after.feverVal", { v: formatNumber(r.fever_c10 / 10) })}</span>{/if}
          {#if r.symptoms.length}<span class="tags">{#each r.symptoms as s (s)}<span class="tag plan">{t(`sym.${s}` as MessageKey)}</span>{/each}</span>{/if}
          {#if r.note}<span class="mut">{r.note}</span>{/if}
        </button>
      </li>
    {/each}
  </ul>
  <Hint id="hint.afterVaccine" />
</section>

<Modal open={open} title={editing ? t("after.edit") : t("after.add")} onclose={() => (open = false)}>
  {#if open}
    <ReactionForm {childId} reaction={editing} onsaved={saved} oncancel={() => (open = false)} />
    {#if editing}
      <button type="button" class="btn danger delb" onclick={() => (del = editing)}><Icon name="trash" size={18} />{t("common.delete")}</button>
    {/if}
  {/if}
</Modal>

<Modal open={del !== null} title={t("after.delTitle")} onclose={() => (del = null)}>
  <p class="mtext">{t("after.delText")}{#if family.status?.in_family}{" "}{t("family.deleteNote")}{/if}</p>
  <div class="mbtns">
    <button type="button" class="btn outline" onclick={() => (del = null)}>{t("common.cancel")}</button>
    <button type="button" class="btn danger solid" disabled={busy} onclick={remove}>{t("common.delete")}</button>
  </div>
</Modal>

<style>
  .panel { display: flex; flex-direction: column; gap: 12px; }
  .top { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
  h2 { font-size: 18px; font-weight: 700; }
  .rows { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 8px; }
  .row-b { width: 100%; min-height: 56px; text-align: start; background: var(--card); border: 1px solid var(--line); border-radius: 16px; padding: 10px 14px; display: flex; flex-direction: column; gap: 4px; color: var(--text); font-size: 14px; }
  .rd { font-weight: 600; font-size: 15px; }
  .mut { color: var(--text-2); }
  .tags { display: flex; flex-wrap: wrap; gap: 6px; }
  .tag { font-size: 12px; font-weight: 600; border-radius: 8px; padding: 4px 8px; }
  .tag.plan { color: var(--text-2); background: var(--chip); }
  .delb { margin-top: 12px; }
  .mtext { font-size: 15px; line-height: 1.5; color: var(--text-2); margin-bottom: 18px; }
  .mbtns { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
  .mbtns .btn { height: 50px; font-size: 15px; }
  .solid { background: var(--danger-solid); color: var(--on-danger); border-color: transparent; }
</style>
