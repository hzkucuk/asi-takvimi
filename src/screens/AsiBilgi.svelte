<script lang="ts">
  import { app, dosesOf } from "../lib/state.svelte";
  import { countryName, countryOf, diffSide, diseaseList, doseLabel, localizeVaccine, periodLabel, sourceSummary } from "../lib/catalog-i18n";
  import { vaccineVsTurkey } from "../lib/country-diff";
  import CountrySource from "../components/CountrySource.svelte";
  import { t } from "../lib/i18n.svelte";
  import { diffDays, formatDayMonth, relativeDays } from "../lib/date";
  import { isOverdue, isPending } from "../lib/schedule";
  import { intParam, router, withQuery } from "../lib/router.svelte";
  import BackButton from "../components/BackButton.svelte";
  import SourceLinks from "../components/SourceLinks.svelte";
  import Icon from "../components/Icon.svelte";

  interface Props { kod: string }
  let { kod }: Props = $props();

  const vaccine = $derived.by(() => {
    const v = app.index.vaccines.get(kod);
    return v ? localizeVaccine(v) : undefined;
  });

  // Seçili çocuk: ?cocuk=ID, yoksa uygulamanın seçili çocuğu (renk teması), o da yoksa ilk çocuk.
  const fromQuery = intParam(router.route.query.get("cocuk") ?? undefined);
  // Yalnız bu aşının ülkesindeki çocuklar (Türkiye aşısı Almanya'daki çocukta gösterilmez).
  const ulke = $derived(app.index.vaccines.get(kod)?.ulke ?? "TR");
  const kids = $derived(app.children.filter((c) => c.country === ulke));
  const info = $derived(countryOf(app.catalog, ulke));
  const has = (id: number | null) => id !== null && kids.some((c) => c.id === id);
  let picked = $state<number | null>(has(fromQuery) ? fromQuery : has(app.activeChildId) ? app.activeChildId : null);
  const childId = $derived(picked ?? kids[0]?.id ?? null);
  const child = $derived(app.children.find((c) => c.id === childId));
  // Seçim uygulamanın rengini de belirler (kız: pembe), Bugün seçicisindeki gibi.
  $effect(() => { if (childId !== null) app.activeChildId = childId; });
  const doses = $derived(childId === null ? [] : dosesOf(childId).filter((d) => d.vaccine_code === kod));
  const nextDose = $derived(doses.find(isPending));
  // Ülke aşısıysa: koruduğu hastalıklar Türkiye takviminde var mı, kaç doz.
  const vsTR = $derived.by(() => {
    const v = app.index.vaccines.get(kod);
    return v ? vaccineVsTurkey(app.catalog?.asilar ?? [], v) : [];
  });
</script>

