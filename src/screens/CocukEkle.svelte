<script lang="ts">
  import { family } from "../lib/family.svelte";
  import { untrack } from "svelte";
  import { api, type Gender } from "../lib/api";
  import { errorText, t, type MessageKey } from "../lib/i18n.svelte";
  import { countryName, groupCountries } from "../lib/catalog-i18n";
  import { ageDetail, isValidISO } from "../lib/date";
  import { app, childById, dosesOf, refresh, ROLE_LABELS } from "../lib/state.svelte";
  import { goBack, replace } from "../lib/router.svelte";
  import { showToast } from "../lib/toast.svelte";
  import Avatar from "../components/Avatar.svelte";
  import BackButton from "../components/BackButton.svelte";
  import Icon from "../components/Icon.svelte";
  import DatePick from "../components/DatePick.svelte";
  import Hint from "../components/Hint.svelte";
  import Modal from "../components/Modal.svelte";
  import { acquirePages, profileSrc, removeProfile, setProfileFromPage } from "../lib/photos.svelte";
  import { NativeUnavailableError, type NativePage } from "../lib/native";

  interface Props { editId?: number }
  let { editId }: Props = $props();

  const editing = $derived(editId !== undefined ? childById(editId) : undefined);
  const initial = untrack(() => editing); // yalnızca ilk değerler için; sonrasında form durumu kullanılır

  const COLORS: MessageKey[] = ["child.avatar.0", "child.avatar.1", "child.avatar.2", "child.avatar.3"];
  const GENDERS: { v: Gender; label: MessageKey }[] = [
    { v: "k", label: "child.gender.k" },
    { v: "e", label: "child.gender.e" },
  ];

  let name = $state(initial?.name ?? "");
  let birth = $state(initial?.birth_date ?? "");
  let gender = $state<Gender>(initial?.gender ?? null);
  let color = $state(initial ? ((initial.color % 4) + 4) % 4 : app.children.length % 4);
  let doctorId = $state<number | null>(initial?.doctor_id ?? null);
  let country = $state(initial?.country ?? "TR");
  const countryGroups = $derived(groupCountries(app.catalog?.ulkeler ?? []));
  let error = $state("");
  let busy = $state(false);
  let confirmDelete = $state(false);

  // Profil fotoğrafı: düzenlemede hemen uygulanır; yeni çocukta kayıttan sonra eklenir.
  let pendingPage = $state<NativePage | null>(null);
  let photoBusy = $state(false);
  const hasPhoto = $derived(editId !== undefined && profileSrc(editId) !== undefined);
  async function usePhoto() {
    if (photoBusy) return;
    photoBusy = true;
    try {
      const pages = await acquirePages("pick");
      if (pages.length === 0) return;
      if (editing) {
        await setProfileFromPage(editing.id, pages[0]);
        showToast(t("photo.profile.done"));
      } else pendingPage = pages[0];
    } catch (e) {
      showToast(e instanceof NativeUnavailableError ? t("photo.unavailable") : errorText(e), "error");
    } finally {
      photoBusy = false;
    }
  }
  async function dropPhoto() {
    if (photoBusy) return;
    photoBusy = true;
    try {
      if (editing) await removeProfile(editing.id);
      pendingPage = null;
    } catch (e) {
      showToast(errorText(e), "error");
    } finally {
      photoBusy = false;
    }
  }

  const hint = $derived(birth && isValidISO(birth) && birth <= app.today ? ageDetail(birth, app.today) : "");

  function validate(): string {
    const n = name.trim();
    if (n.length < 1) return t("child.err.nameRequired");
    if (Array.from(n).length > 60) return t("child.err.nameLong", { max: 60 });
    if (!birth || !isValidISO(birth)) return t("child.err.birthInvalid");
    if (birth > app.today) return t("child.err.birthFuture");
    if (gender !== "k" && gender !== "e") return t("child.err.genderRequired");
    return "";
  }

  async function submit(ev: SubmitEvent) {
    ev.preventDefault();
    if (busy) return;
    error = validate();
    if (error) return;
    busy = true;
    try {
      const input = { name: name.trim(), birth_date: birth, gender, color, photo_path: editing?.photo_path ?? null, country };
      if (editing) {
        await api.updateChild(editing.id, input);
        if (doctorId !== (editing.doctor_id ?? null)) await api.setChildDoctor(editing.id, doctorId);
        await refresh();
        showToast(t("child.saved"));
        goBack(`/cocuk/${editing.id}`);
      } else {
        const child = await api.addChild(input, false);
        if (pendingPage) {
          try { await setProfileFromPage(child.id, pendingPage); } catch (e) { showToast(errorText(e), "error"); }
        }
        if (doctorId !== null) {
          try {
            await api.setChildDoctor(child.id, doctorId);
          } catch (e) {
            showToast(t("child.doctorFail", { error: errorText(e) }), "error");
          }
        }
        await refresh();
        const hasPast = dosesOf(child.id).some((d) => d.due_date <= app.today);
        replace(hasPast ? `/gecmis/${child.id}` : !app.onboardingDone ? `/izin/${child.id}` : `/cocuk/${child.id}`);
      }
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
      await api.deleteChild(editing.id);
      confirmDelete = false;
      await refresh();
      showToast(t("child.deleted"));
      replace("/bugun");
    } catch (e) {
      confirmDelete = false;
      error = errorText(e);
    } finally {
      busy = false;
    }
  }

  const backTo = $derived(editing ? `/cocuk/${editing.id}` : app.children.length > 0 ? "/bugun" : "/gizlilik");
