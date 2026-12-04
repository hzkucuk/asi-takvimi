<script lang="ts">
  import { family } from "../lib/family.svelte";
  import { untrack } from "svelte";
  import { api, type ContactRole } from "../lib/api";
  import { errorText, t, type MessageKey } from "../lib/i18n.svelte";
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

  const ROLES: { v: ContactRole; label: MessageKey }[] = [
    { v: "aile_hekimi", label: "role.aile_hekimi" },
    { v: "cocuk_doktoru", label: "role.cocuk_doktoru" },
    { v: "diger", label: "role.diger" },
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
    if (n.length < 1) return t("contactForm.err.name");
    if (len(n) > 80) return t("contactForm.err.nameLong", { max: 80 });
    if (len(phone.trim()) > 30) return t("contactForm.err.phone");
    if (len(email.trim()) > 120) return t("contactForm.err.email");
    if (len(note.trim()) > 200) return t("contactForm.err.note", { max: 200 });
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
      showToast(editing ? t("contactForm.saved") : t("contactForm.added"));
      goBack("/ayarlar/doktorlar");
    } catch (e) {
      error = errorText(e);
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
      showToast(t("contactForm.deleted"));
      replace("/ayarlar/doktorlar");
    } catch (e) {
      confirmDelete = false;
      error = errorText(e);
    } finally {
      busy = false;
    }
  }
</script>

<main class="screen">
  <form class="scroll pad24 body" onsubmit={submit} novalidate>
    <header>
      <BackButton fallback="/ayarlar/doktorlar" />
      <h1>{editing ? t("contactForm.editTitle") : t("contactForm.addTitle")}</h1>
    </header>

    <div class="field">
      <label for="dk-ad">{t("contactForm.name")}</label>
      <input id="dk-ad" class="input" type="text" bind:value={name} placeholder={t("contactForm.namePh")} maxlength="80" autocomplete="off" enterkeyhint="next" />
    </div>

    <fieldset>
      <legend class="lbl">{t("contactForm.role")}</legend>
      <div class="seg roles" role="radiogroup" aria-label={t("contactForm.role")}>
        {#each ROLES as r (r.v)}
          <button type="button" role="radio" aria-checked={role === r.v} onclick={() => (role = r.v)}>{t(r.label)}</button>
        {/each}
      </div>
    </fieldset>

    <div class="field">
      <label for="dk-tel">{t("contactForm.phone")} <span class="opt">{t("common.optional")}</span></label>
      <input id="dk-tel" class="input" type="tel" dir="auto" inputmode="tel" autocomplete="tel" bind:value={phone} placeholder="0532 123 45 67" maxlength="30" enterkeyhint="next" />
      <span class="hint">{t("contactForm.phoneHint")}</span>
    </div>

    <div class="field">
      <label for="dk-mail">{t("contactForm.email")} <span class="opt">{t("common.optional")}</span></label>
      <input id="dk-mail" class="input" type="email" dir="auto" inputmode="email" autocomplete="email" bind:value={email} placeholder={t("contactForm.emailPh")} maxlength="120" enterkeyhint="next" />
    </div>

    <div class="field">
      <label for="dk-not">{t("contactForm.note")} <span class="opt">{t("common.optional")}</span></label>
      <textarea id="dk-not" class="input" rows="3" bind:value={note} maxlength="200" placeholder={t("contactForm.notePh")}></textarea>
      <span class="hint">{len(note)}/200</span>
    </div>

    {#if error}<p class="err" role="alert">{error}</p>{/if}

    <div class="actions">
      <button type="submit" class="btn" disabled={busy}>{t("common.save")}</button>
      {#if editing}
        <button type="button" class="btn danger" onclick={() => (confirmDelete = true)}>
          <Icon name="trash" size={18} />{t("contactForm.delete")}
        </button>
      {/if}
    </div>
  </form>
</main>

<Modal open={confirmDelete} title={t("contactForm.deleteTitle")} onclose={() => (confirmDelete = false)}>
  <p class="mtext">
    {linked > 0 ? t("contactForm.deleteTextLinked", { name: editing?.name ?? "", count: linked }) : t("contactForm.deleteText", { name: editing?.name ?? "" })}
    {#if family.status?.in_family} {t("family.deleteNote")}{/if}
  </p>
  <div class="mbtns">
    <button type="button" class="btn outline" onclick={() => (confirmDelete = false)}>{t("common.cancel")}</button>
    <button type="button" class="btn danger solid" disabled={busy} onclick={remove}>{t("common.delete")}</button>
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