<main class="screen">
  <div class="scroll">
    <div><BackButton fallback="/rehber" /></div>

    {#if !vaccine}
      <p class="none">{t("vaccine.notFound")}</p>
    {:else}
      <div class="top">
        <h1>{vaccine.ad}</h1>
        <span class="badge">{ulke === "TR" ? t("vaccine.badge") : t("vaccine.badgeCountry", { country: countryName(info) })}</span>
        <p class="full">{vaccine.tam_ad}</p>
        <p class="lead">{vaccine.aciklama}</p>
      </div>

      <section class="card doses">
        {#if kids.length > 1}
          <div class="kids" role="group" aria-label={t("vaccine.pickChild")}>
            {#each kids as c (c.id)}
              <button type="button" class="chip" aria-pressed={c.id === childId} onclick={() => (picked = c.id)}>{c.name}</button>
            {/each}
          </div>
        {/if}
        <h2>{child ? t("vaccine.dosesFor", { name: child.name }) : t("vaccine.dosesGeneric")}</h2>
        <div class="grid">
          {#if child}
            {#each doses as d (d.id)}
              {@const meta = app.index.doses.get(`${kod}|${d.dose_label}`)}
              <div class="dz" class:next={nextDose?.id === d.id && !isOverdue(d, app.today)} class:late={isOverdue(d, app.today)}>
                <span class="lbl" class:nx={nextDose?.id === d.id}>{doseLabel(d.dose_label)}</span>
                <b>{meta ? periodLabel(meta.yasMetin) : ""}</b>
                <span class="dt">
                  {#if d.status === "done"}{t("tag.done")}{:else if d.status === "skipped"}{t("tag.skipped")}
                  {:else}{formatDayMonth(d.due_date)} · {relativeDays(diffDays(app.today, d.due_date))}{/if}
                </span>
                {#if isOverdue(d, app.today)}<span class="lt">{t("vaccine.overdueTag")}</span>{/if}
                {#if d.shifted && (d.status === "planned" || d.status === "postponed")}<span class="dt">{t("dose.shifted")}</span>{/if}
              </div>
            {:else}
              <p class="hint">{t("vaccine.noRecord", { name: child.name })}</p>
            {/each}
          {:else}
            {#each vaccine.dozlar as d (d.etiket)}
              <div class="dz">
                <span class="lbl">{doseLabel(d.etiket)}</span>
                <b>{periodLabel(d.yas_metin)}</b>
              </div>
            {/each}
          {/if}
        </div>
        {#if child && doses.some((d) => isOverdue(d, app.today))}<p class="why">{t("detail.lateWhy")}</p>{/if}
        {#if !child}<p class="hint">{t("vaccine.addChildHint")}</p>{/if}
      </section>

      {#if vsTR.length}
        <section class="card vs">
          <h2>{t("diff.vsTitle")}</h2>
          {#each vsTR as r (r.diseases.join())}
            <p><b>{diseaseList(r.diseases)}:</b> {r.tr ? t("diff.inTR", { side: diffSide(r.tr) }) : t("diff.notInTR")}</p>
          {/each}
        </section>
      {/if}

      <p class="mini">{t("vaccine.minInterval")}</p>

      <section class="warn">
        <Icon name="warning" size={22} />
        <p>{t("vaccine.warn")}</p>
      </section>

      {#if ulke === "TR"}
        <p class="src">{t("vaccine.source", { source: sourceSummary(app.catalog) })}</p>
        <SourceLinks links={["schedule", "card"]} />
      {:else if info}
        <CountrySource country={info} />
      {/if}
    {/if}
  </div>

  {#if nextDose}
    <div class="foot">
      <a class="btn cta" href={withQuery(router.route, { kaydet: nextDose.id })}>{t("vaccine.recordNext", { label: doseLabel(nextDose.dose_label) })}</a>
    </div>
  {/if}
</main>

<style>
  .scroll { gap: 18px; }
  .top { display: flex; flex-direction: column; gap: 8px; }
  .badge { align-self: flex-start; font-size: 12px; font-weight: 700; color: var(--primary-ink); background: var(--primary-soft); border-radius: 8px; padding: 4px 10px; }
  h1 { font-weight: 800; font-size: 28px; letter-spacing: -0.5px; }
  .full { font-size: 13px; color: var(--text-2); line-height: 1.4; }
  .lead { font-size: 16px; line-height: 1.5; color: var(--text-2); }
  .doses { border-radius: 20px; padding: 16px; display: flex; flex-direction: column; gap: 14px; }
  h2 { font-weight: 700; font-size: 16px; }
  .kids { display: flex; gap: 8px; flex-wrap: wrap; }
  .chip { height: 40px; padding: 0 14px; border-radius: 20px; border: 1px solid var(--line-strong); background: var(--card); font-size: 14px; font-weight: 600; }
  .chip[aria-pressed="true"] { background: var(--primary-solid); border-color: var(--primary-solid); color: var(--on-primary); }
  .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(96px, 1fr)); gap: 8px; }
  .dz { border: 1px solid var(--line); border-radius: 14px; padding: 12px 10px; display: flex; flex-direction: column; gap: 4px; }
  .dz.next { border: 1.5px solid var(--primary); }
  .dz.late { background: var(--warn-soft); border: 1.5px solid var(--warn-line); }
  .dz.late .lbl { color: var(--warn); }
  .lt { font-size: 12px; font-weight: 700; color: var(--warn); }
  .why { font-size: 13px; line-height: 1.5; color: var(--warn-ink); margin: 0; }
  .lbl { font-size: 13px; font-weight: 700; color: var(--text-2); }
  .lbl.nx { color: var(--primary); }
  .dz b { font-family: var(--font-head); font-weight: 800; font-size: 16px; }
  .dt { font-size: 12px; color: var(--text-2); }
  .warn { display: flex; gap: 12px; background: var(--warn-soft); border: 1px solid var(--warn-line); border-radius: 16px; padding: 14px; color: var(--warn); }
  .warn p { margin: 0; font-size: 14px; line-height: 1.5; color: var(--warn-ink); }
  .warn :global(svg) { flex-shrink: 0; }
  .vs { border-radius: 16px; padding: 14px; display: flex; flex-direction: column; gap: 6px; }
  .vs p { margin: 0; font-size: 14px; line-height: 1.5; color: var(--text-2); }
  .vs b { font-weight: 600; color: var(--text); }
  .mini { font-size: 14px; line-height: 1.5; color: var(--text-2); }
  .src { font-size: 12px; line-height: 1.5; color: var(--text-2); }
  .none { color: var(--text-2); }
  .cta { height: 54px; font-size: 16px; }
</style>
