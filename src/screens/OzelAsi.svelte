<script lang="ts">
  import { untrack } from "svelte";
  import { api, errorMessage } from "../lib/api";
  import { addDays, addMonths, formatShort, isValidISO } from "../lib/date";
  import { INTERVALS } from "../lib/schedule";
  import { app, refresh } from "../lib/state.svelte";
  import { goBack } from "../lib/router.svelte";
  import { showToast } from "../lib/toast.svelte";
  import BackButton from "../components/BackButton.svelte";

  interface Props { childId: number | null }
  let { childId }: Props = $props();

  const NAME_MAX = 60;
  const suggestions = $derived(app.catalog?.ozel_oneriler ?? []);

  let picked = $state<number | null>(untrack(() => childId) ?? app.children[0]?.id ?? null);
  const child = $derived(app.children.find((c) => c.id === picked));

  let chip = $state<number>(-1); // -1: Diğer
  let name = $state("");
  let count = $state(2);
  let intervalId = $state("8w");
  let first = $state(app.today);
  let busy = $state(false);
  let error = $state("");

  const interval = $derived(INTERVALS.find((i) => i.id === intervalId) ?? INTERVALS[1]);
  const dates = $derived.by(() => {
    if (!isValidISO(first)) return [];
    return Array.from({ length: count }, (_, i) =>
      interval.kind === "weeks" ? addDays(first, i * interval.n * 7) : addMonths(first, i * interval.n),
    );
  });
  const note = $derived(chip >= 0 ? suggestions[chip]?.not : "");

  function pick(i: number) {
    chip = i;
    name = i >= 0 ? suggestions[i].ad.slice(0, NAME_MAX) : "";
  }

  function label(i: number): string {
    return count === 1 ? "Tek doz" : `${i + 1}. doz`;
  }

  async function submit(ev: SubmitEvent) {
    ev.preventDefault();
    if (busy || picked === null) return;
    const n = name.trim();
    if (!n) return void (error = "Lütfen aşının adını yazın.");
    if (Array.from(n).length > NAME_MAX) return void (error = `Ad en fazla ${NAME_MAX} karakter olabilir.`);
    if (!isValidISO(first)) return void (error = "Lütfen ilk doz tarihini seçin.");
    error = "";
    busy = true;
    let added = 0;
    try {
      for (let i = 0; i < dates.length; i++) {
        await api.addCustomDose(picked, { name: n, dose_label: label(i), due_date: dates[i], note: null });
        added++;
      }
      await refresh();
      showToast("Takvime eklendi.");
      goBack(`/cocuk/${picked}`);
    } catch (e) {
      error = added > 0 ? `${added} doz eklendi, kalanı eklenemedi: ${errorMessage(e)}` : errorMessage(e);
      if (added > 0) await refresh().catch(() => {});
    } finally {
      busy = false;
    }
  }
</script>

