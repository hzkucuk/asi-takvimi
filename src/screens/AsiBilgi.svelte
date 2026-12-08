<script lang="ts">
  import { app, dosesOf } from "../lib/state.svelte";
  import { doseLabel, localizeVaccine, periodLabel, sourceSummary } from "../lib/catalog-i18n";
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
  const has = (id: number | null) => id !== null && app.children.some((c) => c.id === id);
  let picked = $state<number | null>(has(fromQuery) ? fromQuery : has(app.activeChildId) ? app.activeChildId : null);
  const childId = $derived(picked ?? app.children[0]?.id ?? null);
  const child = $derived(app.children.find((c) => c.id === childId));
  // Seçim uygulamanın rengini de belirler (kız: pembe), Bugün seçicisindeki gibi.
  $effect(() => { if (childId !== null) app.activeChildId = childId; });
  const doses = $derived(childId === null ? [] : dosesOf(childId).filter((d) => d.vaccine_code === kod));
  const nextDose = $derived(doses.find(isPending));
</script>

<main class="screen">
  <div class="scroll">
    <div><BackButton fallback="/rehber" /></div>

    {#if !vaccine}
      <p class="none">{t("vaccine.notFound")}</p>
    {:else}
      <div class="top">
        <h1>{vaccine.ad}</h1>
        <span class="badge">{t("vaccine.badge")}</span>
        <p class="full">{vaccine.tam_ad}</p>
        <p class="lead">{vaccine.aciklama}</p>
      </div>

      <section class="card doses">
        {#if app.children.length > 1}
          <div class="kids" role="group" aria-label={t("vaccine.pickChild")}>
            {#each app.children as c (c.id)}
              <button type="button" class="chip" aria-pressed={c.id === childId} onclick={() => (picked = c.id)}>{c.name}</button>
            {/each}
          </div>
        {/if}
        <h2>{child ? t("vaccine.dosesFor", { name: child.name }) : t("vaccine.dosesGeneric")}</h2>
        <div class="grid">
          {#if child}
            {#each doses as d (d.id)}
              {@const meta = app.index.doses.get(`${kod}|${d.dose_label}`)}
              <div class="dz" class:next={nextDose?.id === d.id}>
                <span class="lbl" class:nx={nextDose?.id === d.id}>{doseLabel(d.dose_label)}</span>
                <b>{meta ? periodLabel(meta.yasMetin) : ""}</b>
                <span class="dt">
                  {#if d.status === "done"}{t("tag.done")}{:else if d.status === "skipped"}{t("tag.skipped")}
                  {:else}{formatDayMonth(d.due_date)} · {relativeDays(diffDays(app.today, d.due_date))}{/if}
                </span>
                {#if isOverdue(d, app.today)}<span class="sr-only">{t("vaccine.overdue")}</span>{/if}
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
        {#if !child}<p class="hint">{t("vaccine.addChildHint")}</p>{/if}
      </section>

      <p class="mini">{t("vaccine.minInterval")}</p>

      <section class="warn">
        <Icon name="warning" size={22} />
        <p>{t("vaccine.warn")}</p>
      </section>

      <p class="src">{t("vaccine.source", { source: sourceSummary(app.catalog) })}</p>
      <SourceLinks links={["schedule", "card"]} />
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
  .lbl { font-size: 13px; font-weight: 700; color: var(--text-2); }
  .lbl.nx { color: var(--primary); }
  .dz b { font-family: var(--font-head); font-weight: 800; font-size: 16px; }
  .dt { font-size: 12px; color: var(--text-2); }
  .warn { display: flex; gap: 12px; background: var(--warn-soft); border: 1px solid var(--warn-line); border-radius: 16px; padding: 14px; color: var(--warn); }
  .warn p { margin: 0; font-size: 14px; line-height: 1.5; color: var(--warn-ink); }
  .warn :global(svg) { flex-shrink: 0; }
  .mini { font-size: 14px; line-height: 1.5; color: var(--text-2); }
  .src { font-size: 12px; line-height: 1.5; color: var(--text-2); }
  .none { color: var(--text-2); }
  .cta { height: 54px; font-size: 16px; }
</style>
