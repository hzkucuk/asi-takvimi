<script lang="ts">
  import { onMount } from "svelte";
  import { api, type PeerInfo } from "../lib/api";
  import { formatLong, isValidISO, toISO } from "../lib/date";
  import { family, refreshFamily, sendChanges } from "../lib/family.svelte";
  import { errorText, t } from "../lib/i18n.svelte";
  import { navigate } from "../lib/router.svelte";
  import { refresh } from "../lib/state.svelte";
  import { showToast } from "../lib/toast.svelte";
  import BackButton from "../components/BackButton.svelte";
  import FamilyBanner from "../components/FamilyBanner.svelte";
  import Icon from "../components/Icon.svelte";
  import Hint from "../components/Hint.svelte";
  import MatchProposals from "../components/MatchProposals.svelte";
  import Modal from "../components/Modal.svelte";

  const NAME_MAX = 40;
  const status = $derived(family.status);

  // Gönderimden sonra ilk-dosya ipucu gösterilir.
  let sentOnce = $state(false);
  async function send() {
    if (await sendChanges()) sentOnce = true;
  }
  let loaded = $state(false);
  let name = $state(family.draftName);
  let nameErr = $state("");
  let busy = $state(false);
  let confirm = $state<{ kind: "leave" } | { kind: "remove"; peer: PeerInfo } | null>(null);

  onMount(() => {
    void refreshFamily().finally(() => (loaded = true));
  });

  function checkName(): string | null {
    const n = name.trim();
    if (!n) {
      nameErr = t("family.deviceNameRequired");
      return null;
    }
    nameErr = "";
    family.draftName = n;
    return n;
  }

  async function create() {
    const n = checkName();
    if (!n || busy) return;
    busy = true;
    try {
      await api.familyCreate(n); // Kod burada tutulmaz; davet ekranı kendisi ister.
      await refreshFamily();
      navigate("/ayarlar/aile/davet");
    } catch (e) {
      showToast(errorText(e), "error");
    } finally {
      busy = false;
    }
  }

  function join() {
    family.draftName = name.trim();
    navigate("/ayarlar/aile/katil");
  }

  function lastSync(p: PeerInfo): string {
    // last_sync UTC zaman damgası; tarih yerel saate göre gösterilir (gece yarısından sonra bir önceki gün çıkıyordu).
    const t0 = p.last_sync ? new Date(p.last_sync) : null;
    const d = t0 && !Number.isNaN(t0.getTime()) ? toISO(t0) : "";
    return isValidISO(d) ? t("family.peer.last", { date: formatLong(d) }) : t("family.peer.never");
  }

  async function doConfirm() {
    const c = confirm;
    if (!c || busy) return;
    busy = true;
    try {
      if (c.kind === "leave") {
        await api.familyLeave();
        showToast(t("family.left"));
      } else {
        await api.familyRemovePeer(c.peer.device_id);
        showToast(t("family.removed", { name: c.peer.name }));
      }
      confirm = null;
      await Promise.all([refreshFamily(), refresh()]);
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
      <h1>{t("family.title")}</h1>
    </header>

    {#if !loaded}
      <p class="hint" aria-busy="true">{t("common.loading")}</p>
    {:else if !status?.in_family}
      <section class="card box intro">
        <span class="badge"><Icon name="users" size={30} stroke={1.8} /></span>
        <p>{t("family.intro1")}</p>
        <p>{t("family.intro2")}</p>
        <p>{t("family.intro3")}</p>
      </section>

      <div class="field">
        <label for="dn">{t("family.deviceName")}</label>
        <input id="dn" class="input" dir="auto" type="text" bind:value={name} maxlength={NAME_MAX} placeholder={t("family.deviceNamePh")} autocomplete="off" aria-invalid={nameErr ? "true" : undefined} aria-describedby="dn-h" />
        {#if nameErr}<span class="err" role="alert">{nameErr}</span>{/if}
        <span class="hint" id="dn-h">{t("family.deviceNameHint")}</span>
      </div>

      <div class="btns">
        <button type="button" class="btn" disabled={busy} onclick={create}>{t("family.create")}</button>
        <button type="button" class="btn outline" disabled={busy} onclick={join}>{t("family.join")}</button>
      </div>

      <Hint id="hint.familyPairing" />
    {:else}
      <FamilyBanner />

      <section class="card box" aria-labelledby="me">
        <h2 id="me">{t("family.status.you")}</h2>
        <p class="who" dir="auto">{status.device_name}</p>
        {#if status.fingerprint}<p class="hint fp">{t("family.status.fingerprint", { fp: status.fingerprint })}</p>{/if}
        <a class="btn small outline" href="#/ayarlar/aile/davet">{t("family.invite.show")}</a>
      </section>

      <MatchProposals proposals={status.pending_matches} />

      <section class="card box" aria-labelledby="peers">
        <h2 id="peers">{t("family.status.peers")}</h2>
        {#each status.peers as p (p.device_id)}
          <div class="peer">
            <div class="pt">
              <b dir="auto">{p.name}</b>
              <span>{lastSync(p)}</span>
              <span class:late={p.pending_changes > 0}>{p.pending_changes > 0 ? t("family.peer.pending", { count: p.pending_changes }) : t("family.peer.upToDate")}</span>
            </div>
            <button type="button" class="linkbtn rm" onclick={() => (confirm = { kind: "remove", peer: p })}>{t("family.removePeer")}</button>
          </div>
        {:else}
          <p class="hint">{t("family.status.noPeers")}</p>
        {/each}
      </section>

      <p class="hint">{t("family.send.hint")}</p>
      <button type="button" class="btn" disabled={family.sending} onclick={send}>
        <Icon name="share" size={20} />{t("family.send")}
      </button>

      <div class="leave">
        <button type="button" class="btn danger" onclick={() => (confirm = { kind: "leave" })}>{t("family.leave")}</button>
        <p class="hint">{t("family.status.keepNote")}</p>
      </div>

      {#if sentOnce}<Hint id="hint.syncFirstFile" />{:else}<Hint id="hint.familyPairing" />{/if}
    {/if}
  </div>
</main>

<Modal
  open={confirm !== null}
  title={confirm?.kind === "remove" ? t("family.removePeer.title", { name: confirm.peer.name }) : t("family.leave.title")}
  onclose={() => (confirm = null)}
>
  <p class="mtext">{confirm?.kind === "remove" ? t("family.removePeer.text") : t("family.leave.text")}</p>
  <div class="mbtns">
    <button type="button" class="btn outline" onclick={() => (confirm = null)} disabled={busy}>{t("common.cancel")}</button>
    <button type="button" class="btn danger solid" onclick={doConfirm} disabled={busy}>{confirm?.kind === "remove" ? t("family.removePeer") : t("family.leave")}</button>
  </div>
</Modal>

<style>
  .body { gap: 18px; padding-bottom: calc(var(--inset-bottom) + 28px); }
  header { display: flex; align-items: center; gap: 12px; }
  h1 { font-weight: 800; font-size: 20px; }
  h2 { font-weight: 700; font-size: 17px; }
  .box { border-radius: 20px; padding: 18px; display: flex; flex-direction: column; gap: 10px; }
  .intro p { font-size: 15px; line-height: 1.5; color: var(--text-2); }
  .badge { width: 56px; height: 56px; border-radius: 18px; background: var(--primary-soft); color: var(--primary); display: flex; align-items: center; justify-content: center; }
  .btns { display: flex; flex-direction: column; gap: 10px; }
  .who { font-family: var(--font-head); font-weight: 800; font-size: 22px; overflow-wrap: anywhere; }
  .fp { font-variant-numeric: tabular-nums; }
  .peer { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding-top: 10px; }
  .peer + .peer { border-top: 1px solid var(--line-soft); }
  .pt { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .pt b { font-size: 16px; font-weight: 600; overflow-wrap: anywhere; }
  .pt span { font-size: 13px; color: var(--text-2); }
  .pt span.late { color: var(--amber); font-weight: 600; }
  .rm { color: var(--warn); flex-shrink: 0; }
  .leave { display: flex; flex-direction: column; gap: 8px; margin-top: 6px; }
  .mtext { font-size: 15px; line-height: 1.5; color: var(--text-2); }
  .mbtns { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; margin-top: 16px; }
  .mbtns .btn { height: auto; min-height: 50px; padding: 8px; font-size: 15px; }
  .solid { background: var(--danger-solid); color: var(--on-danger); border-color: transparent; }
</style>
