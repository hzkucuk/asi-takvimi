<script lang="ts">
  import { onMount } from "svelte";
  import { api, type JoinPreview } from "../lib/api";
  import { family, refreshFamily, sendChanges } from "../lib/family.svelte";
  import { errorText, t } from "../lib/i18n.svelte";
  import { navigate, replace, router } from "../lib/router.svelte";
  import { app, finishOnboarding, refresh } from "../lib/state.svelte";
  import { showToast } from "../lib/toast.svelte";
  import BackButton from "../components/BackButton.svelte";
  import Icon from "../components/Icon.svelte";
  import MatchProposals from "../components/MatchProposals.svelte";
  import Modal from "../components/Modal.svelte";

  const NAME_MAX = 40;
  let code = $state("");
  let name = $state(family.draftName);
  let error = $state("");
  let nameErr = $state("");
  let busy = $state(false);
  let preview = $state<JoinPreview | null>(null);
  let step = $state<"form" | "confirm" | "done">("form");
  // Karşılama ekranından (çocuğu olmayan ikinci ebeveyn): geri/vazgeç oraya döner, katılınca tanıtım biter
  // ve sonraki ekran Bugün olur (çocuklar eşin dosyası açılınca gelir).
  const firstRun = router.route.query.has("ilk") || (!app.onboardingDone && app.children.length === 0);
  const back = firstRun ? "/karsilama" : "/ayarlar/aile";
  const after = firstRun ? "/bugun" : "/ayarlar/aile";

  // Derin bağlantıdan gelen kod yalnızca forma yazılır; katılmak için kullanıcı iki kez onaylar.
  // Ekran açıkken gelen bağlantı da (QR okutuldu) forma düşsün diye etki olarak izlenir.
  $effect(() => {
    if (family.joinCode && step === "form") {
      code = family.joinCode;
      family.joinCode = "";
    }
  });

  onMount(() => void refreshFamily());

  async function check() {
    if (busy) return;
    error = "";
    nameErr = "";
    if (!name.trim()) return void (nameErr = t("family.deviceNameRequired"));
    if (!code.trim()) return void (error = t("be.familyCodeInvalid"));
    busy = true;
    try {
      const p = await api.familyJoinPreview(code.trim());
      if (p.already_in_family) {
        error = p.same_family ? t("family.join.same") : t("family.join.already");
        return;
      }
      preview = p;
      step = "confirm";
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }

  async function join() {
    if (busy) return;
    busy = true;
    try {
      await api.familyJoin(code.trim(), name.trim());
      code = ""; // kod bellekte kalmasın
      family.draftName = name.trim();
      if (firstRun) finishOnboarding();
      step = "done";
      await Promise.all([refreshFamily(), refresh()]);
    } catch (e) {
      step = "form";
      error = errorText(e);
    } finally {
      busy = false;
    }
  }

  async function sendFirst() {
    if (await sendChanges()) replace(after);
  }
</script>

<main class="screen">
  <div class="scroll body">
    <header>
      <BackButton fallback={back} />
      <h1>{t("family.join.title")}</h1>
    </header>

    {#if step === "done"}
      <div class="banner" role="status"><Icon name="check" size={20} stroke={2.2} /><span>{t("family.join.done")}</span></div>
      <p class="lead">{t("family.join.next")}</p>
      {#if family.status}<MatchProposals proposals={family.status.pending_matches} />{/if}
      <button type="button" class="btn" disabled={family.sending} onclick={sendFirst}>
        <Icon name="share" size={20} />{t("family.join.sendFirst")}
      </button>
      <button type="button" class="btn ghost" onclick={() => replace(after)}>{t("family.join.later")}</button>
    {:else}
      <p class="lead">{t("family.join.hint")}</p>

      <div class="field">
        <label for="jc">{t("family.join.codeLabel")}</label>
        <input id="jc" class="input code" dir="ltr" lang="en" type="text" bind:value={code} placeholder={t("family.join.codePh")} autocomplete="off" autocapitalize="characters" autocorrect="off" spellcheck="false" maxlength={80} aria-invalid={error ? "true" : undefined} />
      </div>

      <div class="field">
        <label for="jn">{t("family.deviceName")}</label>
        <input id="jn" class="input" dir="auto" type="text" bind:value={name} maxlength={NAME_MAX} placeholder={t("family.deviceNamePh")} autocomplete="off" aria-invalid={nameErr ? "true" : undefined} />
        {#if nameErr}<span class="err" role="alert">{nameErr}</span>{/if}
      </div>

      {#if error}<p class="err" role="alert">{error}</p>{/if}

      <button type="button" class="btn" disabled={busy} onclick={check}>{t("family.join.check")}</button>
      <button type="button" class="btn ghost" onclick={() => navigate(back)}>{t("common.cancel")}</button>
    {/if}
  </div>
</main>

<Modal open={step === "confirm"} title={t("family.join.confirmTitle")} onclose={() => { if (step === "confirm") step = "form"; }}>
  <p class="mtext">{t("family.join.confirmText", { fp: preview?.fingerprint ?? "" })}</p>
  <div class="mbtns">
    <button type="button" class="btn outline" disabled={busy} onclick={() => (step = "form")}>{t("common.cancel")}</button>
    <button type="button" class="btn" disabled={busy} onclick={join}>{t("family.join.confirm")}</button>
  </div>
</Modal>

<style>
  .body { gap: 18px; padding-bottom: calc(var(--inset-bottom) + 28px); }
  header { display: flex; align-items: center; gap: 12px; }
  h1 { font-weight: 800; font-size: 20px; }
  .lead { font-size: 15px; line-height: 1.5; color: var(--text-2); }
  .code { font-family: ui-monospace, "SF Mono", Menlo, Consolas, monospace; letter-spacing: 0.04em; text-transform: uppercase; }
  .mtext { font-size: 15px; line-height: 1.5; color: var(--text-2); }
  .mbtns { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; margin-top: 16px; }
  .mbtns .btn { height: auto; min-height: 50px; padding: 8px; font-size: 16px; }
</style>
