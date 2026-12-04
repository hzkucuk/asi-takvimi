<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { api, type ApplyResult, type SyncPreview } from "../lib/api";
  import { family, refreshFamily, sendChanges } from "../lib/family.svelte";
  import { errorText, t } from "../lib/i18n.svelte";
  import { goBack, replace } from "../lib/router.svelte";
  import { refresh, refreshContacts } from "../lib/state.svelte";
  import { showToast } from "../lib/toast.svelte";
  import Icon from "../components/Icon.svelte";
  import Hint from "../components/Hint.svelte";
  import MatchProposals from "../components/MatchProposals.svelte";

  const MAX_LINES = 40;
  const path = family.incoming;
  let phase = $state<"loading" | "preview" | "applying" | "applied" | "error">("loading");
  let preview = $state<SyncPreview | null>(null);
  let result = $state<ApplyResult | null>(null);
  let error = $state("");

  const lines = $derived(preview?.lines.slice(0, MAX_LINES) ?? []);
  const extra = $derived(Math.max(0, (preview?.lines.length ?? 0) - MAX_LINES));

  onDestroy(() => {
    family.incoming = null;
  });

  onMount(async () => {
    if (!path) return replace("/bugun");
    try {
      preview = await api.syncPreview(path);
      phase = "preview";
    } catch (e) {
      error = errorText(e);
      phase = "error";
    }
  });

  /** Dosyayı siler (zaten silinmişse sessiz) ve ekrandan çıkar. */
  async function close(discard: boolean) {
    if (discard && path) {
      try {
        await api.syncDiscard(path);
      } catch {
        // dosya zaten silinmiş olabilir
      }
    }
    goBack("/bugun");
  }

  async function discard() {
    await close(true);
    showToast(t("sync.discarded"));
  }

  async function apply() {
    if (!path || phase === "applying") return;
    phase = "applying";
    try {
      result = await api.syncApply(path);
      phase = "applied"; // family.incoming ekrandan çıkınca (onDestroy) silinir; şimdi silinse rota koruması ekranı kapatırdı
      await Promise.all([refresh(), refreshContacts(), refreshFamily()]); // eşten gelen doktorlar da
    } catch (e) {
      error = errorText(e);
      phase = "error";
    }
  }

  async function sendBack() {
    if (await sendChanges()) replace("/bugun");
  }
</script>

