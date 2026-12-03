<script lang="ts">
  import { api, errorMessage } from "../lib/api";
  import { agoText } from "../lib/date";
  import { app, loadSettings, refresh, refreshContacts } from "../lib/state.svelte";
  import { replace } from "../lib/router.svelte";
  import { BACKUP_WARN_DAYS, daysSinceBackup, storage } from "../lib/storage";
  import { showToast } from "../lib/toast.svelte";
  import BackButton from "../components/BackButton.svelte";
  import Icon from "../components/Icon.svelte";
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
    return [
      { w: 10, warn: true, t: "Çok kısa" },
      { w: 40, warn: true, t: "Zayıf" },
      { w: 70, warn: false, t: "İyi" },
      { w: 100, warn: false, t: "Güçlü" },
    ][Math.min(s, 3)];
  });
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
        showToast("Şifreli yedek kaydedildi.");
      }
    } catch (e) {
      error = errorMessage(e);
    } finally {
      busy = false;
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
    if (!rpw) return void (rerr = "Lütfen yedek parolasını girin.");
    if (rpw.length > MAX) return void (rerr = "Parola çok uzun.");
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
      showToast(`${r.children} çocuk, ${r.doses} doz geri yüklendi.`);
      replace("/bugun");
    } catch (e) {
      rerr = errorMessage(e);
    } finally {
      rbusy = false;
    }
  }
</script>

<main class="screen">
  <div class="scroll body">
    <header>
      <BackButton fallback="/ayarlar" />
      <h1>Yedekle ve geri yükle</h1>
    </header>

    {#if stale}
      <div class="warncard" role="status">
        <Icon name="clock" size={22} />
        <p>
          {since === null ? "Henüz yedek alınmadı." : `Son yedek ${agoText(since).toLocaleLowerCase("tr-TR")} alındı.`}
          Veriler yalnızca bu telefonda; telefon kaybolursa yedek olmadan geri gelmez.
        </p>
      </div>
    {:else}
      <div class="banner" role="status"><Icon name="check" size={20} stroke={2.2} /><span>Son yedek {agoText(since ?? 0).toLocaleLowerCase("tr-TR")} alındı.</span></div>
    {/if}

    <section class="card box">
      <h2>Yedek oluştur</h2>
      <div class="field">
        <label for="p1">Yedek parolası</label>
        <input id="p1" class="input" type={show ? "text" : "password"} bind:value={pw} placeholder="En az 8 karakter" autocomplete="new-password" autocapitalize="off" spellcheck="false" maxlength={MAX} />
      </div>
      <div class="field">
        <label for="p2">Parolayı tekrar yazın</label>
        <input id="p2" class="input" type={show ? "text" : "password"} bind:value={pw2} autocomplete="new-password" autocapitalize="off" spellcheck="false" maxlength={MAX} />
        {#if mismatch}<span class="err" role="alert">Parolalar aynı değil.</span>{/if}
      </div>
      <label class="show"><input type="checkbox" class="check" bind:checked={show} /> Parolayı göster</label>
      <div class="meter">
        <div class="track"><div class="fill" class:warn={strength.warn} style:transform="scaleX({pw ? strength.w / 100 : 0})"></div></div>
        <span class="hint" aria-live="polite">Parola gücü: {pw ? strength.t : "-"}</span>
      </div>
      <p class="hint">Dosya bu parolayla şifrelenir. Parolayı unutursanız yedek açılamaz; bir yere not edin.</p>
      {#if error}<p class="err" role="alert">{error}</p>{/if}
      <button type="button" class="btn small big" disabled={!canSave} onclick={backup}>Şifreli yedeği kaydet / paylaş</button>
    </section>

    <section class="card box">
      <h2>Yedekten geri yükle</h2>
      <p class="hint">Yeni telefona geçtiyseniz ya da diğer ebeveynin kayıtlarını almak istiyorsanız .asitakvimi dosyasını seçin.</p>
      <button type="button" class="btn outline" onclick={() => (step = "confirm")}>Dosya seç</button>
    </section>

    <p class="foot2">Telefonun otomatik bulut yedeği bu uygulama için kapalıdır. Yedek yalnızca sizin seçtiğiniz yere gider.</p>
  </div>
</main>

<Modal open={step !== "none"} title={step === "confirm" ? "Mevcut veriler silinsin mi?" : "Yedek parolası"} onclose={closeRestore}>
  {#if step === "confirm"}
    <div class="warncard"><Icon name="warning" size={22} />
      <p>Geri yüklerseniz bu telefondaki mevcut tüm veriler (çocuklar, aşı kayıtları, ayarlar) silinip yedektekilerle değiştirilecek. Bu işlem geri alınamaz.</p>
    </div>
    <div class="mbtns">
      <button type="button" class="btn outline" onclick={closeRestore}>Vazgeç</button>
      <button type="button" class="btn danger solid" onclick={() => (step = "password")}>Devam et</button>
    </div>
  {:else}
    <form onsubmit={(e) => { e.preventDefault(); void restore(); }}>
      <div class="field">
        <label for="rp">Yedek dosyasının parolası</label>
        <input id="rp" class="input" type="password" bind:value={rpw} autocomplete="current-password" autocapitalize="off" spellcheck="false" maxlength={MAX} />
      </div>
      {#if rerr}<p class="err gap" role="alert">{rerr}</p>{/if}
      <div class="mbtns">
        <button type="button" class="btn outline" onclick={closeRestore} disabled={rbusy}>Vazgeç</button>
        <button type="submit" class="btn danger solid" disabled={rbusy}>Dosya seç ve geri yükle</button>
      </div>
    </form>
  {/if}
</Modal>

<style>
  .body { gap: 18px; padding-bottom: calc(env(safe-area-inset-bottom, 0px) + 28px); }
  header { display: flex; align-items: center; gap: 12px; }
  h1 { font-weight: 800; font-size: 20px; }
  .box { border-radius: 20px; padding: 18px; display: flex; flex-direction: column; gap: 14px; }
  h2 { font-weight: 700; font-size: 17px; }
  .box .input { height: 50px; }
  .show { display: flex; align-items: center; gap: 10px; font-size: 14px; min-height: 44px; }
  .meter { display: flex; flex-direction: column; gap: 6px; }
  .track { height: 6px; border-radius: 3px; background: var(--track); overflow: hidden; }
  .fill { height: 6px; width: 100%; transform-origin: left center; background: var(--primary-solid); transition: transform 200ms cubic-bezier(0.16, 1, 0.3, 1); }
  .fill.warn { background: var(--amber); }
  .big { height: 54px; font-family: var(--font-head); font-size: 16px; font-weight: 700; border-radius: 999px; }
  .foot2 { margin-top: auto; font-size: 12px; line-height: 1.5; color: var(--text-2); text-align: center; }
  .mbtns { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; margin-top: 16px; }
  .mbtns .btn { height: auto; min-height: 50px; padding: 8px; font-size: 15px; }
  .solid { background: var(--danger-solid); color: var(--on-danger); border-color: transparent; }
  .gap { margin-top: 10px; }
</style>
