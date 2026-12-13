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
  import { emailValid, phoneValid } from "../lib/phone";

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
  type Field = "name" | "phone" | "email" | "note";
  let errs = $state<Partial<Record<Field, string>>>({});
  const IDS: Record<Field, string> = { name: "dk-ad", phone: "dk-tel", email: "dk-mail", note: "dk-not" };
  let busy = $state(false);
  let confirmDelete = $state(false);

  const linked = $derived(editing ? app.children.filter((c) => c.doctor_id === editing.id).length : 0);
  const len = (s: string) => Array.from(s).length;

  /** Her alanın hatası kendi altında; hepsi birden gösterilir. Son denetim yine arka uçta. */
  function validate(): Partial<Record<Field, string>> {
    const out: Partial<Record<Field, string>> = {};
    const n = name.trim(), p = phone.trim(), m = email.trim();
    if (n.length < 1) out.name = t("contactForm.err.name");
    else if (len(n) > 80) out.name = t("contactForm.err.nameLong", { max: 80 });
    if (len(p) > 30) out.phone = t("contactForm.err.phone");
    else if (p && !phoneValid(p)) out.phone = t("contactForm.err.phoneBad");
    if (len(m) > 120) out.email = t("contactForm.err.email");
    else if (m && !emailValid(m)) out.email = t("contactForm.err.emailBad");
    if (len(note.trim()) > 200) out.note = t("contactForm.err.note", { max: 200 });
    return out;
  }

  /** Alan düzeltilince o alanın hatası hemen kalkar. */
  function clear(f: Field) {
    if (errs[f]) { const { [f]: _, ...rest } = errs; errs = rest; }
  }

  async function submit(ev: SubmitEvent) {
    ev.preventDefault();
    if (busy) return;
    error = "";
    errs = validate();
    const first = (Object.keys(IDS) as Field[]).find((f) => errs[f]);
    if (first) { document.getElementById(IDS[first])?.focus(); return; }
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
      <input id="dk-ad" class="input" type="text" bind:value={name} oninput={() => clear("name")} aria-invalid={errs.name ? "true" : undefined} aria-describedby={errs.name ? "dk-ad-e" : undefined} placeholder={t("contactForm.namePh")} maxlength="80" autocomplete="off" enterkeyhint="next" />
      {#if errs.name}<span id="dk-ad-e" class="err">{errs.name}</span>{/if}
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
      <input id="dk-tel" class="input" type="tel" dir="auto" inputmode="tel" autocomplete="tel" bind:value={phone} oninput={() => clear("phone")} aria-invalid={errs.phone ? "true" : undefined} aria-describedby={errs.phone ? "dk-tel-e" : undefined} placeholder="0532 123 45 67" maxlength="30" enterkeyhint="next" />
      {#if errs.phone}<span id="dk-tel-e" class="err">{errs.phone}</span>{:else}<span class="hint">{t("contactForm.phoneHint")}</span>{/if}
    </div>

    <div class="field">
      <label for="dk-mail">{t("contactForm.email")} <span class="opt">{t("common.optional")}</span></label>
      <input id="dk-mail" class="input" type="email" dir="auto" inputmode="email" autocomplete="email" bind:value={email} oninput={() => clear("email")} aria-invalid={errs.email ? "true" : undefined} aria-describedby={errs.email ? "dk-mail-e" : undefined} placeholder={t("contactForm.emailPh")} maxlength="120" enterkeyhint="next" />
      {#if errs.email}<span id="dk-mail-e" class="err">{errs.email}</span>{/if}
    </div>

    <div class="field">
      <label for="dk-not">{t("contactForm.note")} <span class="opt">{t("common.optional")}</span></label>
      <textarea id="dk-not" class="input" rows="3" bind:value={note} oninput={() => clear("note")} aria-invalid={errs.note ? "true" : undefined} maxlength="200" placeholder={t("contactForm.notePh")}></textarea>
      {#if errs.note}<span class="err">{errs.note}</span>{:else}<span class="hint">{len(note)}/200</span>{/if}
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
    {#if family.status?.in_family}{" "}{t("family.deleteNote")}{/if}
  </p>
  <div class="mbtns">
    <button type="button" class="btn outline" onclick={() => (confirmDelete = false)}>{t("common.cancel")}</button>
    <button type="button" class="btn danger solid" disabled={busy} onclick={remove}>{t("common.delete")}</button>
  </div>
</Modal>

<style>
  .body { gap: 22px; padding-bottom: calc(var(--inset-bottom) + 28px); }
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