<main class="screen">
  <div class="scroll body">
    <header><h1>{phase === "applied" ? t("sync.applied") : t("sync.title")}</h1></header>

    {#if phase === "loading"}
      <p class="hint" aria-busy="true">{t("sync.reading")}</p>
    {:else if phase === "error"}
      <div class="warncard" role="alert">
        <Icon name="warning" size={22} />
        <div class="et"><b>{t("sync.error")}</b><p>{error}</p></div>
      </div>
      <button type="button" class="btn" onclick={() => close(true)}>{t("sync.close")}</button>
    {:else if phase === "applied" && result}
      <div class="banner" role="status"><Icon name="check" size={20} stroke={2.2} /><span>{t("sync.res.applied", { count: result.applied_changes })}</span></div>
      <ul class="res">
        {#if result.duplicate_changes > 0}<li>{t("sync.res.duplicate", { count: result.duplicate_changes })}</li>{/if}
        {#if result.new_photos > 0}<li>{t("sync.res.photos", { count: result.new_photos })}</li>{/if}
        {#if result.pending_rows > 0}<li>{t("sync.res.pending", { count: result.pending_rows })}</li>{/if}
        {#if result.delete_wins > 0}<li>{t("sync.deleteWins", { count: result.delete_wins })}</li>{/if}
        {#if result.rejected_ops > 0}<li class="bad">{t("sync.res.rejected", { count: result.rejected_ops })}</li>{/if}
      </ul>

      <MatchProposals proposals={result.proposals} />

      {#if result.send_back_changes > 0}
        <section class="back" aria-labelledby="sb">
          <Icon name="share" size={22} />
          <p id="sb">{t("sync.sendBack", { name: result.from_name, count: result.send_back_changes })}</p>
          <button type="button" class="btn" disabled={family.sending} onclick={sendBack}>{t("sync.sendBack.button")}</button>
        </section>
      {/if}

      <button type="button" class="btn outline" onclick={() => replace("/bugun")}>{t("sync.done")}</button>

      <Hint id="hint.syncSendBack" />
    {:else if preview}
      <section class="card box">
        <p class="from" dir="auto">{t("sync.from", { name: preview.from_name })}</p>
        <div class="counts">
          <span class="chip"><b>{t("sync.counts", { count: preview.new_change_count })}</b></span>
          {#if preview.new_photos > 0}<span class="chip">{t("sync.photos", { count: preview.new_photos })}</span>{/if}
        </div>
      </section>

      {#if preview.already_applied}
        <div class="banner" role="status"><Icon name="check" size={20} stroke={2.2} /><span>{t("sync.alreadyApplied")}</span></div>
      {/if}

      {#if lines.length > 0}
        <section class="card box" aria-labelledby="ch">
          <h2 id="ch">{t("sync.changes")}</h2>
          <ul class="lines">
            {#each lines as l, i (i)}<li dir="auto">{l}</li>{/each}
          </ul>
          {#if extra > 0}<p class="hint">{t("sync.more", { count: extra })}</p>{/if}
        </section>
      {/if}

      {#if preview.invalid_ops > 0}<p class="note bad">{t("sync.invalid", { count: preview.invalid_ops })}</p>{/if}
      {#if preview.delete_wins > 0}<p class="note">{t("sync.deleteWins", { count: preview.delete_wins })}</p>{/if}
      {#if preview.proposals.length > 0}<p class="note">{t("sync.proposals")}</p>{/if}

      <div class="btns">
        <button type="button" class="btn" disabled={phase === "applying" || preview.already_applied} onclick={apply}>{t("sync.apply")}</button>
        <button type="button" class="btn outline" disabled={phase === "applying"} onclick={discard}>{t("sync.discard")}</button>
      </div>

      <Hint id="hint.syncFirstFile" />
    {/if}
  </div>
</main>

<style>
  .body { gap: 16px; padding-bottom: calc(var(--inset-bottom) + 28px); }
  h1 { font-weight: 800; font-size: 24px; letter-spacing: -0.4px; }
  h2 { font-weight: 700; font-size: 17px; }
  .box { border-radius: 20px; padding: 16px; display: flex; flex-direction: column; gap: 10px; }
  .from { font-family: var(--font-head); font-weight: 700; font-size: 18px; line-height: 1.35; overflow-wrap: anywhere; }
  .counts { display: flex; flex-wrap: wrap; gap: 8px; }
  .chip { background: var(--primary-soft); color: var(--primary-ink); border-radius: 999px; padding: 6px 12px; font-size: 14px; }
  .lines { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; }
  .lines li { font-size: 14px; line-height: 1.45; padding: 8px 0; overflow-wrap: anywhere; }
  .lines li + li { border-top: 1px solid var(--line-soft); }
  .note { font-size: 14px; line-height: 1.5; color: var(--text-2); }
  .note.bad, .res .bad { color: var(--warn); font-weight: 600; }
  .res { margin: 0; padding-inline-start: 20px; display: flex; flex-direction: column; gap: 4px; font-size: 14px; color: var(--text-2); }
  .btns { display: flex; flex-direction: column; gap: 10px; }
  .et { display: flex; flex-direction: column; gap: 4px; }
  .back {
    display: flex; flex-direction: column; gap: 12px; padding: 18px; border-radius: 22px; background: var(--primary-soft);
    border: 2px solid var(--primary); color: var(--primary-ink);
  }
  .back p { font-family: var(--font-head); font-weight: 700; font-size: 18px; line-height: 1.35; }
</style>
