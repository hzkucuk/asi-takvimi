<script lang="ts">
  import { untrack } from "svelte";
  import { api, errorMessage, type ContactRole } from "../lib/api";
  import { app, contactById, refresh, refreshContacts } from "../lib/state.svelte";
  import { goBack, replace } from "../lib/router.svelte";
  import { showToast } from "../lib/toast.svelte";
  import BackButton from "../components/BackButton.svelte";
  import Icon from "../components/Icon.svelte";
  import Modal from "../components/Modal.svelte";

  interface Props { editId?: number | null }
  let { editId = null }: Props = $props();

  const editing = $derived(contactById(editId));
  const initial = untrack(() => editing);

  const ROLES: { v: ContactRole; label: string }[] = [
    { v: "aile_hekimi", label: "Aile hekimi" },
    { v: "cocuk_doktoru", label: "Çocuk doktoru" },
    { v: "diger", label: "Diğer" },
  ];

  let name = $state(initial?.name ?? "");
  let role = $state<ContactRole>(initial?.role ?? "aile_hekimi");
  let phone = $state(initial?.phone ?? "");
  let email = $state(initial?.email ?? "");
  let note = $state(initial?.note ?? "");
  let error = $state("");
  let busy = $state(false);
  let confirmDelete = $state(false);

  const linked = $derived(editing ? app.children.filter((c) => c.doctor_id === editing.id).length : 0);
  const len = (s: string) => Array.from(s).length;

  function validate(): string {
    const n = name.trim();
    if (n.length < 1) return "Lütfen kişinin adını yazın.";
    if (len(n) > 80) return "Ad en fazla 80 karakter olabilir.";
    if (len(phone.trim()) > 30) return "Telefon numarası çok uzun.";
    if (len(email.trim()) > 120) return "E-posta adresi çok uzun.";
    if (len(note.trim()) > 200) return "Not en fazla 200 karakter olabilir.";
    return "";
  }

  async function submit(ev: SubmitEvent) {
    ev.preventDefault();
    if (busy) return;
    error = validate();
    if (error) return;
    busy = true;
    try {
      const input = {
        name: name.trim(), role,
        phone: phone.trim() || null, email: email.trim() || null, note: note.trim() || null,
      };
      if (editing) await api.updateContact(editing.id, input);
      else await api.addContact(input);
      await refreshContacts();
      showToast(editing ? "Değişiklikler kaydedildi." : "Kişi eklendi.");
      goBack("/ayarlar/doktorlar");
    } catch (e) {
      error = errorMessage(e);
    } finally {
      busy = false;
    }
  }

  async function remove() {
    if (!editing || busy) return;
    busy = true;
    try {
      await api.deleteContact(editing.id);
      confirmDelete = false;
      await Promise.all([refreshContacts(), refresh()]); // çocukların doctor_id alanı da değişti
      showToast("Kişi silindi.");
      replace("/ayarlar/doktorlar");
    } catch (e) {
      confirmDelete = false;
      error = errorMessage(e);
    } finally {
      busy = false;
    }
  }
</script>

<main class="screen">
  <form class="scroll pad24 body" onsubmit={submit} novalidate>
    <header>
      <BackButton fallback="/ayarlar/doktorlar" />
      <h1>{editing ? "Kişiyi düzenle" : "Doktor ekle"}</h1>
    </header>

    <div class="field">
      <label for="dk-ad">Adı</label>
      <input id="dk-ad" class="input" type="text" bind:value={name} placeholder="Örn. Dr. Ayşe Yılmaz" maxlength="80" autocomplete="off" enterkeyhint="next" />
    </div>

    <fieldset>
      <legend class="lbl">Görevi</legend>
      <div class="seg roles" role="radiogroup" aria-label="Görevi">
        {#each ROLES as r (r.v)}
          <button type="button" role="radio" aria-checked={role === r.v} onclick={() => (role = r.v)}>{r.label}</button>
        {/each}
      </div>
    </fieldset>

    <div class="field">
      <label for="dk-tel">Telefon <span class="opt">(isteğe bağlı)</span></label>
      <input id="dk-tel" class="input" type="tel" inputmode="tel" autocomplete="tel" bind:value={phone} placeholder="0532 123 45 67" maxlength="30" enterkeyhint="next" />
      <span class="hint">Arama ve WhatsApp için gerekir.</span>
    </div>

    <div class="field">
      <label for="dk-mail">E-posta <span class="opt">(isteğe bağlı)</span></label>
      <input id="dk-mail" class="input" type="email" inputmode="email" autocomplete="email" bind:value={email} placeholder="ornek@eposta.com" maxlength="120" enterkeyhint="next" />
    </div>

    <div class="field">
      <label for="dk-not">Not <span class="opt">(isteğe bağlı)</span></label>
      <textarea id="dk-not" class="input" rows="3" bind:value={note} maxlength="200" placeholder="Örn. Pazartesi–Cuma 09:00–17:00"></textarea>
      <span class="hint">{len(note)}/200</span>
    </div>

    {#if error}<p class="err" role="alert">{error}</p>{/if}

    <div class="actions">
      <button type="submit" class="btn" disabled={busy}>Kaydet</button>
      {#if editing}
        <button type="button" class="btn danger" onclick={() => (confirmDelete = true)}>
          <Icon name="trash" size={18} />Kişiyi sil
        </button>
      {/if}
    </div>
  </form>
</main>

<Modal open={confirmDelete} title="Kişi silinsin mi?" onclose={() => (confirmDelete = false)}>
  <p class="mtext">
    {editing?.name} silinecek. Bu kişiye bağlı çocuklardan doktor bilgisi kaldırılır{linked > 0 ? ` (${linked} çocuk)` : ""}.
  </p>
  <div class="mbtns">
    <button type="button" class="btn outline" onclick={() => (confirmDelete = false)}>Vazgeç</button>
    <button type="button" class="btn danger solid" disabled={busy} onclick={remove}>Sil</button>
  </div>
</Modal>

<style>
  .body { gap: 22px; padding-bottom: calc(env(safe-area-inset-bottom, 0px) + 28px); }
  header { display: flex; align-items: center; gap: 12px; }
  h1 { font-weight: 800; font-size: 20px; }
  .opt { font-weight: 400; color: var(--text-2); }
  fieldset { display: flex; flex-direction: column; gap: 8px; }
  legend.lbl { margin-bottom: 8px; }
  .roles { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .roles button { min-height: 46px; }
  .roles button[aria-checked="true"] { background: var(--primary-solid); color: var(--on-primary); }
  .actions { margin-top: auto; display: flex; flex-direction: column; gap: 12px; }
  .mtext { font-size: 15px; line-height: 1.5; color: var(--text-2); margin-bottom: 18px; }
  .mbtns { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
  .mbtns .btn { height: 50px; font-size: 15px; }
  .solid { background: var(--danger-solid); color: var(--on-danger); border-color: transparent; }
</style>
