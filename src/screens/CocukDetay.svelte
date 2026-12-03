<script lang="ts">
  import { app, childById, contactById, dosesOf, ROLE_LABELS } from "../lib/state.svelte";
  import { ageText, diffDays, formatLong, formatShort } from "../lib/date";
  import { groupDoses, isOverdue, isPending, progress, ringSegs, type DoseGroup } from "../lib/schedule";
  import type { Dose } from "../lib/api";
  import { router, withQuery } from "../lib/router.svelte";
  import BackButton from "../components/BackButton.svelte";
  import ContactActions from "../components/ContactActions.svelte";
  import Icon from "../components/Icon.svelte";
  import Nazar from "../components/Nazar.svelte";

  interface Props { childId: number }
  let { childId }: Props = $props();

  type Filter = "all" | "next" | "done";
  const FILTERS: { id: Filter; label: string }[] = [
    { id: "all", label: "Tümü" },
    { id: "next", label: "Sıradaki" },
    { id: "done", label: "Yapılan" },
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
    if (d.status === "done") return { text: "Yapıldı", cls: "done" };
    if (d.status === "skipped") return { text: "Yapılmayacak", cls: "plan" };
    const left = diffDays(app.today, d.due_date);
    if (isOverdue(d, app.today)) return { text: `${-left} gün gecikti`, cls: "late" };
    if (d.status === "postponed") return { text: `Ertelendi · ${formatShort(d.due_date)}`, cls: "post" };
    if (isNext) return { text: left === 0 ? "Bugün" : `${left} gün`, cls: "soon" };
    return { text: "Planlı", cls: "plan" };
  }
</script>

<main class="screen">
  <header>
    <div class="bar">
      <BackButton fallback="/bugun" soft />
      <a class="iconbtn soft" href="#/cocuk/{childId}/duzenle" aria-label="Düzenle"><Icon name="pencil" size={20} /></a>
    </div>
    <div class="who">
      {#if child}<span class="nz"><Nazar size={84} tone={child.color} {segs} /></span>{/if}
      <div class="wt">
        <h1>{child?.name}</h1>
        {#if child}<span>{ageText(child.birth_date, app.today)} · {formatLong(child.birth_date)}</span>{/if}
      </div>
      <div class="cnt">
        <b>{prog.done}/{prog.total}</b>
        <span>doz yapıldı</span>
      </div>
    </div>
    <a class="btn small outline share" href="#/cocuk/{childId}/rapor"><Icon name="share" size={18} />Rapor ve paylaş</a>
    {#if doctor}
      <div class="doc">
        <Icon name="user" size={18} />
        <span class="dn"><b>{doctor.name}</b><span>{ROLE_LABELS[doctor.role]}</span></span>
        <ContactActions contact={doctor} email={false} />
      </div>
    {/if}
    <div class="seg filters" role="group" aria-label="Filtre">
      {#each FILTERS as f (f.id)}
        <button type="button" aria-pressed={filter === f.id} onclick={() => (filter = f.id)}>{f.label}</button>
      {/each}
    </div>
  </header>

  <div class="list">
    {#each visible as { g, items } (g.key)}
      {@const isNext = g.key === nextKey}
      {@const done = allDone(g)}
      <div class="grp">
        <div class="rail" aria-hidden="true">
          <span class="dot" class:done class:next={isNext && !done}>
            {#if done}<Icon name="check" size={13} stroke={3} />{/if}
          </span>
          <span class="line"></span>
        </div>
        <div class="gbody">
          <div class="gh">
            <h2>{g.title}</h2>
            <span class:nextc={isNext}>{formatShort(g.date)}</span>
          </div>
          <div class="gcard" class:next={isNext} class:plan={!isNext && !done}>
            {#each items as d (d.id)}
              {@const t = tag(d, isNext)}
              <a class="it" href={withQuery(router.route, { kaydet: d.id })}>
                <span class="nm">
                  <b>{d.vaccine_name}</b>
                  <span>{d.dose_label}</span>
                </span>
                <span class="tag {t.cls}">{t.text}</span>
              </a>
            {/each}
          </div>
        </div>
      </div>
    {:else}
      <p class="none">{filter === "done" ? "Henüz yapılmış aşı yok." : "Bekleyen aşı yok."}</p>
    {/each}

    <a class="custom" href="#/cocuk/{childId}/ozel">
      <Icon name="plus" size={18} stroke={2.2} />
      Özel aşı ekle (rota, menenjit, grip…)
    </a>
  </div>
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
  .doc { display: flex; align-items: center; gap: 10px; background: var(--bg); border-radius: 14px; padding: 6px 8px 6px 12px; }
  .doc > :global(svg) { color: var(--icon-muted); flex-shrink: 0; }
  .dn { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .dn b { font-size: 14px; font-weight: 600; overflow-wrap: anywhere; }
  .dn span { font-size: 12px; color: var(--text-2); }
  .filters { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .filters button { height: 38px; }
  .list { flex: 1; min-height: 0; overflow-y: auto; padding: 16px calc(20px + env(safe-area-inset-right, 0px)) calc(env(safe-area-inset-bottom, 0px) + 24px) calc(20px + env(safe-area-inset-left, 0px)); display: flex; flex-direction: column; }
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
  .tag { font-size: 12px; font-weight: 600; border-radius: 8px; padding: 4px 8px; white-space: nowrap; }
  .tag.done { color: var(--primary-ink); background: var(--primary-soft); }
  .tag.soon { color: var(--on-primary); background: var(--primary-solid); }
  .tag.plan { color: var(--text-2); background: var(--chip); }
  .tag.late { color: var(--warn); background: var(--warn-soft); border: 1px solid var(--warn-line); }
  .tag.post { color: var(--amber); background: var(--warn-soft); }
  .none { color: var(--text-2); font-size: 14px; padding: 8px 0 24px; }
  .custom { display: flex; align-items: center; justify-content: center; gap: 8px; min-height: 50px; border-radius: 14px; border: 1.5px dashed var(--dash); color: var(--primary); text-decoration: none; font-weight: 600; font-size: 15px; padding: 0 12px; text-align: center; }
</style>
