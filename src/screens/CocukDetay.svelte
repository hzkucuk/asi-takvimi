<script lang="ts">
  import { app, childById, contactById, dosesOf, ROLE_LABELS } from "../lib/state.svelte";
  import { ageText, diffDays, formatLong, formatShort } from "../lib/date";
  import { groupDoses, isOverdue, isPending, progress, ringSegs, type DoseGroup } from "../lib/schedule";
  import type { Dose } from "../lib/api";
  import { doseLabel, doseVaccineName, ineligibleText } from "../lib/catalog-i18n";
  import { t, type MessageKey } from "../lib/i18n.svelte";
  import { router, withQuery } from "../lib/router.svelte";
  import BackButton from "../components/BackButton.svelte";
  import ContactActions from "../components/ContactActions.svelte";
  import Icon from "../components/Icon.svelte";
  import Hint from "../components/Hint.svelte";
  import Nazar from "../components/Nazar.svelte";
  import GrowthPanel from "../components/GrowthPanel.svelte";
  import PhotoAlbum from "../components/PhotoAlbum.svelte";
  import ReactionsPanel from "../components/ReactionsPanel.svelte";

  type Tab = "doses" | "growth" | "after" | "card";
  const TABS: { id: Tab; label: MessageKey }[] = [
    { id: "doses", label: "detail.tab.doses" },
    { id: "growth", label: "detail.tab.growth" },
    { id: "after", label: "detail.tab.after" },
    { id: "card", label: "detail.tab.card" },
  ];
  // Bağlantıyla doğrudan bir bölüme gidilebilir: #/cocuk/ID?sekme=growth|after|card
  const initialTab = router.route.query.get("sekme");
  let tab = $state<Tab>(TABS.some((x) => x.id === initialTab) ? (initialTab as Tab) : "doses");

  interface Props { childId: number }
  let { childId }: Props = $props();

  type Filter = "all" | "next" | "done";
  const FILTERS: { id: Filter; label: MessageKey }[] = [
    { id: "all", label: "detail.filter.all" },
    { id: "next", label: "detail.filter.next" },
    { id: "done", label: "detail.filter.done" },
  ];
  let filter = $state<Filter>("all");

  const child = $derived(childById(childId));
  const doctor = $derived(contactById(child?.doctor_id));
  const doses = $derived(dosesOf(childId));
  const prog = $derived(progress(doses, app.today));
  const groups = $derived(groupDoses(doses, app.index));
  const segs = $derived(ringSegs(groups, app.today));
  // Zaman çizgisinde vurgulanan "sıradaki" grup: bekleyen dozu olan ilk grup.
  const nextKey = $derived(groups.find((g) => g.doses.some(isPending))?.key ?? null);

  const visible = $derived(
    groups
      .map((g) => ({ g, items: g.doses.filter((d) => (filter === "all" ? true : filter === "next" ? isPending(d) : d.status === "done")) }))
      .filter((x) => x.items.length > 0),
  );

  function allDone(g: DoseGroup): boolean {
    return g.doses.every((d) => d.status === "done");
  }

  function tag(d: Dose, isNext: boolean): { text: string; cls: string } {
    if (d.status === "done") return { text: t("tag.done"), cls: "done" };
    if (d.status === "skipped") return { text: t("tag.skipped"), cls: "plan" };
    const left = diffDays(app.today, d.due_date);
    if (isOverdue(d, app.today)) return { text: t("rel.late", { count: -left }), cls: "late" };
    if (d.status === "postponed") return { text: t("tag.postponed", { date: formatShort(d.due_date) }), cls: "post" };
    if (isNext) return { text: left === 0 ? t("tag.today") : t("tag.inDays", { count: left }), cls: "soon" };
    return { text: t("tag.planned"), cls: "plan" };
  }
</script>

