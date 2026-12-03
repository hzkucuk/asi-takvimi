<script lang="ts">
  import { untrack } from "svelte";
  import { api, errorMessage, type Gender } from "../lib/api";
  import { ageDetail, isValidISO, initialOf } from "../lib/date";
  import { app, childById, dosesOf, refresh, ROLE_LABELS } from "../lib/state.svelte";
  import { goBack, replace } from "../lib/router.svelte";
  import { showToast } from "../lib/toast.svelte";
  import BackButton from "../components/BackButton.svelte";
  import Icon from "../components/Icon.svelte";
  import Modal from "../components/Modal.svelte";

  interface Props { editId?: number }
  let { editId }: Props = $props();

  const editing = $derived(editId !== undefined ? childById(editId) : undefined);
  const initial = untrack(() => editing); // yalnızca ilk değerler için; sonrasında form durumu kullanılır

  const COLORS = ["Yeşil", "Şeftali", "Mavi", "Lila"];
  const GENDERS: { v: Gender; label: string }[] = [
    { v: "k", label: "Kız" },
    { v: "e", label: "Erkek" },
    { v: null, label: "Belirtme" },
  ];

  let name = $state(initial?.name ?? "");
  let birth = $state(initial?.birth_date ?? "");
  let gender = $state<Gender>(initial?.gender ?? null);
  let color = $state(initial ? ((initial.color % 4) + 4) % 4 : app.children.length % 4);
  let doctorId = $state<number | null>(initial?.doctor_id ?? null);
  let error = $state("");
  let busy = $state(false);
  let confirmDelete = $state(false);

  const hint = $derived(birth && isValidISO(birth) && birth <= app.today ? ageDetail(birth, app.today) : "");

  function validate(): string {
    const n = name.trim();
    if (n.length < 1) return "Lütfen çocuğun adını yazın.";
    if (Array.from(n).length > 60) return "Ad en fazla 60 karakter olabilir.";
    if (!birth || !isValidISO(birth)) return "Lütfen geçerli bir doğum tarihi seçin.";
    if (birth > app.today) return "Doğum tarihi gelecekte olamaz.";
    return "";
  }

  async function submit(ev: SubmitEvent) {
    ev.preventDefault();
    if (busy) return;
    error = validate();
    if (error) return;
    busy = true;
    try {
      const input = { name: name.trim(), birth_date: birth, gender, color, photo_path: editing?.photo_path ?? null };
      if (editing) {
        await api.updateChild(editing.id, input);
        if (doctorId !== (editing.doctor_id ?? null)) await api.setChildDoctor(editing.id, doctorId);
        await refresh();
        showToast("Değişiklikler kaydedildi.");
        goBack(`/cocuk/${editing.id}`);
      } else {
        const child = await api.addChild(input, false);
        if (doctorId !== null) {
          try {
            await api.setChildDoctor(child.id, doctorId);
          } catch (e) {
            showToast(`Çocuk eklendi ancak doktor kaydedilemedi: ${errorMessage(e)}`, "error");
          }
        }
        await refresh();
        const hasPast = dosesOf(child.id).some((d) => d.due_date <= app.today);
        replace(hasPast ? `/gecmis/${child.id}` : !app.onboardingDone ? `/izin/${child.id}` : `/cocuk/${child.id}`);
      }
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
      await api.deleteChild(editing.id);
      confirmDelete = false;
      await refresh();
      showToast("Çocuk silindi.");
      replace("/bugun");
    } catch (e) {
      confirmDelete = false;
      error = errorMessage(e);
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
      <h1>{editing ? "Bilgileri düzenle" : "Çocuğunuzu ekleyin"}</h1>
    </header>

    <div class="who">
      <span class="avatar av{color}" aria-hidden="true">{initialOf(name)}</span>
      <div class="pick">
        <span class="hint" id="renk-lbl">Renk seçin</span>
        <div class="swatches" role="group" aria-labelledby="renk-lbl">
          {#each COLORS as label, i (label)}
            <button
              type="button" class="sw" class:sel={color === i} aria-pressed={color === i}
              aria-label="{label} renk" onclick={() => (color = i)}
            ><span class="dotc dot{i}"></span></button>
          {/each}
        </div>
      </div>
    </div>

    <div class="field">
      <label for="ad">Adı</label>
      <input id="ad" class="input" type="text" bind:value={name} placeholder="Örn. Defne" maxlength="60" autocomplete="off" enterkeyhint="next" />
    </div>

    <div class="field">
      <label for="dt">Doğum tarihi</label>
      <input id="dt" class="input" type="date" bind:value={birth} max={app.today} min="1900-01-01" />
      {#if hint}<span class="hint" aria-live="polite">{hint}</span>{/if}
      {#if editing}<span class="hint">Doğum tarihi değişirse yapılmamış aşıların tarihleri yeniden hesaplanır.</span>{/if}
    </div>

    <fieldset>
      <legend class="lbl">Cinsiyet <span class="opt">(isteğe bağlı)</span></legend>
      <div class="genders">
        {#each GENDERS as g (g.label)}
          <button type="button" class="g" aria-pressed={gender === g.v} onclick={() => (gender = g.v)}>{g.label}</button>
        {/each}
      </div>
    </fieldset>

    <div class="field">
      <label for="dr">Doktoru / aile hekimi <span class="opt">(isteğe bağlı)</span></label>
      <select id="dr" class="input" bind:value={doctorId}>
        <option value={null}>Yok</option>
        {#each app.contacts as c (c.id)}
          <option value={c.id}>{c.name} · {ROLE_LABELS[c.role]}</option>
        {/each}
      </select>
      <a class="addlink" href="#/ayarlar/doktor-ekle"><Icon name="plus" size={16} stroke={2.2} />Yeni doktor ekle</a>
      <span class="hint">Yeni doktor eklemeden önce bu formu kaydetmeniz önerilir; ayrılırsanız yazdıklarınız silinir.</span>
    </div>

    {#if !editing}
      <div class="info">
        <Icon name="calendarCheck" size={22} />
        <span>Güncel Bakanlık takvimine göre tüm aşı tarihleri otomatik hesaplanacak.</span>
      </div>
    {/if}

    {#if error}<p class="err" role="alert">{error}</p>{/if}

    <div class="actions">
      <button type="submit" class="btn" disabled={busy}>{editing ? "Kaydet" : "Takvimi oluştur"}</button>
      {#if editing}
        <button type="button" class="btn danger" onclick={() => (confirmDelete = true)}>
          <Icon name="trash" size={18} />Çocuğu sil
        </button>
      {/if}
    </div>
  </form>
</main>

<Modal open={confirmDelete} title="Çocuk silinsin mi?" onclose={() => (confirmDelete = false)}>
  <p class="mtext">
    {editing?.name} ve tüm aşı kayıtları bu telefondan kalıcı olarak silinecek
    ({dosesOf(editing?.id ?? -1).length} doz). Bu işlem geri alınamaz.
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
  .who { display: flex; align-items: center; gap: 16px; }
  .avatar { width: 76px; height: 76px; border-radius: 50%; display: flex; align-items: center; justify-content: center; font-family: var(--font-head); font-weight: 800; font-size: 30px; flex-shrink: 0; }
  .av0 { background: var(--av0-bg); color: var(--av0-fg); }
  .av1 { background: var(--av1-bg); color: var(--av1-fg); }
  .av2 { background: var(--av2-bg); color: var(--av2-fg); }
  .av3 { background: var(--av3-bg); color: var(--av3-fg); }
  .pick { display: flex; flex-direction: column; gap: 4px; }
  .swatches { display: flex; gap: 4px; }
  .sw { width: 44px; height: 44px; border: 0; background: transparent; padding: 0; display: flex; align-items: center; justify-content: center; }
  .dotc { width: 32px; height: 32px; border-radius: 50%; border: 2px solid transparent; }
  .sel .dotc { border-color: var(--text); }
  .dot0 { background: var(--av0-bg); } .dot1 { background: var(--av1-bg); } .dot2 { background: var(--av2-bg); } .dot3 { background: var(--av3-bg); }
  .addlink { display: inline-flex; align-items: center; gap: 6px; min-height: 44px; color: var(--primary); font-weight: 600; font-size: 15px; text-decoration: none; align-self: flex-start; }
  .opt { font-weight: 400; color: var(--text-2); }
  fieldset { display: flex; flex-direction: column; gap: 8px; }
  legend.lbl { margin-bottom: 8px; }
  .genders { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; }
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
