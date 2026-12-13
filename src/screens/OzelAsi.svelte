<script lang="ts">
  import DatePick from "../components/DatePick.svelte";
  import { untrack } from "svelte";
  import Hint from "../components/Hint.svelte";
  import { api } from "../lib/api";
  import { doseLabel, localizeSuggestion, storedDoseLabel } from "../lib/catalog-i18n";
  import { errorText, t } from "../lib/i18n.svelte";
  import { addDays, addMonths, formatShort, isValidISO } from "../lib/date";
  import { INTERVALS, intervalLabel } from "../lib/schedule";
  import { app, refresh } from "../lib/state.svelte";
  import { goBack } from "../lib/router.svelte";
  import { showToast } from "../lib/toast.svelte";
  import BackButton from "../components/BackButton.svelte";

  interface Props { childId: number | null }
  let { childId }: Props = $props();

  const NAME_MAX = 60;

  let picked = $state<number | null>(untrack(() => childId) ?? app.activeChildId ?? app.children[0]?.id ?? null);
  const child = $derived(app.children.find((c) => c.id === picked));
  // Öneriler çocuğun takvim ülkesine göre.
  const suggestions = $derived(
    (app.catalog?.ozel_oneriler ?? []).filter((s) => (s.ulke ?? "TR") === (child?.country ?? "TR")).map(localizeSuggestion),
  );
  // Seçilen çocuk uygulamanın rengini de belirler (kız: pembe).
  $effect(() => { if (child) app.activeChildId = child.id; });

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

  /** Kaydedilen etiket her zaman Türkçe biçimdedir (rapor ve katalogla tutarlı); ekranda doseLabel ile çevrilir. */
  function label(i: number): string {
    return storedDoseLabel(i, count);
  }

  async function submit(ev: SubmitEvent) {
    ev.preventDefault();
    if (busy || picked === null) return;
    const n = name.trim();
    if (!n) return void (error = t("custom.err.name"));
    if (Array.from(n).length > NAME_MAX) return void (error = t("custom.err.nameLong", { max: NAME_MAX }));
    if (!isValidISO(first)) return void (error = t("custom.err.first"));
    error = "";
    busy = true;
    let added = 0;
    try {
      for (let i = 0; i < dates.length; i++) {
        await api.addCustomDose(picked, { name: n, dose_label: label(i), due_date: dates[i], note: null });
        added++;
      }
      await refresh();
      showToast(t("custom.added"));
      goBack(`/cocuk/${picked}`);
    } catch (e) {
      error = added > 0 ? t("custom.err.partial", { count: added, error: errorText(e) }) : errorText(e);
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
        <h1>{t("custom.title")}</h1>
        {#if child}<span>{child.name}</span>{/if}
      </div>
    </header>

    {#if app.children.length === 0}
      <p class="hint">{t("custom.needChild")}</p>
      <a class="btn" href="#/cocuk-ekle">{t("common.addChild")}</a>
    {:else}
      {#if app.children.length > 1}
        <div class="field">
          <label for="oc">{t("custom.child")}</label>
          <select id="oc" class="input" bind:value={picked}>
            {#each app.children as c (c.id)}<option value={c.id}>{c.name}</option>{/each}
          </select>
        </div>
      {/if}

      <fieldset>
        <legend class="lbl">{t("custom.which")}</legend>
        <div class="chips">
          {#each suggestions as s, i (s.ad)}
            <button type="button" class="chip" aria-pressed={chip === i} onclick={() => pick(i)}>{s.ad.split(" (")[0]}</button>
          {/each}
          <button type="button" class="chip" aria-pressed={chip === -1} onclick={() => pick(-1)}>{t("common.other")}</button>
        </div>
        {#if note}<p class="hint note">{note}</p>{/if}
      </fieldset>

      <div class="field">
        <label for="on">{t("custom.name")}</label>
        <input id="on" class="input" type="text" bind:value={name} maxlength={NAME_MAX} placeholder={t("custom.namePh")} autocomplete="off" />
      </div>

      <div class="two">
        <div class="field">
          <span class="lbl" id="dz">{t("custom.count")}</span>
          <div class="step" role="group" aria-labelledby="dz">
            <button type="button" aria-label={t("custom.decrease")} disabled={count <= 1} onclick={() => (count = Math.max(1, count - 1))}>−</button>
            <b aria-live="polite">{count}</b>
            <button type="button" aria-label={t("custom.increase")} disabled={count >= 10} onclick={() => (count = Math.min(10, count + 1))}>+</button>
          </div>
        </div>
        <div class="field">
          <label for="ar">{t("custom.interval")}</label>
          <select id="ar" class="input" bind:value={intervalId} disabled={count === 1}>
            {#each INTERVALS as i (i.id)}<option value={i.id}>{intervalLabel(i)}</option>{/each}
          </select>
        </div>
      </div>

      <div class="field">
        <span class="lbl">{t("custom.first")}</span>
        <DatePick bind:value={first} min={addMonths(app.today, -600)} max={addMonths(app.today, 240)} label={t("custom.first")} />
      </div>

      <div class="prev card">
        <h2 class="subh">{t("custom.dates")}</h2>
        <ul>
          {#each dates as d, i (i)}<li>{doseLabel(label(i))} · {formatShort(d)}</li>{/each}
        </ul>
      </div>

      <p class="hint">{t("custom.hint")}</p>

      {#if error}<p class="err" role="alert">{error}</p>{/if}
      <button type="submit" class="btn end" disabled={busy}>{t("custom.submit")}</button>
      <Hint id="hint.customVaccine" />
    {/if}
  </form>
</main>

<style>
  .body { gap: 20px; padding-bottom: calc(var(--inset-bottom) + 28px); }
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