<main class="screen">
  <header>
    <div class="bar">
      <BackButton fallback="/bugun" soft />
      <a class="iconbtn soft" href="#/cocuk/{childId}/duzenle" aria-label={t("detail.edit")}><Icon name="pencil" size={20} /></a>
    </div>
    <div class="who">
      {#if child}<span class="nz"><Nazar size={84} tone={child.color} {segs} childId={child.id} /></span>{/if}
      <div class="wt">
        <h1>{child?.name}</h1>
        {#if child}<span>{ageText(child.birth_date, app.today)} · {formatLong(child.birth_date)}</span>{/if}
      </div>
      <div class="cnt">
        <b>{prog.done}/{prog.total}</b>
        <span>{t("detail.dosesDone")}</span>
      </div>
    </div>
    <a class="btn small outline share" href="#/cocuk/{childId}/rapor"><Icon name="share" size={18} />{t("detail.report")}</a>
    {#if doctor}
      <div class="doc">
        <Icon name="user" size={18} />
        <span class="dn"><b>{doctor.name}</b><span>{ROLE_LABELS[doctor.role]}</span></span>
        <ContactActions contact={doctor} email={false} />
      </div>
    {/if}
    <div class="seg tabs" role="group" aria-label={t("detail.tabs")}>
      {#each TABS as x (x.id)}
        <button type="button" aria-pressed={tab === x.id} onclick={() => (tab = x.id)}>{t(x.label)}</button>
      {/each}
    </div>
    {#if tab === "doses"}
      <div class="seg filters" role="group" aria-label={t("detail.filter")}>
        {#each FILTERS as f (f.id)}
          <button type="button" aria-pressed={filter === f.id} onclick={() => (filter = f.id)}>{t(f.label)}</button>
        {/each}
      </div>
    {/if}
  </header>

  {#if tab !== "doses"}
    <div class="list">
      {#if tab === "growth"}<GrowthPanel {childId} />
      {:else if tab === "after"}<ReactionsPanel {childId} />
      {:else}<PhotoAlbum {childId} />{/if}
    </div>
  {:else}
  <div class="list">
    {#if visible.some((v) => v.items.some((d) => isOverdue(d, app.today)))}
      <div class="why"><Icon name="info" size={18} stroke={2.2} /><p>{t("detail.lateWhy")}</p></div>
    {/if}
    {#each visible as { g, items } (g.key)}
      {@const isNext = g.key === nextKey}
      {@const done = allDone(g)}
      {@const late = g.doses.some((d) => isOverdue(d, app.today))}
      <div class="grp">
        <div class="rail" aria-hidden="true">
          <span class="dot" class:done class:next={isNext && !done} class:late>
            {#if done}<Icon name="check" size={13} stroke={3} />{/if}
          </span>
          <span class="line"></span>
        </div>
        <div class="gbody">
          <div class="gh">
            <h2>{g.title}</h2>
            <span class:nextc={isNext && !late} class:latec={late}>{formatShort(g.date)}</span>
          </div>
          <div class="gcard" class:next={isNext && !late} class:plan={!isNext && !done && !late} class:late>
            {#each items as d (d.id)}
              {@const tg = tag(d, isNext)}
              <a class="it" href={withQuery(router.route, { kaydet: d.id })}>
                <span class="nm">
                  <b>{doseVaccineName(d)}</b>
                  <span>{doseLabel(d.dose_label)}</span>
                  {#if d.shifted && isPending(d)}<span class="shn">{t("dose.shifted")}</span>{/if}
                  {#if ineligibleText(d)}<span class="shn">{ineligibleText(d)}</span>{/if}
                </span>
                <span class="tag {tg.cls}">{tg.text}</span>
              </a>
            {/each}
          </div>
        </div>
      </div>
    {:else}
      <p class="none">{filter === "done" ? t("detail.noneDone") : t("detail.nonePending")}</p>
    {/each}

    {#if visible.some((v) => v.items.some((d) => d.shifted && isPending(d))) && !router.route.query.has("kaydet")}<Hint id="hint.catchUp" />{/if}

    <a class="custom" href="#/cocuk/{childId}/ozel">
      <Icon name="plus" size={18} stroke={2.2} />
      {t("detail.addCustom")}
    </a>
    {#if (child?.country ?? "TR") === "TR"}
      <a class="custom" href="#/cocuk/{childId}/enabiz?kart=1">
        <Icon name="file" size={18} stroke={2.2} />
        {t("kart.ocr.link")}
      </a>
      <a class="custom" href="#/cocuk/{childId}/enabiz">
        <Icon name="download" size={18} stroke={2.2} />
        {t("enabiz.link")}
      </a>
    {/if}
  </div>
  {/if}
</main>

<style>
  header { padding: var(--top) calc(20px + env(safe-area-inset-right, 0px)) 14px calc(20px + env(safe-area-inset-left, 0px)); background: var(--card); display: flex; flex-direction: column; gap: 16px; border-bottom: 1px solid var(--line); }
  .bar { display: flex; justify-content: space-between; align-items: center; }
  .who { display: flex; align-items: center; gap: 14px; }
  .nz { flex-shrink: 0; filter: drop-shadow(0 6px 12px var(--shadow)); }
  .wt { display: flex; flex-direction: column; gap: 2px; flex: 1; min-width: 0; }
  h1 { font-weight: 800; font-size: 24px; letter-spacing: -0.4px; overflow-wrap: anywhere; }
  .wt span { font-size: 14px; color: var(--text-2); }
  .cnt { display: flex; flex-direction: column; align-items: flex-end; flex-shrink: 0; }
  .cnt b { font-family: var(--font-head); font-weight: 800; font-size: 22px; color: var(--primary); }
  .cnt span { font-size: 12px; color: var(--text-2); }
  .share { gap: 8px; }
  .doc { display: flex; align-items: center; gap: 10px; background: var(--bg); border-radius: 14px; padding: 6px; padding-inline: 12px 8px; }
  .doc > :global(svg) { color: var(--icon-muted); flex-shrink: 0; }
  .dn { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .dn b { font-size: 14px; font-weight: 600; overflow-wrap: anywhere; }
  .dn span { font-size: 12px; color: var(--text-2); }
  .tabs { grid-template-columns: repeat(4, minmax(0, 1fr)); }
  .tabs button { font-size: 13px; padding: 0 2px; min-height: 44px; }
  .filters { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .filters button { height: 38px; }
  .list { flex: 1; min-height: 0; overflow-y: auto; padding: 16px calc(20px + env(safe-area-inset-right, 0px)) calc(var(--inset-bottom) + 24px) calc(20px + env(safe-area-inset-left, 0px)); display: flex; flex-direction: column; }
  .grp { display: flex; gap: 14px; }
  .rail { display: flex; flex-direction: column; align-items: center; width: 22px; flex-shrink: 0; }
  .dot { width: 22px; height: 22px; border-radius: 50%; box-sizing: border-box; border: 2px solid var(--ring); background: var(--card); display: flex; align-items: center; justify-content: center; color: var(--on-primary); flex-shrink: 0; }
  .dot.done { background: var(--primary-solid); border: 0; }
  .dot.next { border: 6px solid var(--primary-solid); }
  .line { width: 2px; flex: 1; background: var(--line-strong); min-height: 14px; }
  .gbody { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 8px; padding-bottom: 18px; }
  .gh { display: flex; justify-content: space-between; align-items: baseline; gap: 8px; }
  h2 { font-weight: 700; font-size: 15px; }
  .gh span { font-size: 13px; color: var(--text-2); font-weight: 500; }
  .gh .nextc { color: var(--primary); }
  .gcard { background: var(--card); border: 1px solid var(--line); border-radius: 16px; padding: 4px 14px; }
  .gcard.next { border: 1.5px solid var(--primary); }
  .gcard.plan { background: var(--card-alt); }
  .it { display: flex; align-items: center; justify-content: space-between; gap: 10px; min-height: 46px; padding: 4px 0; text-decoration: none; color: var(--text); }
  .it + .it { border-top: 1px solid var(--line-soft); }
  .nm { display: flex; flex-direction: column; min-width: 0; }
  .nm b { font-size: 15px; font-weight: 600; }
  .nm span { font-size: 13px; color: var(--text-2); }
  .nm .shn { font-size: 12px; color: var(--amber); }
  .tag { font-size: 12px; font-weight: 600; border-radius: 8px; padding: 4px 8px; white-space: nowrap; }
  .tag.done { color: var(--primary-ink); background: var(--primary-soft); }
  .tag.soon { color: var(--on-primary); background: var(--primary-solid); }
  .tag.plan { color: var(--text-2); background: var(--chip); }
  .gh .latec { color: var(--warn); font-weight: 600; }
  .gcard.late { background: var(--warn-soft); border: 1.5px solid var(--warn-line); }
  .dot.late { background: var(--warn); border-color: var(--warn); }
  .why { display: flex; gap: 10px; align-items: flex-start; background: var(--warn-soft); border: 1px solid var(--warn-line); border-radius: 14px; padding: 12px 14px; color: var(--warn); }
  .why p { margin: 0; font-size: 13px; line-height: 1.5; color: var(--warn-ink); }
  .why :global(svg) { flex-shrink: 0; margin-top: 1px; }
  .tag.late { color: var(--warn); background: var(--warn-soft); border: 1px solid var(--warn-line); }
  .tag.post { color: var(--amber); background: var(--warn-soft); }
  .none { color: var(--text-2); font-size: 14px; padding: 8px 0 24px; }
  .custom { display: flex; align-items: center; justify-content: center; gap: 8px; min-height: 50px; border-radius: 14px; border: 1.5px dashed var(--dash); color: var(--primary); text-decoration: none; font-weight: 600; font-size: 15px; padding: 0 12px; text-align: center; }
</style>