<main class="screen">
  <form class="scroll body" onsubmit={submit} novalidate>
    <header>
      <BackButton fallback={picked !== null ? `/cocuk/${picked}` : "/rehber"} />
      <div class="ht">
        <h1>Özel aşı ekle</h1>
        {#if child}<span>{child.name}</span>{/if}
      </div>
    </header>

    {#if app.children.length === 0}
      <p class="hint">Özel aşı eklemek için önce bir çocuk ekleyin.</p>
      <a class="btn" href="#/cocuk-ekle">Çocuk ekle</a>
    {:else}
      {#if app.children.length > 1}
        <div class="field">
          <label for="oc">Çocuk</label>
          <select id="oc" class="input" bind:value={picked}>
            {#each app.children as c (c.id)}<option value={c.id}>{c.name}</option>{/each}
          </select>
        </div>
      {/if}

      <fieldset>
        <legend class="lbl">Hangi aşı?</legend>
        <div class="chips">
          {#each suggestions as s, i (s.ad)}
            <button type="button" class="chip" aria-pressed={chip === i} onclick={() => pick(i)}>{s.ad.split(" (")[0]}</button>
          {/each}
          <button type="button" class="chip" aria-pressed={chip === -1} onclick={() => pick(-1)}>Diğer</button>
        </div>
        {#if note}<p class="hint note">{note}</p>{/if}
      </fieldset>

      <div class="field">
        <label for="on">Aşının adı</label>
        <input id="on" class="input" type="text" bind:value={name} maxlength={NAME_MAX} placeholder="Örn. Rotavirüs aşısı" autocomplete="off" />
      </div>

      <div class="two">
        <div class="field">
          <span class="lbl" id="dz">Doz sayısı</span>
          <div class="step" role="group" aria-labelledby="dz">
            <button type="button" aria-label="Azalt" disabled={count <= 1} onclick={() => (count = Math.max(1, count - 1))}>−</button>
            <b aria-live="polite">{count}</b>
            <button type="button" aria-label="Artır" disabled={count >= 10} onclick={() => (count = Math.min(10, count + 1))}>+</button>
          </div>
        </div>
        <div class="field">
          <label for="ar">Dozlar arası</label>
          <select id="ar" class="input" bind:value={intervalId} disabled={count === 1}>
            {#each INTERVALS as i (i.id)}<option value={i.id}>{i.label}</option>{/each}
          </select>
        </div>
      </div>

      <div class="field">
        <label for="ft">İlk doz tarihi</label>
        <input id="ft" class="input" type="date" bind:value={first} min="1900-01-01" max="2200-12-31" />
      </div>

      <div class="prev card">
        <span class="eyebrow">Oluşacak tarihler</span>
        <ul>
          {#each dates as d, i (i)}<li>{label(i)} · {formatShort(d)}</li>{/each}
        </ul>
      </div>

      <p class="hint">Doktorunuzun önerdiği takvimi girin. Bu aşılar için uygulama kendi takvim önermez.</p>

      {#if error}<p class="err" role="alert">{error}</p>{/if}
      <button type="submit" class="btn end" disabled={busy}>Takvime ekle</button>
    {/if}
  </form>
</main>

<style>
  .body { gap: 20px; padding-bottom: calc(env(safe-area-inset-bottom, 0px) + 28px); }
  header { display: flex; align-items: center; gap: 12px; }
  .ht { display: flex; flex-direction: column; }
  h1 { font-weight: 800; font-size: 20px; }
  .ht span { font-size: 13px; color: var(--text-2); }
  legend.lbl { margin-bottom: 10px; }
  .chips { display: flex; flex-wrap: wrap; gap: 8px; }
  .chip { height: 44px; padding: 0 16px; border-radius: 22px; border: 1px solid var(--line-strong); background: var(--card); font-size: 14px; font-weight: 600; }
  .chip[aria-pressed="true"] { background: var(--primary-solid); border-color: var(--primary-solid); color: var(--on-primary); }
  .note { margin-top: 10px; }
  .two { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; }
  .two .input { height: 50px; padding: 0 12px; font-size: 15px; }
  .step { display: flex; align-items: center; justify-content: space-between; height: 50px; border-radius: 14px; border: 1px solid var(--line-strong); background: var(--card); padding: 0 4px; }
  .step button { width: 42px; height: 42px; border: 0; border-radius: 10px; background: var(--bg); font-size: 20px; }
  .step button:disabled { opacity: 0.4; cursor: default; }
  .step b { font-family: var(--font-head); font-weight: 800; font-size: 18px; }
  .prev { border-radius: 16px; padding: 14px; display: flex; flex-direction: column; gap: 8px; }
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-wrap: wrap; gap: 6px; }
  li { font-size: 13px; font-weight: 600; background: var(--primary-soft); color: var(--primary-ink); border-radius: 8px; padding: 6px 10px; }
  .end { margin-top: auto; }
</style>
