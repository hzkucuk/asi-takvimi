<script lang="ts">
  import DatePick from "../components/DatePick.svelte";
  import { family } from "../lib/family.svelte";
  import { onMount } from "svelte";
  import { api, type Growth, type GrowthCurves, type GrowthPercentiles, type MeasureResult } from "../lib/api";
  import { formatLong } from "../lib/date";
  import { isValidISO } from "../lib/date";
  import { cmToMm, curveOf, gToKg, kgToG, mmToCm, parseDecimal, pctClass, pctOutside, toField, type Measure } from "../lib/growth";
  import { errorText, formatNumber, i18n, t } from "../lib/i18n.svelte";
  import { app, childById } from "../lib/state.svelte";
  import { showToast } from "../lib/toast.svelte";
  import GrowthChart from "./GrowthChart.svelte";
  import SourceLinks from "./SourceLinks.svelte";
  import Icon from "./Icon.svelte";
  import Hint from "./Hint.svelte";
  import Modal from "./Modal.svelte";

  interface Props { childId: number }
  let { childId }: Props = $props();

  const child = $derived(childById(childId));
  let list = $state<Growth[]>([]);
  let pcts = $state<GrowthPercentiles | null>(null);
  let curves = $state<GrowthCurves | null>(null);
  let loadError = $state("");
  let measure = $state<Measure>("weight");

  async function load() {
    try {
      const [l, p, c] = await Promise.all([api.listGrowth(childId), api.growthPercentiles(childId), api.growthCurves(childId)]);
      list = [...l].sort((a, b) => b.measured_on.localeCompare(a.measured_on) || b.id - a.id);
      pcts = p;
      curves = c;
      loadError = "";
    } catch (e) {
      loadError = errorText(e);
    }
  }
  onMount(() => void load());
  // Cinsiyet düzenlendikten sonra dönüldüğünde de güncel olsun.
  $effect(() => { void child?.gender; void load(); });

  const MEASURES: { id: Measure; label: "growth.m.weight" | "growth.m.length" | "growth.m.head" }[] = [
    { id: "weight", label: "growth.m.weight" }, { id: "length", label: "growth.m.length" }, { id: "head", label: "growth.m.head" },
  ];

  const pctById = $derived(new Map((pcts?.items ?? []).map((i) => [i.growth_id, i])));
  // DSÖ eğrileri 0-60 ay: bütün ölçümler 5 yaştan sonraysa grafik boş kalır, yerine not gösterilir.
  const allOver5 = $derived((pcts?.items ?? []).length > 0 && (pcts?.items ?? []).every((i) => i.age_months > 60));
  const points = $derived(
    (pcts?.items ?? []).flatMap((i) => {
      const r = i[measure];
      return r ? [{ month: i.age_months, value: r.value, outside: pctOutside(r) }] : [];
    }),
  );
  const ageNow = $derived(Math.max(0, ...(pcts?.items ?? []).map((i) => i.age_months)));
  const latest = $derived(list[0] ? pctById.get(list[0].id) : undefined);
  const latestOutside = $derived(!!latest && (pctOutside(latest.weight) || pctOutside(latest.length) || pctOutside(latest.head)));
  const curve = $derived(curves?.available ? curveOf(curves, measure) : []);
  const noGenderText = $derived(i18n.lang === "tr" && pcts?.reason ? pcts.reason : t("growth.noGender"));

  function pctText(r: MeasureResult | null | undefined): string {
    if (!r) return "";
    const c = pctClass(r.percentile);
    return c === "low" ? t("growth.pct.below") : c === "high" ? t("growth.pct.above") : t("growth.pct.about", { p: Math.round(r.percentile) });
  }
  const dec1 = (n: number) => formatNumber(Math.round(n * 10) / 10);

  // ---- Form ----
  let open = $state(false);
  let editing = $state<Growth | null>(null);
  let date = $state("");
  let weight = $state("");
  let length = $state("");
  let head = $state("");
  let note = $state("");
  let error = $state("");
  let busy = $state(false);
  let del = $state<Growth | null>(null);

  function startForm(g: Growth | null) {
    editing = g;
    date = g?.measured_on ?? app.today;
    weight = toField(g?.weight_g != null ? gToKg(g.weight_g) : null);
    length = toField(g?.length_mm != null ? mmToCm(g.length_mm) : null);
    head = toField(g?.head_mm != null ? mmToCm(g.head_mm) : null);
    note = g?.note ?? "";
    error = "";
    open = true;
  }

  function num(s: string, min: number, max: number, errKey: "growth.err.weight" | "growth.err.length" | "growth.err.head"): number | null | string {
    if (!s.trim()) return null;
    const n = parseDecimal(s);
    if (n === null) return t("growth.err.number");
    return n < min || n > max ? t(errKey) : n;
  }

  async function save(ev: SubmitEvent) {
    ev.preventDefault();
    if (busy) return;
    if (!isValidISO(date)) return void (error = t("growth.err.date"));
    if (date > app.today) return void (error = t("growth.err.future"));
    if (child && date < child.birth_date) return void (error = t("growth.err.birth"));
    const w = num(weight, 0.3, 40, "growth.err.weight");
    const l = num(length, 30, 130, "growth.err.length");
    const h = num(head, 20, 60, "growth.err.head");
    for (const v of [w, l, h]) if (typeof v === "string") return void (error = v);
    if (w === null && l === null && h === null) return void (error = t("growth.err.none"));
    busy = true;
    try {
      const input = {
        measured_on: date,
        weight_g: w === null ? null : kgToG(w as number),
        length_mm: l === null ? null : cmToMm(l as number),
        head_mm: h === null ? null : cmToMm(h as number),
        note: note.trim() || null,
      };
      if (editing) await api.updateGrowth(editing.id, input);
      else await api.addGrowth(childId, input);
      open = false;
      await load();
      showToast(t("growth.saved"));
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }

  async function remove() {
    if (!del || busy) return;
    busy = true;
    try {
      await api.deleteGrowth(del.id);
      del = null;
      open = false;
      await load();
      showToast(t("growth.deleted"));
    } catch (e) {
      del = null;
      showToast(errorText(e), "error");
    } finally {
      busy = false;
    }
  }
</script>

<section class="panel" aria-labelledby="gp-t">
  <div class="top">
    <h2 id="gp-t">{t("growth.title")}</h2>
    <button type="button" class="btn small addb" onclick={() => startForm(null)}><Icon name="plus" size={18} stroke={2.2} />{t("growth.add")}</button>
  </div>

  {#if loadError}<p class="err" role="alert">{loadError}</p>{/if}

  {#if pcts && !pcts.available}
    <div class="warncard" role="note">
      <Icon name="info" size={22} />
      <div class="nb">
        <p>{noGenderText}</p>
        <a class="btn small outline" href="#/cocuk/{childId}/duzenle">{t("growth.setGender")}</a>
      </div>
    </div>
  {/if}

  {#if list.length === 0 && !loadError}
    <p class="empty-note">{t("growth.empty")}</p>
  {/if}

  {#if allOver5}
    <div class="warncard" role="note"><Icon name="info" size={22} /><p>{t("growth.over5")}</p></div>
  {:else if curves?.available && list.length > 0}
    <div class="card chartcard">
      <div class="seg msel" role="group" aria-label={t("growth.measure")}>
        {#each MEASURES as m (m.id)}
          <button type="button" aria-pressed={measure === m.id} onclick={() => (measure = m.id)}>{t(m.label)}</button>
        {/each}
      </div>
      <GrowthChart {curve} {points} ageMonths={ageNow} label={t("growth.chartAria", { what: t(MEASURES.find((x) => x.id === measure)!.label) })} />
      <p class="hint">{t("growth.legend")}</p>
      {#if latest}
        <div class="latest">
          {#each MEASURES as m (m.id)}
            {@const r = latest[m.id]}
            {#if r}<span><b>{t(m.label)}</b> {pctText(r)}</span>{/if}
          {/each}
        </div>
      {/if}
      {#if latestOutside}
        <div class="warncard" role="note"><Icon name="info" size={22} /><p>{t("growth.outside")}</p></div>
      {/if}
    </div>
  {/if}

  {#if list.length > 0}
    <h3 class="subh">{t("growth.history")}</h3>
    <ul class="rows">
      {#each list as g (g.id)}
        {@const p = pctById.get(g.id)}
        <li>
          <button type="button" class="row-b" onclick={() => startForm(g)}>
            <span class="rd">{formatLong(g.measured_on)}{#if p}{" · "}<span class="mut">{t("growth.ageM", { count: Math.round(p.age_months) })}</span>{/if}</span>
            <span class="rv">
              {#if g.weight_g != null}<span>{t("growth.kg", { v: dec1(gToKg(g.weight_g)) })}{#if p?.weight} <small>{pctText(p.weight)}</small>{/if}</span>{/if}
              {#if g.length_mm != null}<span>{t("growth.cm", { v: dec1(mmToCm(g.length_mm)) })}{#if p?.length} <small>{pctText(p.length)}</small>{/if}</span>{/if}
              {#if g.head_mm != null}<span>{t("growth.m.head")}: {t("growth.cm", { v: dec1(mmToCm(g.head_mm)) })}{#if p?.head} <small>{pctText(p.head)}</small>{/if}</span>{/if}
            </span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}

  <p class="hint">{t("growth.info")}</p>
  <p class="hint src">{t("growth.source")}</p>
  <SourceLinks links={["who_growth"]} />
  {#if !child?.gender}<Hint id="hint.growthGender" />{/if}
</section>

<Modal open={open} title={editing ? t("growth.edit") : t("growth.add")} onclose={() => (open = false)}>
  <form class="gform" onsubmit={save} novalidate>
    <div class="field"><span class="lbl">{t("growth.date")}</span>
      <DatePick bind:value={date} max={app.today} min={child?.birth_date} label={t("growth.date")} /></div>
    <div class="field"><label for="g-w">{t("growth.weight")}</label>
      <input id="g-w" class="input" type="text" inputmode="decimal" autocomplete="off" bind:value={weight} /></div>
    <div class="field"><label for="g-l">{t("growth.length")}</label>
      <input id="g-l" class="input" type="text" inputmode="decimal" autocomplete="off" bind:value={length} /></div>
    <div class="field"><label for="g-h">{t("growth.head")}</label>
      <input id="g-h" class="input" type="text" inputmode="decimal" autocomplete="off" bind:value={head} /></div>
    <div class="field"><label for="g-n">{t("growth.note")} <span class="mut">{t("common.optional")}</span></label>
      <textarea id="g-n" class="input" rows="2" maxlength="300" bind:value={note}></textarea></div>
    <p class="hint">{t("growth.hint")}</p>
    {#if error}<p class="err" role="alert">{error}</p>{/if}
    <button type="submit" class="btn" disabled={busy}>{t("common.save")}</button>
    {#if editing}
      <button type="button" class="btn danger" onclick={() => (del = editing)}><Icon name="trash" size={18} />{t("common.delete")}</button>
    {/if}
    <button type="button" class="btn ghost" onclick={() => (open = false)}>{t("common.cancel")}</button>
  </form>
</Modal>

<Modal open={del !== null} title={t("growth.delTitle")} onclose={() => (del = null)}>
  <p class="mtext">{t("growth.delText")}{#if family.status?.in_family}{" "}{t("family.deleteNote")}{/if}</p>
  <div class="mbtns">
    <button type="button" class="btn outline" onclick={() => (del = null)}>{t("common.cancel")}</button>
    <button type="button" class="btn danger solid" disabled={busy} onclick={remove}>{t("common.delete")}</button>
  </div>
</Modal>

<style>
  .panel { display: flex; flex-direction: column; gap: 14px; }
  .top { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
  h2 { font-size: 18px; font-weight: 700; }
  .addb { width: auto; padding: 0 16px; }
  .empty-note { color: var(--text-2); font-size: 14px; line-height: 1.5; }
  .nb { display: flex; flex-direction: column; gap: 10px; align-items: flex-start; }
  .nb .btn { width: auto; padding: 0 18px; }
  .chartcard { padding: 12px; display: flex; flex-direction: column; gap: 10px; }
  .msel { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .latest { display: flex; flex-direction: column; gap: 4px; font-size: 14px; }
  .latest b { font-weight: 600; }
  .rows { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 8px; }
  .row-b { width: 100%; min-height: 56px; text-align: start; background: var(--card); border: 1px solid var(--line); border-radius: 16px; padding: 10px 14px; display: flex; flex-direction: column; gap: 4px; color: var(--text); }
  .rd { font-weight: 600; font-size: 15px; }
  .mut { color: var(--text-2); font-weight: 400; }
  .rv { display: flex; flex-direction: column; gap: 2px; font-size: 14px; }
  .rv small { color: var(--text-2); font-size: 13px; }
  .src { font-weight: 600; }
  .gform { display: flex; flex-direction: column; gap: 12px; }
  .mtext { font-size: 15px; line-height: 1.5; color: var(--text-2); margin-bottom: 18px; }
  .mbtns { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
  .mbtns .btn { height: 50px; font-size: 15px; }
  .solid { background: var(--danger-solid); color: var(--on-danger); border-color: transparent; }
</style>