</script>

<main class="screen">
  <form class="scroll pad24 body" onsubmit={submit} novalidate>
    <header>
      <BackButton fallback={backTo} />
      <h1>{editing ? t("child.editTitle") : t("child.addTitle")}</h1>
    </header>

    {#if !editing && app.children.length === 0}<Hint id="hint.firstChild" />{/if}

    <div class="who">
      <Avatar name={name} color={color} size={76} childId={editId} />
      <div class="pick">
        <span class="hint" id="renk-lbl">{t("child.pickPortrait")}</span>
        <div class="swatches" role="group" aria-labelledby="renk-lbl">
          {#each COLORS as key, i (key)}
            <button
              type="button" class="sw" class:sel={color === i} aria-pressed={color === i}
              aria-label={t("child.avatarAria", { label: t(key) })} onclick={() => (color = i)}
            ><Avatar name={name} color={i} size={36} /></button>
          {/each}
        </div>
      </div>
    </div>

    <div class="field photo">
      <div class="pbtns">
        <button type="button" class="btn small outline" disabled={photoBusy} onclick={usePhoto}>{t("photo.profile.use")}</button>
        {#if hasPhoto || pendingPage}
          <button type="button" class="btn small danger" disabled={photoBusy} onclick={dropPhoto}>{t("photo.profile.remove")}</button>
        {/if}
      </div>
      {#if pendingPage}<span class="hint">{t("photo.profile.pending")}</span>{/if}
      <span class="hint">{t("photo.profile.hint")}</span>
    </div>

    <div class="field">
      <label for="ad">{t("child.name")}</label>
      <input id="ad" class="input" type="text" bind:value={name} placeholder={t("child.namePh")} maxlength="60" autocomplete="off" enterkeyhint="next" />
    </div>

    <div class="field">
      <span class="lbl" id="dt-l">{t("child.birth")}</span>
      <DatePick bind:value={birth} max={app.today} min="1900-01-01" label={t("child.birth")} />
      {#if hint}<span class="hint" aria-live="polite">{hint}</span>{/if}
      {#if editing}<span class="hint">{t("child.birthChangeHint")}</span>{/if}
    </div>

    <fieldset>
      <legend class="lbl">{t("child.gender")}</legend>
      <div class="genders">
        {#each GENDERS as g (g.label)}
          <button type="button" class="g" aria-pressed={gender === g.v} onclick={() => (gender = g.v)}>{t(g.label)}</button>
        {/each}
      </div>
    </fieldset>

    {#if countryGroups.length > 1 || country !== "TR"}
      <div class="field">
        <label for="ulke">{t("child.country")}</label>
        <select id="ulke" class="input" bind:value={country}>
          {#each countryGroups as g (g.region)}
            <optgroup label={t(`region.${g.region}` as MessageKey)}>
              {#each g.countries as c (c.ulke)}<option value={c.ulke}>{countryName(c)}</option>{/each}
            </optgroup>
          {/each}
        </select>
        <span class="hint">{editing && country !== editing.country ? t("child.countryChange") : t("child.countryHint")}</span>
      </div>
    {/if}

    <div class="field">
      <label for="dr">{t("child.doctor")} <span class="opt">{t("common.optional")}</span></label>
      <select id="dr" class="input" bind:value={doctorId}>
        <option value={null}>{t("child.noDoctor")}</option>
        {#each app.contacts as c (c.id)}
          <option value={c.id}>{c.name} · {ROLE_LABELS[c.role]}</option>
        {/each}
      </select>
      <a class="addlink" href="#/ayarlar/doktor-ekle"><Icon name="plus" size={16} stroke={2.2} />{t("child.addDoctor")}</a>
      <span class="hint">{t("child.doctorHint")}</span>
    </div>

    {#if !editing}
      <div class="info">
        <Icon name="calendarCheck" size={22} />
        <span>{t("child.autoCalc")}</span>
      </div>
    {/if}

    {#if error}<p class="err" role="alert">{error}</p>{/if}

    <div class="actions">
      <button type="submit" class="btn" disabled={busy}>{editing ? t("common.save") : t("child.create")}</button>
      {#if editing}
        <button type="button" class="btn danger" onclick={() => (confirmDelete = true)}>
          <Icon name="trash" size={18} />{t("child.delete")}
        </button>
      {/if}
    </div>
  </form>
</main>

<Modal open={confirmDelete} title={t("child.deleteTitle")} onclose={() => (confirmDelete = false)}>
  <p class="mtext">
    {t("child.deleteText", { name: editing?.name ?? "", count: dosesOf(editing?.id ?? -1).length })}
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
  .who { display: flex; align-items: center; gap: 16px; }
  .pbtns { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
  .pbtns .btn { padding: 0 8px; }
  .pick { display: flex; flex-direction: column; gap: 4px; }
  .swatches { display: flex; gap: 4px; }
  .sw { width: 44px; height: 44px; border: 0; background: transparent; padding: 0; display: flex; align-items: center; justify-content: center; }
  .sw :global(svg) { border-radius: 50%; outline: 2.5px solid transparent; outline-offset: 2px; }
  .sel :global(svg) { outline-color: var(--primary); }
  .addlink { display: inline-flex; align-items: center; gap: 6px; min-height: 44px; color: var(--primary); font-weight: 600; font-size: 15px; text-decoration: none; align-self: flex-start; }
  .opt { font-weight: 400; color: var(--text-2); }
  fieldset { display: flex; flex-direction: column; gap: 8px; }
  legend.lbl { margin-bottom: 8px; }
  .genders { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; }
  .g { height: 46px; border-radius: 12px; border: 1px solid var(--line-strong); background: var(--card); font-size: 14px; font-weight: 600; }
  .g[aria-pressed="true"] { background: var(--primary-solid); border-color: var(--primary-solid); color: var(--on-primary); }
  .info { display: flex; gap: 12px; align-items: center; background: var(--primary-soft); border-radius: 16px; padding: 14px 16px; color: var(--primary-ink); font-size: 14px; line-height: 1.4; }
  .info :global(svg) { color: var(--primary); flex-shrink: 0; }
  .actions { margin-top: auto; display: flex; flex-direction: column; gap: 12px; }
  .mtext { font-size: 15px; line-height: 1.5; color: var(--text-2); margin-bottom: 18px; }
  .mbtns { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
  .mbtns .btn { height: 50px; font-size: 15px; }
  .solid { background: var(--danger-solid); color: var(--on-danger); border-color: transparent; }
</style>
