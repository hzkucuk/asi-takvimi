<script lang="ts">
  import { api, errorMessage, type DoseView } from "../lib/api";
  import { app, dosesOf } from "../lib/state.svelte";
  import { ageText, dayOf, formatToday, monthTag, relativeDays } from "../lib/date";
  import { doseListText, doseMeta, progress, shortName, visitGroups } from "../lib/schedule";
  import { router, withQuery } from "../lib/router.svelte";
  import { showToast } from "../lib/toast.svelte";
  import Avatar from "../components/Avatar.svelte";
  import BottomNav from "../components/BottomNav.svelte";
  import Icon from "../components/Icon.svelte";

  const summary = $derived(app.summary);
  const overdue = $derived(visitGroups(summary?.overdue ?? []));
  const upcoming = $derived(visitGroups(summary?.upcoming ?? []).slice(0, 6));
  const noChildren = $derived(app.children.length === 0);

  function groupTitle(g: DoseView[]): string {
    const m = g.map((d) => doseMeta(app.index, d)).find((x) => x !== null);
    return m ? m.yasMetin : "Özel aşı";
  }

  function tileLabel(n: number): string {
    return n === 1 ? "1 aşı" : `${n} aşı`;
  }

  function upcomingHref(g: DoseView[]): string {
    const first = g[0];
    return g.length === 1 && !first.is_custom ? `#/asi/${encodeURIComponent(first.vaccine_code)}?cocuk=${first.child_id}` : `#/cocuk/${first.child_id}`;
  }

  async function askPermission() {
    try {
      app.permission = await api.notificationPermission(true);
      if (app.permission === "granted") await api.rescheduleNotifications();
    } catch (e) {
      showToast(errorMessage(e), "error");
    }
  }
</script>

