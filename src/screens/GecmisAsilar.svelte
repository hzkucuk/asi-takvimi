<script lang="ts">
  import { api } from "../lib/api";
  import { doseLabel, doseVaccineName } from "../lib/catalog-i18n";
  import { errorText, t } from "../lib/i18n.svelte";
  import { app, childById, dosesOf, refresh } from "../lib/state.svelte";
  import { formatShort } from "../lib/date";
  import { groupDoses, isPending } from "../lib/schedule";
  import { replace } from "../lib/router.svelte";
  import BackButton from "../components/BackButton.svelte";
  import Icon from "../components/Icon.svelte";

  interface Props { childId: number }
  let { childId }: Props = $props();

  const child = $derived(childById(childId));
  // Geçmişte kalmış, henüz işaretlenmemiş dozlar
  const past = $derived(dosesOf(childId).filter((d) => isPending(d) && d.due_date <= app.today));
  const groups = $derived(groupDoses(past, app.index));
  let off = $state<Record<number, boolean>>({});
  let busy = $state(false);
  let error = $state("");

  const total = $derived(past.length);
  const on = $derived(past.filter((d) => !off[d.id]).length);

  function next() {
    replace(!app.onboardingDone ? `/izin/${childId}` : `/cocuk/${childId}`);
  }

  async function save() {
    if (busy) return;
    busy = true;
    error = "";
    try {
      const ids = past.filter((d) => !off[d.id]).map((d) => d.id);
      if (ids.length > 0) await api.bulkMarkDoses(ids, "done");
      await refresh();
      next();
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }
</script>

<main class="screen">
  <header>
    <div class="top">
      <BackButton fallback="/cocuk-ekle" />
      <span class="step">{t("past.step", { n: 2, total: 2 })}</span>
    </div>
    <h1>{t("past.title")}</h1>
    <p>{t("past.intro", { name: child?.name ?? "" })}</p>
  </header>

  <div class="list">
    {#if (child?.country ?? "TR") === "TR"}
      <a class="enabiz" href="#/cocuk/{childId}/enabiz?ilk"><Icon name="download" size={18} stroke={2.2} />{t("past.enabiz")}</a>
      <a class="enabiz" href="#/cocuk/{childId}/enabiz?ilk&kart=1"><Icon name="file" size={18} stroke={2.2} />{t("kart.ocr.link")}</a>
    {/if}
    {#if groups.length === 0}
      <p class="note">{t("past.none")}</p>
    {/if}
    {#each groups as g (g.key)}
      <section class="card">
        <div class="gh">
          <h2>{g.title}</h2>
          <span>{formatShort(g.date)}</span>
        </div>
        {#each g.doses as d (d.id)}
          <label class="item">
            <input type="checkbox" class="check" checked={!off[d.id]} onchange={() => (off[d.id] = !off[d.id])} />
            <span class="t">
              <b>{doseVaccineName(d)}</b>
              <span>{doseLabel(d.dose_label)}</span>
            </span>
          </label>
        {/each}
      </section>
    {/each}
    <p class="note">{t("past.note")}</p>
  </div>

  <div class="foot">
    <span class="sum" aria-live="polite">{t("past.sum", { on, count: total })}</span>
    {#if error}<p class="err" role="alert">{error}</p>{/if}
    <button type="button" class="btn" disabled={busy} onclick={save}>{t("common.save")}</button>
  </div>
</main>

<style>
  .screen { padding-top: var(--top); }
  header { display: flex; flex-direction: column; gap: 10px; padding: 0 calc(24px + env(safe-area-inset-right, 0px)) 16px calc(24px + env(safe-area-inset-left, 0px)); }
  .top { display: flex; align-items: center; gap: 12px; }
  .step { font-size: 14px; color: var(--text-2); font-weight: 500; }
  h1 { font-weight: 800; font-size: 24px; line-height: 1.25; letter-spacing: -0.4px; }
  header p { font-size: 15px; line-height: 1.45; color: var(--text-2); }
  .list { flex: 1; min-height: 0; overflow-y: auto; padding: 0 calc(24px + env(safe-area-inset-right, 0px)) 16px calc(24px + env(safe-area-inset-left, 0px)); display: flex; flex-direction: column; gap: 14px; }
  section { padding: 6px 16px; }
  .gh { display: flex; justify-content: space-between; align-items: center; padding: 10px 0 6px; }
  h2 { font-weight: 700; font-size: 15px; }
  .gh span { font-size: 13px; color: var(--text-2); }
  .item { display: flex; align-items: center; gap: 12px; min-height: 48px; border-top: 1px solid var(--line-soft); cursor: pointer; }
  .t { display: flex; flex-direction: column; gap: 2px; }
  .t b { font-size: 15px; font-weight: 600; }
  .t span { font-size: 13px; color: var(--text-2); }
  .note { font-size: 13px; line-height: 1.45; color: var(--text-2); }
  .foot { display: flex; flex-direction: column; gap: 10px; padding-top: 16px; padding-left: calc(24px + env(safe-area-inset-left, 0px)); padding-right: calc(24px + env(safe-area-inset-right, 0px)); }
  .enabiz { display: flex; align-items: center; justify-content: center; gap: 8px; min-height: 50px; border-radius: 14px; border: 1.5px dashed var(--dash); color: var(--primary); text-decoration: none; font-weight: 600; font-size: 15px; padding: 0 12px; text-align: center; }
  .sum { font-size: 14px; color: var(--text-2); text-align: center; }
</style>
