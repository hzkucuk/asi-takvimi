<script lang="ts">
  import { api, type ChildProposal } from "../lib/api";
  import { formatLong } from "../lib/date";
  import { refreshFamily } from "../lib/family.svelte";
  import { errorText, t } from "../lib/i18n.svelte";
  import { refresh, refreshContacts } from "../lib/state.svelte";
  import { showToast } from "../lib/toast.svelte";

  interface Props { proposals: ChildProposal[]; onresolved?: () => void }
  let { proposals, onresolved }: Props = $props();

  let done = $state<Record<string, boolean>>({});
  let busy = $state<string | null>(null);
  const open = $derived(proposals.filter((p) => !done[p.incoming_uid]));

  async function decide(p: ChildProposal, merge: boolean) {
    if (busy) return;
    busy = p.incoming_uid;
    try {
      await api.syncConfirmMatch(p.incoming_uid, merge);
      done[p.incoming_uid] = true;
      showToast(merge ? t("family.match.merged") : t("family.match.kept"));
      await Promise.all([refresh(), refreshContacts(), refreshFamily()]);
      onresolved?.();
    } catch (e) {
      showToast(errorText(e), "error");
    } finally {
      busy = null;
    }
  }
</script>

{#each open as p (p.incoming_uid)}
  <section class="card match" aria-label={t("family.match.title")}>
    <h2>{t("family.match.title")}</h2>
    <p>{t("family.match.text", { incoming: p.incoming_name, date: formatLong(p.birth_date), local: p.local_name })}</p>
    <div class="btns">
      <button type="button" class="btn small" disabled={busy !== null} onclick={() => decide(p, true)}>{t("family.match.merge")}</button>
      <button type="button" class="btn small outline" disabled={busy !== null} onclick={() => decide(p, false)}>{t("family.match.separate")}</button>
    </div>
  </section>
{/each}

<style>
  .match { padding: 16px; display: flex; flex-direction: column; gap: 10px; border: 1.5px solid var(--primary); }
  h2 { font-weight: 700; font-size: 17px; }
  p { font-size: 14px; line-height: 1.5; color: var(--text-2); }
  .btns { display: flex; flex-direction: column; gap: 8px; }
  .btns .btn { height: auto; min-height: 46px; padding: 8px 14px; }
</style>
