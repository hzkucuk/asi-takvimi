<script lang="ts">
  import { api, type DoseView } from "../lib/api";
  import { doseLabel, ineligibleText, periodLabel } from "../lib/catalog-i18n";
  import { dismissScheduleUpdate, family } from "../lib/family.svelte";
  import { errorText, t } from "../lib/i18n.svelte";
  import { app, dosesOf } from "../lib/state.svelte";
  import { dayOf, diffDays, formatLong, formatToday, monthTag, relativeDays } from "../lib/date";
  import { doseListText, doseMeta, groupDoses, isPending, ringSegs, shortName, visitGroups } from "../lib/schedule";
  import { router, withQuery } from "../lib/router.svelte";
  import { showToast } from "../lib/toast.svelte";
  import Avatar from "../components/Avatar.svelte";
  import BottomNav from "../components/BottomNav.svelte";
  import Hint from "../components/Hint.svelte";
  import FamilyBanner from "../components/FamilyBanner.svelte";
  import Icon from "../components/Icon.svelte";
  import Nazar from "../components/Nazar.svelte";

  const summary = $derived(app.summary);
  const overdue = $derived(visitGroups(summary?.overdue ?? []));
  const upcoming = $derived(visitGroups(summary?.upcoming ?? []).slice(0, 6));
  const noChildren = $derived(app.children.length === 0);

  // Nazar paneli: seçilen çocuk; seçilmediyse en acil olan (gecikeni olan, yoksa ilk yaklaşan).
  let picked = $state<number | null>(app.activeChildId);
  const urgentId = $derived(overdue[0]?.[0].child_id ?? upcoming[0]?.[0].child_id ?? app.children[0]?.id ?? null);
  const focus = $derived(app.children.find((c) => c.id === picked) ?? app.children.find((c) => c.id === urgentId) ?? app.children[0]);
  const focusDoses = $derived(focus ? dosesOf(focus.id) : []);
  // Seçili çocuk uygulamanın rengini belirler (kız: pembe).
  $effect(() => { if (focus) app.activeChildId = focus.id; });
  const segs = $derived(ringSegs(groupDoses(focusDoses, app.index), app.today));
  const segDone = $derived(segs.filter((x) => x === "done").length);
  const nextDose = $derived(focusDoses.filter(isPending).sort((a, b) => a.due_date.localeCompare(b.due_date))[0]);
  const lateKids = $derived(new Set(overdue.map((g) => g[0].child_id)));

  function groupTitle(g: DoseView[]): string {
    const m = g.map((d) => doseMeta(app.index, d)).find((x) => x !== null);
    return m ? periodLabel(m.yasMetin) : t("group.customOne");
  }

  function upcomingHref(g: DoseView[]): string {
    const first = g[0];
    return g.length === 1 && !first.is_custom ? `#/asi/${encodeURIComponent(first.vaccine_code)}?cocuk=${first.child_id}` : `#/cocuk/${first.child_id}`;
  }

  async function askPermission() {
    try {
      app.permission = await api.notificationPermission(true);
    } catch (e) {
      showToast(errorText(e), "error");
    }
  }
</script>

