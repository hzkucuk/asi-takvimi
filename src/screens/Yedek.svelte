<script lang="ts">
  import { onMount } from "svelte";
  import { api, type AutoBackup } from "../lib/api";
  import { formatLong } from "../lib/date";
  import { family, refreshFamily } from "../lib/family.svelte";
  import { errorText, t, type MessageKey } from "../lib/i18n.svelte";
  import { app, loadSettings, refresh, refreshContacts } from "../lib/state.svelte";
  import { replace } from "../lib/router.svelte";
  import { BACKUP_WARN_DAYS, daysSinceBackup, storage } from "../lib/storage";
  import { showToast } from "../lib/toast.svelte";
  import BackButton from "../components/BackButton.svelte";
  import Icon from "../components/Icon.svelte";
  import Hint from "../components/Hint.svelte";
  import Modal from "../components/Modal.svelte";

  const MIN = 8;
  const MAX = 256;

  let pw = $state("");
  let pw2 = $state("");
  let show = $state(false);
  let busy = $state(false);
  let error = $state("");
  let lastBackup = $state(storage.lastBackup());

  const since = $derived(lastBackup ? daysSinceBackup(app.today) : null);
  const stale = $derived(since === null || since > BACKUP_WARN_DAYS);

  // Parola gücü: tasarımdaki ölçüt (uzunluk + rakam&sembol).
  const strength = $derived.by(() => {
    let s = 0;
    if (pw.length >= 8) s++;
    if (pw.length >= 12) s++;
    if (/[0-9]/.test(pw) && /[^A-Za-z0-9]/.test(pw)) s++;
    const levels: { w: number; warn: boolean; t: MessageKey }[] = [
      { w: 10, warn: true, t: "backup.strength.0" },
      { w: 40, warn: true, t: "backup.strength.1" },
      { w: 70, warn: false, t: "backup.strength.2" },
      { w: 100, warn: false, t: "backup.strength.3" },
    ];
    return levels[Math.min(s, 3)];
  });
  /** "Son yedek ... alındı." cümlesi (tam cümle anahtarları: sözcük sırası dile göre değişir). */
  function lastBackupText(days: number): string {
    return days <= 0 ? t("backup.lastToday") : days === 1 ? t("backup.lastYesterday") : t("backup.lastAgo", { count: days });
  }
  const tooShort = $derived(pw.length < MIN);
  const mismatch = $derived(pw2.length > 0 && pw !== pw2);
  const canSave = $derived(!tooShort && pw.length <= MAX && pw === pw2 && !busy);

  async function backup() {
    if (!canSave) return;
    busy = true;
    error = "";
    try {
      const r = await api.saveBackupFile(pw);
      if (r !== null) {
        storage.setLastBackup(app.today);
        lastBackup = storage.lastBackup();
        pw = "";
        pw2 = "";
        showToast(t("backup.saved"));
      }
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }

  // Eşitleme öncesi otomatik yedekler.
  let autos = $state<AutoBackup[]>([]);
  let pick = $state<AutoBackup | null>(null);
  let abusy = $state(false);
  onMount(() => {
    void api.autoBackups().then((l) => (autos = l)).catch(() => {});
    void refreshFamily().catch(() => {});
  });
  function when(b: AutoBackup): string {
    return `${formatLong(b.created.slice(0, 10))} ${b.created.slice(11, 16)}`;
  }
  function sizeText(n: number): string {
    return n >= 1024 * 1024 ? `${(n / 1024 / 1024).toFixed(1)} MB` : `${Math.max(1, Math.round(n / 1024))} KB`;
  }
  async function restoreAuto() {
    const b = pick;
    if (!b || abusy) return;
    abusy = true;
    try {
      const r = await api.autoBackupRestore(b.name);
      pick = null;
      await Promise.all([refresh(), loadSettings(), refreshContacts()]);
      showToast(t("backup.restored", { children: r.children, doses: r.doses }));
      replace("/bugun");
    } catch (e) {
      showToast(errorText(e), "error");
    } finally {
      abusy = false;
    }
  }

  // Geri yükleme: önce açık onay, sonra parola, sonra dosya seçimi.
  let step = $state<"none" | "confirm" | "password">("none");
  let rpw = $state("");
  let rerr = $state("");
  let rbusy = $state(false);

  function closeRestore() {
    step = "none";
    rpw = "";
    rerr = "";
  }

  async function restore() {
    if (rbusy) return;
    if (!rpw) return void (rerr = t("backup.err.enterPassword"));
    if (rpw.length > MAX) return void (rerr = t("backup.err.passwordLong"));
    rbusy = true;
    rerr = "";
    try {
      const r = await api.loadBackupFile(rpw);
      if (r === null) {
        closeRestore(); // dosya seçimi iptal edildi
        return;
      }
      closeRestore();
      await Promise.all([refresh(), loadSettings(), refreshContacts()]);
      showToast(t("backup.restored", { children: r.children, doses: r.doses }));
      replace("/bugun");
    } catch (e) {
      rerr = errorText(e);
    } finally {
      rbusy = false;
    }
  }
</script>

<main class="screen">
  <div class="scroll body">
    <header>
      <BackButton fallback="/ayarlar" />
      <h1>{t("backup.title")}</h1>
    </header>

    {#if stale}
      <div class="warncard" role="status">
        <Icon name="clock" size={22} />
        <p>
          {since === null ? t("backup.never") : lastBackupText(since)}
          {t("backup.staleNote")}
        </p>
      </div>
    {:else}
      <div class="banner" role="status"><Icon name="check" size={20} stroke={2.2} /><span>{lastBackupText(since ?? 0)}</span></div>
    {/if}

    <section class="card box">
      <h2>{t("backup.create")}</h2>
      <div class="field">
        <label for="p1">{t("backup.password")}</label>
        <input id="p1" class="input" dir="auto" type={show ? "text" : "password"} bind:value={pw} placeholder={t("backup.passwordPh")} autocomplete="new-password" autocapitalize="off" spellcheck="false" maxlength={MAX} />
      </div>
      <div class="field">
        <label for="p2">{t("backup.passwordAgain")}</label>
        <input id="p2" class="input" dir="auto" type={show ? "text" : "password"} bind:value={pw2} autocomplete="new-password" autocapitalize="off" spellcheck="false" maxlength={MAX} />
        {#if mismatch}<span class="err" role="alert">{t("backup.mismatch")}</span>{/if}
      </div>
      <label class="show"><input type="checkbox" class="check" bind:checked={show} /> {t("backup.show")}</label>
      <div class="meter">
        <div class="track"><div class="fill" class:warn={strength.warn} style:transform="scaleX({pw ? strength.w / 100 : 0})"></div></div>
        <span class="hint" aria-live="polite">{t("backup.strengthLabel", { level: pw ? t(strength.t) : t("common.dash") })}</span>
      </div>
      <p class="hint">{t("backup.encryptNote")}</p>
      {#if error}<p class="err" role="alert">{error}</p>{/if}
      <button type="button" class="btn small big" disabled={!canSave} onclick={backup}>{t("backup.save")}</button>
    </section>

    <section class="card box">
      <h2>{t("backup.restore")}</h2>
      <p class="hint">{t("backup.restoreText")}</p>
      <button type="button" class="btn outline" onclick={() => (step = "confirm")}>{t("backup.pickFile")}</button>
    </section>

    {#if autos.length > 0}
      <section class="card box" aria-labelledby="ab">
        <h2 id="ab">{t("backup.auto.title")}</h2>
        <p class="hint">{t("backup.auto.text")}</p>
        {#each autos as b (b.name)}
          <div class="auto">
            <div class="at">
              <b>{when(b)}</b>
              <span>{t(b.kind === "sync" ? "backup.auto.kind.sync" : "backup.auto.kind.restore")}{" · "}{sizeText(b.bytes)}</span>
            </div>
            <button type="button" class="btn small outline" onclick={() => (pick = b)}>{t("backup.auto.restore")}</button>
          </div>
        {/each}
      </section>
    {/if}

    <p class="foot2">{t("backup.cloudNote")}</p>

    <Hint id="hint.backupReminder" />
  </div>
</main>

<Modal open={step !== "none"} title={step === "confirm" ? t("backup.confirmTitle") : t("backup.passwordTitle")} onclose={closeRestore}>
  {#if step === "confirm"}
    <div class="warncard"><Icon name="warning" size={22} />
      <p>{t("backup.confirmText")}</p>
    </div>
    <div class="mbtns">
      <button type="button" class="btn outline" onclick={closeRestore}>{t("common.cancel")}</button>
      <button type="button" class="btn danger solid" onclick={() => (step = "password")}>{t("backup.continue")}</button>
    </div>
  {:else}
    <form onsubmit={(e) => { e.preventDefault(); void restore(); }}>
      <div class="field">
        <label for="rp">{t("backup.filePassword")}</label>
        <input id="rp" class="input" dir="auto" type="password" bind:value={rpw} autocomplete="current-password" autocapitalize="off" spellcheck="false" maxlength={MAX} />
      </div>
      {#if rerr}<p class="err gap" role="alert">{rerr}</p>{/if}
      <div class="mbtns">
        <button type="button" class="btn outline" onclick={closeRestore} disabled={rbusy}>{t("common.cancel")}</button>
        <button type="submit" class="btn danger solid" disabled={rbusy}>{t("backup.restoreGo")}</button>
      </div>
    </form>
  {/if}
</Modal>

<Modal open={pick !== null} title={t("backup.auto.confirmTitle")} onclose={() => (pick = null)}>
  <div class="warncard"><Icon name="warning" size={22} />
    <p>{t("backup.auto.confirmText", { when: pick ? when(pick) : "" })}</p>
  </div>
  {#if family.status?.in_family}<p class="hint gap">{t("backup.auto.familyNote")}</p>{/if}
  <div class="mbtns">
    <button type="button" class="btn outline" onclick={() => (pick = null)} disabled={abusy}>{t("common.cancel")}</button>
    <button type="button" class="btn danger solid" onclick={restoreAuto} disabled={abusy}>{t("backup.auto.restore")}</button>
  </div>
</Modal>

<style>
  .auto { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding-top: 10px; border-top: 1px solid var(--line-soft); }
  .at { flex: 1; display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .at b { font-size: 15px; font-weight: 600; }
  .at span { font-size: 13px; color: var(--text-2); }
  .auto .btn { flex: 0 0 auto; width: auto; padding: 0 18px; }
  .body { gap: 18px; padding-bottom: calc(var(--inset-bottom) + 28px); }
  header { display: flex; align-items: center; gap: 12px; }
  h1 { font-weight: 800; font-size: 20px; }
  .box { border-radius: 20px; padding: 18px; display: flex; flex-direction: column; gap: 14px; }
  h2 { font-weight: 700; font-size: 17px; }
  .box .input { height: 50px; }
  .show { display: flex; align-items: center; gap: 10px; font-size: 14px; min-height: 44px; }
  .meter { display: flex; flex-direction: column; gap: 6px; }
  .track { height: 6px; border-radius: 3px; background: var(--track); overflow: hidden; }
  .fill { height: 6px; width: 100%; transform-origin: left center; background: var(--primary-solid); transition: transform 200ms cubic-bezier(0.16, 1, 0.3, 1); }
  :global(:root[dir="rtl"]) .fill { transform-origin: right center; }
  .fill.warn { background: var(--amber); }
  .big { height: 54px; font-family: var(--font-head); font-size: 16px; font-weight: 700; border-radius: 999px; }
  .foot2 { margin-top: auto; font-size: 12px; line-height: 1.5; color: var(--text-2); text-align: center; }
  .mbtns { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; margin-top: 16px; }
  .mbtns .btn { height: auto; min-height: 50px; padding: 8px; font-size: 15px; }
  .solid { background: var(--danger-solid); color: var(--on-danger); border-color: transparent; }
  .gap { margin-top: 10px; }
</style>