<main class="screen">
  <div class="scroll">
    <header>
      <span class="date">{formatToday(app.today)}</span>
      <h1>Bugün</h1>
    </header>

    {#if app.permission === "denied"}
      <section class="warncard" aria-labelledby="izin-b">
        <Icon name="bell" size={22} />
        <div class="wtxt">
          <b id="izin-b">Bildirimler kapalı</b>
          <p>Aşı hatırlatmalarını alamazsınız. Telefonun ayarlarından Aşı Takvimi için bildirim iznini açın.</p>
          <a class="btn small outline" href="#/ayarlar/bildirim">Bildirim ayarları</a>
        </div>
      </section>
    {:else if app.permission === "prompt"}
      <section class="warncard" aria-labelledby="izin-b">
        <Icon name="bell" size={22} />
        <div class="wtxt">
          <b id="izin-b">Hatırlatmalar kapalı</b>
          <p>Aşı zamanı gelince haber verebilmemiz için bildirim izni gerekiyor.</p>
          <button type="button" class="btn small outline" onclick={askPermission}>Hatırlatmaları aç</button>
        </div>
      </section>
    {/if}

    {#if noChildren}
      <section class="empty">
        <span class="eic"><Icon name="shieldCheck" size={32} /></span>
        <h2>Henüz çocuk eklenmedi</h2>
        <p>Doğum tarihini girin; Bakanlık takvimindeki tüm aşılar otomatik hesaplanır.</p>
        <a class="btn" href="#/cocuk-ekle">Çocuk ekle</a>
      </section>
    {:else}
      {#each overdue as g, i (g[0].child_id + "|" + g[0].due_date)}
        <section class="late" aria-labelledby="gec-{i}">
          <div class="lh">
            <Icon name="clock" size={18} stroke={2.2} />
            <h2 id="gec-{i}">{relativeDays(g[0].days_left)}</h2>
          </div>
          <div class="lwho">
            <Avatar name={g[0].child_name} color={g[0].child_color} size={44} />
            <div class="ltxt">
              <b>{g[0].child_name} · {groupTitle(g)} aşıları</b>
              <span>{doseListText(app.index, g)}</span>
            </div>
          </div>
          <div class="lbtns">
            <a class="b1" href={withQuery(router.route, { kaydet: g[0].id })}>Yapıldı</a>
            <a class="b2" href={withQuery(router.route, { kaydet: g[0].id, durum: "ertelendi" })}>Randevu tarihi gir</a>
          </div>
        </section>
      {/each}

      <section class="upc" aria-labelledby="yak">
        <h2 id="yak">Yaklaşan</h2>
        {#each upcoming as g, i (g[0].child_id + "|" + g[0].due_date)}
          <a class="urow" href={upcomingHref(g)}>
            <span class="tile" class:first={i === 0} aria-hidden="true">
              <b>{dayOf(g[0].due_date)}</b>
              <span>{monthTag(g[0].due_date)}</span>
            </span>
            <span class="utxt">
              {#if g.length === 1}
                <b>{shortName(app.index, g[0])} · {g[0].dose_label}</b>
                <span>{g[0].child_name} · {groupTitle(g)} · {relativeDays(g[0].days_left)}</span>
              {:else}
                <b>{tileLabel(g.length)} · {groupTitle(g)}</b>
                <span>{g[0].child_name} · {doseListText(app.index, g)}</span>
              {/if}
            </span>
            <Icon name="chevron" size={20} />
          </a>
        {:else}
          {#if overdue.length === 0}
            <p class="none">Önümüzdeki aylarda planlı aşı yok. Her şey yolunda görünüyor.</p>
          {:else}
            <p class="none">Yaklaşan başka aşı yok.</p>
          {/if}
        {/each}
      </section>

      <section class="kids" aria-labelledby="coc">
        <div class="kh">
          <h2 id="coc">Çocuklarım</h2>
          <a class="add" href="#/cocuk-ekle">+ Ekle</a>
        </div>
        <ul>
          {#each app.children as c (c.id)}
            {@const p = progress(dosesOf(c.id), app.today)}
            <li>
              <a class="kid" href="#/cocuk/{c.id}">
                <Avatar name={c.name} color={c.color} />
                <span class="kn">
                  <b>{c.name}</b>
                  <span>{ageText(c.birth_date, app.today)}</span>
                </span>
                <span class="bar" role="img" aria-label="{p.done} / {p.total} doz yapıldı"><span class="fill" style:width="{p.total ? Math.round((p.done / p.total) * 100) : 0}%"></span></span>
                <span class="cnt" class:bad={p.overdue > 0}>
                  {p.done} / {p.total}{p.overdue > 0 ? ` · ${p.overdue} gecikti` : " doz"}
                </span>
              </a>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
  </div>
  <BottomNav active="bugun" />
</main>

<style>
  header { display: flex; flex-direction: column; gap: 2px; }
  .date { font-size: 14px; color: var(--text-2); }
  h1 { font-weight: 800; font-size: 28px; letter-spacing: -0.5px; }
  h2 { font-weight: 700; font-size: 17px; }
  .warncard { align-items: flex-start; }
  .wtxt { display: flex; flex-direction: column; gap: 6px; align-items: flex-start; }
  .wtxt p { font-size: 14px; line-height: 1.45; }
  .wtxt .btn { width: auto; padding: 0 18px; margin-top: 4px; }
  .empty h2 { font-size: 20px; }
  .empty p { font-size: 15px; line-height: 1.5; color: var(--text-2); }
  .empty .btn { margin-top: 6px; }
  .eic { width: 64px; height: 64px; border-radius: 20px; background: var(--primary-soft); color: var(--primary); display: flex; align-items: center; justify-content: center; }
  .late { background: var(--warn-soft); border: 1px solid var(--warn-line); border-radius: 22px; padding: 16px; display: flex; flex-direction: column; gap: 12px; }
  .lh { display: flex; align-items: center; gap: 8px; color: var(--warn); }
  .lh h2 { font-family: var(--font-body); font-size: 14px; font-weight: 700; }
  .lwho { display: flex; align-items: center; gap: 12px; }
  .ltxt { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .ltxt b { font-family: var(--font-head); font-weight: 700; font-size: 16px; }
  .ltxt span { font-size: 14px; color: var(--text-2); line-height: 1.4; }
  .lbtns { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; }
  .lbtns a { min-height: 46px; border-radius: 12px; display: flex; align-items: center; justify-content: center; text-align: center; font-weight: 600; font-size: 15px; text-decoration: none; padding: 0 6px; }
  .b1 { background: var(--danger-solid); color: var(--on-danger); }
  .b2 { background: var(--card); color: var(--warn); border: 1px solid var(--warn-line); }
  .upc { display: flex; flex-direction: column; gap: 10px; }
  .urow { display: flex; align-items: center; gap: 14px; background: var(--card); border-radius: 18px; padding: 14px; text-decoration: none; color: var(--text); }
  .urow > :global(svg) { color: var(--icon-muted); flex-shrink: 0; }
  .tile { width: 50px; height: 54px; border-radius: 14px; background: var(--chip); color: var(--text-2); display: flex; flex-direction: column; align-items: center; justify-content: center; flex-shrink: 0; }
  .tile.first { background: var(--primary-soft); color: var(--primary-ink); }
  .tile b { font-family: var(--font-head); font-weight: 800; font-size: 19px; line-height: 1; }
  .tile span { font-size: 11px; font-weight: 600; }
  .utxt { display: flex; flex-direction: column; gap: 2px; flex: 1; min-width: 0; }
  .utxt b { font-weight: 600; font-size: 15px; }
  .utxt span { font-size: 13px; color: var(--text-2); }
  .none { font-size: 14px; color: var(--text-2); background: var(--card); border-radius: 16px; padding: 16px; line-height: 1.5; }
  .kids { display: flex; flex-direction: column; gap: 10px; }
  .kh { display: flex; justify-content: space-between; align-items: center; }
  .add { font-size: 14px; font-weight: 600; text-decoration: none; padding: 12px 0 12px 12px; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
  .kid { background: var(--card); border-radius: 18px; padding: 14px; display: flex; flex-direction: column; gap: 10px; text-decoration: none; color: var(--text); height: 100%; }
  .kn { display: flex; flex-direction: column; gap: 2px; }
  .kn b { font-weight: 700; font-size: 15px; overflow-wrap: anywhere; }
  .kn span { font-size: 13px; color: var(--text-2); }
  .bar { height: 6px; border-radius: 3px; background: var(--track); overflow: hidden; display: block; }
  .fill { display: block; height: 6px; background: var(--primary-solid); }
  .cnt { font-size: 12px; color: var(--text-2); }
  .cnt.bad { color: var(--warn); font-weight: 600; }
</style>