<main class="screen">
  <div class="scroll">
    <header>
      <div class="ht">
        <span class="date">{formatToday(app.today)}</span>
        <h1>{t("today.title")}</h1>
      </div>
      <a class="iconbtn" href="#/cocuk-ekle" aria-label={t("common.addChild")}><Icon name="plus" size={22} /></a>
    </header>

    {#if family.update}
      <section class="upd" aria-labelledby="upd-t">
        <a class="ubody" href="#/takvim-guncellemesi">
          <Icon name="calendarCheck" size={22} />
          <span class="ut"><b id="upd-t">{t("upd.title")}</b><span>{t("upd.cardText")}</span></span>
          <Icon name="chevron" size={20} />
        </a>
        <button type="button" class="ux" aria-label={t("upd.dismiss")} onclick={dismissScheduleUpdate}><Icon name="close" size={18} /></button>
      </section>
    {/if}

    <FamilyBanner />

    {#if app.permission === "denied"}
      <section class="warncard" aria-labelledby="izin-b">
        <Icon name="bell" size={22} />
        <div class="wtxt">
          <b id="izin-b">{t("today.denied.title")}</b>
          <p>{t("today.denied.text")}</p>
          <a class="btn small outline" href="#/ayarlar/bildirim">{t("today.denied.button")}</a>
        </div>
      </section>
    {:else if app.permission === "prompt"}
      <section class="warncard" aria-labelledby="izin-b">
        <Icon name="bell" size={22} />
        <div class="wtxt">
          <b id="izin-b">{t("today.prompt.title")}</b>
          <p>{t("today.prompt.text")}</p>
          <button type="button" class="btn small outline" onclick={askPermission}>{t("today.prompt.button")}</button>
        </div>
      </section>
    {/if}

    {#if noChildren}
      <section class="empty">
        <Nazar size={150} eyes="closed" />
        <h2>{t("today.empty.title")}</h2>
        <p>{family.status?.in_family ? t("today.empty.family") : t("today.empty.text")}</p>
        <a class="btn" href="#/cocuk-ekle">{t("common.addChild")}</a>
        <a class="how" href="#/yardim">{t("today.howTo")}</a>
      </section>
    {:else}
      {#if focus}
        <section class="glass hero" aria-labelledby="sira">
          {#if app.children.length > 1}
            <div class="chips" role="group" aria-label={t("today.pickChild")}>
              {#each app.children as c (c.id)}
                <button type="button" class="chip" class:on={c.id === focus.id} aria-pressed={c.id === focus.id} onclick={() => (picked = c.id)}>
                  <Avatar name={c.name} color={c.color} size={32} childId={c.id} />
                  <span>{c.name}</span>
                  {#if lateKids.has(c.id)}<span class="ldot" aria-label={t("today.lateDot")}></span>{/if}
                </button>
              {/each}
            </div>
          {/if}
          <a class="eye" href="#/cocuk/{focus.id}" aria-label={t("today.openChart", { name: focus.name })}>
            <Nazar size={260} tone={focus.color} {segs} childId={focus.id} />
          </a>
          <div class="cap">
            {#if nextDose}
              <span>{t("today.next", { name: focus.name })}</span>
              <b id="sira">{shortName(app.index, nextDose)} · {doseLabel(nextDose.dose_label)}</b>
              <span class="tnum">{formatLong(nextDose.due_date)} · {relativeDays(diffDays(app.today, nextDose.due_date))}</span>
            {:else}
              <span>{focus.name}</span>
              <b id="sira">{t("today.allDone")}</b>
            {/if}
            {#if segs.length}<small class="tnum">{t("today.ringDone", { done: segDone, total: segs.length })}</small>{/if}
          </div>
        </section>
      {/if}
      {#each overdue as g, i (g[0].child_id + "|" + g[0].due_date)}
        <section class="late" aria-labelledby="gec-{i}">
          <div class="lh">
            <Icon name="clock" size={18} stroke={2.2} />
            <h2 id="gec-{i}">{relativeDays(g[0].days_left)}</h2>
          </div>
          <div class="lwho">
            <Avatar name={g[0].child_name} color={g[0].child_color} size={44} childId={g[0].child_id} />
            <div class="ltxt">
              <b>{t("today.lateTitle", { name: g[0].child_name, title: groupTitle(g) })}</b>
              <span>{doseListText(app.index, g)}</span>
              {#if g.some((d) => d.shifted)}<span class="shn">{t("dose.shifted")}</span>{/if}
            </div>
          </div>
          {#if i === 0}<p class="lwhy">{t("today.lateWhy")}</p>{/if}
          <div class="lbtns">
            <a class="b1" href={withQuery(router.route, { kaydet: g[0].id })}>{t("today.done")}</a>
            <a class="b2" href={withQuery(router.route, { kaydet: g[0].id, durum: "ertelendi" })}>{t("today.enterDate")}</a>
          </div>
        </section>
      {/each}

      <section class="upc" aria-labelledby="yak">
        <h2 id="yak">{t("today.upcoming")}</h2>
        {#each upcoming as g, i (g[0].child_id + "|" + g[0].due_date)}
          <a class="urow" href={upcomingHref(g)}>
            <span class="tile" class:first={i === 0} aria-hidden="true">
              <b>{dayOf(g[0].due_date)}</b>
              <span>{monthTag(g[0].due_date)}</span>
            </span>
            <span class="utxt">
              {#if g.length === 1}
                <b>{shortName(app.index, g[0])} · {doseLabel(g[0].dose_label)}</b>
                <span>{g[0].child_name} · {groupTitle(g)} · {relativeDays(g[0].days_left)}</span>
              {:else}
                <b>{t("today.vaccines", { count: g.length })} · {groupTitle(g)}</b>
                <span>{g[0].child_name} · {doseListText(app.index, g)}</span>
              {/if}
              {#if g.some((d) => d.shifted)}<span class="shn">{t("dose.shifted")}</span>{/if}
              {#each g.filter((d) => ineligibleText(d)) as d (d.id)}<span class="shn">{ineligibleText(d)}</span>{/each}
            </span>
            <Icon name="chevron" size={20} />
          </a>
        {:else}
          {#if overdue.length === 0}
            <p class="none">{t("today.noneAll")}</p>
          {:else}
            <p class="none">{t("today.noneMore")}</p>
          {/if}
        {/each}
      </section>

      <Hint id="hint.ring" />
    {/if}
  </div>
  <BottomNav active="bugun" />
</main>

<style>
  header { display: flex; justify-content: space-between; align-items: flex-end; }
  .ht { display: flex; flex-direction: column; gap: 2px; }
  .date { font-size: 15px; color: var(--text-2); }
  h1 { font-weight: 800; font-size: 40px; letter-spacing: -1px; line-height: 1; }
  h2 { font-weight: 700; font-size: 18px; }
  .upd { display: flex; align-items: stretch; background: var(--primary-soft); color: var(--primary-ink); border-radius: 18px; }
  .ubody { flex: 1; min-width: 0; display: flex; align-items: center; gap: 12px; padding: 12px; padding-inline-end: 4px; color: inherit; text-decoration: none; min-height: 56px; }
  .ubody > :global(svg) { flex-shrink: 0; }
  .ut { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
  .ut b { font-family: var(--font-head); font-weight: 700; font-size: 16px; }
  .ut span { font-size: 13px; line-height: 1.4; color: var(--text-2); }
  .ux { width: 44px; min-height: 44px; border: 0; background: transparent; color: var(--primary-ink); display: flex; align-items: center; justify-content: center; flex-shrink: 0; align-self: flex-start; margin: 4px; border-radius: 50%; }
  .warncard { align-items: flex-start; }
  .wtxt { display: flex; flex-direction: column; gap: 6px; align-items: flex-start; }
  .wtxt p { font-size: 14px; line-height: 1.45; }
  .wtxt .btn { width: auto; padding: 0 18px; margin-top: 4px; }
  .empty { border-radius: 28px; }
  .empty h2 { font-size: 22px; }
  .empty p { font-size: 15px; line-height: 1.5; color: var(--text-2); }
  .empty .btn { margin-top: 6px; }
  .how { min-height: 44px; display: inline-flex; align-items: center; justify-content: center; padding-inline: 12px; font-size: 14px; font-weight: 600; color: var(--primary-ink); text-underline-offset: 3px; }

  /* Nazar paneli */
  .hero { padding: 16px 16px 22px; display: flex; flex-direction: column; align-items: center; gap: 6px; flex-shrink: 0; box-shadow: 0 18px 36px var(--shadow); }
  .chips { display: flex; gap: 8px; align-self: stretch; overflow-x: auto; padding-bottom: 2px; scrollbar-width: none; }
  .chip {
    position: relative; min-height: 44px; display: flex; align-items: center; gap: 8px; padding: 4px; padding-inline-end: 14px; flex-shrink: 0;
    border-radius: 999px; border: 0; background: rgba(255, 255, 255, 0.14); color: #ffffff; font-weight: 600; font-size: 15px;
  }
  .chip.on { background: #ffffff; color: var(--deep); }
  .ldot { position: absolute; top: 2px; inset-inline-start: 28px; width: 12px; height: 12px; border-radius: 50%; background: var(--coral); border: 2px solid var(--deep); }
  .eye { display: block; border-radius: 50%; margin-top: 4px; }
  .eye :global(svg) { width: min(66vw, 260px); height: auto; }
  .cap { display: flex; flex-direction: column; align-items: center; gap: 3px; text-align: center; }
  .cap span { font-size: 15px; color: var(--ice); }
  .cap b { font-family: var(--font-head); font-weight: 800; font-size: 28px; letter-spacing: -0.6px; line-height: 1.1; text-wrap: balance; }
  .cap small { margin-top: 6px; font-size: 14px; color: var(--ice); }

  /* Geciken */
  .late { background: var(--warn-soft); border: 1.5px solid var(--warn-line); border-radius: 24px; padding: 16px; display: flex; flex-direction: column; gap: 12px; }
  .lh { display: flex; align-items: center; gap: 8px; color: var(--warn); }
  .lh h2 { font-family: var(--font-body); font-size: 14px; font-weight: 700; }
  .lwho { display: flex; align-items: center; gap: 12px; }
  .ltxt { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .ltxt b { font-family: var(--font-head); font-weight: 700; font-size: 17px; }
  .ltxt span { font-size: 14px; color: var(--text-2); line-height: 1.4; }
  .lwhy { margin: 0; font-size: 13px; line-height: 1.5; color: var(--warn-ink); }
  .lbtns { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; }
  .lbtns a { min-height: 46px; border-radius: 999px; display: flex; align-items: center; justify-content: center; text-align: center; font-weight: 700; font-size: 15px; text-decoration: none; padding: 0 8px; }
  .b1 { background: var(--danger-solid); color: var(--on-danger); }
  .b2 { background: var(--card); color: var(--warn); border: 1.5px solid var(--warn-line); }

  /* Yaklaşan */
  .upc { display: flex; flex-direction: column; gap: 10px; }
  .urow { display: flex; align-items: center; gap: 14px; background: var(--card); border-radius: 22px; padding: 12px; padding-inline-end: 14px; text-decoration: none; color: var(--text); }
  .urow > :global(svg) { color: var(--icon-muted); flex-shrink: 0; }
  .tile { width: 52px; height: 52px; border-radius: 50%; background: var(--chip); color: var(--text-2); display: flex; flex-direction: column; align-items: center; justify-content: center; flex-shrink: 0; }
  .tile.first { background: var(--cob); color: #ffffff; }
  .tile b { font-family: var(--font-head); font-weight: 800; font-size: 19px; line-height: 1; font-variant-numeric: tabular-nums; }
  .tile span { font-size: 11px; font-weight: 700; }
  .ltxt .shn, .utxt .shn { font-size: 12px; color: var(--amber); }
  .utxt { display: flex; flex-direction: column; gap: 2px; flex: 1; min-width: 0; }
  .utxt b { font-weight: 600; font-size: 15px; }
  .utxt span { font-size: 13px; color: var(--text-2); }
  .none { font-size: 14px; color: var(--text-2); background: var(--card); border-radius: 22px; padding: 16px; line-height: 1.5; }
</style>
