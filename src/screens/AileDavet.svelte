<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { api, type InviteOut } from "../lib/api";
  import { family, refreshFamily } from "../lib/family.svelte";
  import { inviteGroups } from "../lib/family";
  import { errorText, t } from "../lib/i18n.svelte";
  import { goBack } from "../lib/router.svelte";
  import BackButton from "../components/BackButton.svelte";
  import Icon from "../components/Icon.svelte";
  import Hint from "../components/Hint.svelte";
  import QrCode from "../components/QrCode.svelte";

  // Kod yalnızca bu ekranın belleğinde yaşar; ekrandan çıkınca silinir. Günlüğe, depolamaya, geçmişe yazılmaz.
  let invite = $state<InviteOut | null>(null);
  let error = $state("");
  const groups = $derived(invite ? inviteGroups(invite.code) : []);
  const fp = $derived(family.status?.fingerprint ?? null);

  onMount(async () => {
    try {
      const [inv] = await Promise.all([api.familyInvite(), refreshFamily()]);
      invite = inv;
    } catch (e) {
      error = errorText(e);
    }
  });
  onDestroy(() => {
    invite = null;
  });
</script>

<main class="screen">
  <div class="scroll body">
    <header>
      <BackButton fallback="/ayarlar/aile" />
      <h1>{t("family.invite.title")}</h1>
    </header>

    {#if error}
      <p class="err" role="alert">{error}</p>
    {:else if invite}
      <p class="lead">{t("family.invite.created")}</p>

      <div class="qrbox">
        {#if invite.qr}
          <QrCode size={invite.qr.size} path={invite.qr.path} label={t("family.invite.qrLabel")} />
          <p class="hint">{t("family.invite.scan")}</p>
        {/if}
      </div>

      <section class="card codebox" aria-labelledby="cl">
        <h2 id="cl">{t("family.invite.codeLabel")}</h2>
        <p class="code" dir="ltr" lang="en">
          {#each groups as g, i (i)}<span>{g}</span>{/each}
        </p>
      </section>

      <div class="warncard" role="note">
        <Icon name="warning" size={22} />
        <p>{t("family.invite.warn")}</p>
      </div>

      {#if fp}<p class="hint fp">{t("family.invite.fingerprint", { fp })}</p>{/if}

      <button type="button" class="btn" onclick={() => goBack("/ayarlar/aile")}>{t("family.invite.done")}</button>

      <Hint id="hint.familyPairing" />
    {:else}
      <p class="hint" aria-busy="true">{t("common.loading")}</p>
    {/if}
  </div>
</main>

<style>
  .body { gap: 18px; padding-bottom: calc(var(--inset-bottom) + 28px); }
  header { display: flex; align-items: center; gap: 12px; }
  h1 { font-weight: 800; font-size: 20px; }
  h2 { font-weight: 700; font-size: 15px; color: var(--text-2); }
  .lead { font-size: 15px; line-height: 1.5; }
  .qrbox { display: flex; flex-direction: column; align-items: center; gap: 10px; text-align: center; }
  .codebox { padding: 16px; display: flex; flex-direction: column; gap: 10px; }
  .code {
    display: flex; flex-wrap: wrap; justify-content: center; gap: 8px 10px; margin: 0;
    font-family: ui-monospace, "SF Mono", Menlo, Consolas, monospace; font-size: 22px; font-weight: 700; letter-spacing: 0.06em;
    user-select: text; -webkit-user-select: text; text-align: center;
  }
  /* 5 grup: üstte 3, altta 2 (ortalı) */
  .code span { flex: 0 0 calc((100% - 20px) / 3); padding: 8px 0; background: var(--card-alt); border-radius: 10px; }
  .fp { font-variant-numeric: tabular-nums; }
</style>
