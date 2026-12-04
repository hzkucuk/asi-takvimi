<script lang="ts">
  import { app, dosesOf } from "../lib/state.svelte";
  import { ageText, formatLong } from "../lib/date";
  import { t } from "../lib/i18n.svelte";
  import { groupDoses, progress, ringSegs } from "../lib/schedule";
  import Nazar from "../components/Nazar.svelte";
  import BottomNav from "../components/BottomNav.svelte";
  import Icon from "../components/Icon.svelte";
</script>

<main class="screen">
  <div class="scroll">
    <header>
      <h1>{t("kids.title")}</h1>
      <a class="add" href="#/cocuk-ekle">{t("kids.add")}</a>
    </header>

    {#if app.children.length === 0}
      <section class="empty">
        <p>{t("kids.empty")}</p>
        <a class="btn" href="#/cocuk-ekle">{t("common.addChild")}</a>
      </section>
    {:else}
      <ul>
        {#each app.children as c (c.id)}
          {@const p = progress(dosesOf(c.id), app.today)}
          <li>
            <a href="#/cocuk/{c.id}">
              <Nazar size={64} childId={c.id} tone={c.color} segs={ringSegs(groupDoses(dosesOf(c.id), app.index), app.today)} />
              <span class="t">
                <b>{c.name}</b>
                <span>{ageText(c.birth_date, app.today)} · {formatLong(c.birth_date)}</span>
                <span class="c" class:bad={p.overdue > 0}>{p.overdue > 0 ? t("kids.progressLate", { done: p.done, count: p.total, overdue: p.overdue }) : t("kids.progress", { done: p.done, count: p.total })}</span>
              </span>
              <Icon name="chevron" size={20} />
            </a>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
  <BottomNav active="cocuklar" />
</main>

<style>
  header { display: flex; justify-content: space-between; align-items: center; }
  h1 { font-weight: 800; font-size: 28px; letter-spacing: -0.5px; }
  .add { font-size: 14px; font-weight: 600; text-decoration: none; padding: 12px; padding-inline-end: 0; }
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 10px; }
  li a { display: flex; align-items: center; gap: 14px; background: var(--card); border-radius: 18px; padding: 14px; text-decoration: none; color: var(--text); }
  li a > :global(svg) { color: var(--icon-muted); flex-shrink: 0; }
  .t { display: flex; flex-direction: column; gap: 2px; flex: 1; min-width: 0; }
  .t b { font-weight: 700; font-size: 16px; overflow-wrap: anywhere; }
  .t span { font-size: 13px; color: var(--text-2); }
  .t .c.bad { color: var(--warn); font-weight: 600; }
  .empty p { color: var(--text-2); }
</style>
