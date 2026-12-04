<script lang="ts">
  import { onMount } from "svelte";
  import type { DoseRefInfo } from "../lib/api";
  import { doseLabel, doseVaccineName } from "../lib/catalog-i18n";
  import { formatLong } from "../lib/date";
  import { changeCount } from "../lib/family";
  import { dismissScheduleUpdate, family, refreshScheduleUpdate } from "../lib/family.svelte";
  import { bidi, t } from "../lib/i18n.svelte";
  import { goBack } from "../lib/router.svelte";
  import BackButton from "../components/BackButton.svelte";
  import Icon from "../components/Icon.svelte";

  let loaded = $state(false);
  const update = $derived(family.update);
  const kids = $derived(update?.changes.filter((c) => changeCount(c) > 0) ?? []);

  onMount(() => {
    void refreshScheduleUpdate().finally(() => (loaded = true));
  });

  function name(d: DoseRefInfo): string {
    return `${doseVaccineName({ vaccine_code: d.vaccine_code, vaccine_name: d.vaccine_name, is_custom: d.vaccine_code === "OZEL" })} · ${doseLabel(d.dose_label)}`;
  }

  async function done() {
    await dismissScheduleUpdate();
    goBack("/bugun");
  }
</script>

<main class="screen">
  <div class="scroll body">
    <header>
      <BackButton fallback="/bugun" />
      <h1>{t("upd.title")}</h1>
    </header>

    {#if !loaded}
      <p class="hint" aria-busy="true">{t("common.loading")}</p>
    {:else if !update || kids.length === 0}
      <p class="hint">{t("upd.empty")}</p>
    {:else}
      {#each kids as c (c.child_id)}
        <section class="card box" aria-labelledby="k{c.child_id}">
          <h2 id="k{c.child_id}" dir="auto">{c.child_name}</h2>

          {#if c.added.length > 0}
            <div class="grp">
              <h3>{t("upd.added")}</h3>
              <ul>
                {#each c.added as a, i (i)}
                  <li><span class="n">{name(a.dose)}</span><span class="d tnum">{formatLong(a.due_date)}</span></li>
                {/each}
              </ul>
            </div>
          {/if}

          {#if c.moved.length > 0}
            <div class="grp">
              <h3>{t("upd.moved")}</h3>
              <ul>
                {#each c.moved as m, i (i)}
                  <li>
                    <span class="n">{name(m.dose)}</span>
                    <span class="d tnum mv" aria-label={t("upd.movedAria", { old: formatLong(m.old_due), new: formatLong(m.new_due) })}>
                      <span>{formatLong(m.old_due)}</span><Icon name="chevron" size={14} stroke={2.4} /><b>{formatLong(m.new_due)}</b>
                    </span>
                  </li>
                {/each}
              </ul>
            </div>
          {/if}

          {#if c.orphaned.length > 0}
            <div class="grp">
              <h3>{t("upd.orphaned")}</h3>
              <ul>{#each c.orphaned as o, i (i)}<li><span class="n">{name(o)}</span></li>{/each}</ul>
              <p class="hint">{t("upd.orphanedNote")}</p>
            </div>
          {/if}

          {#if c.removed.length > 0}
            <div class="grp">
              <h3>{t("upd.removed")}</h3>
              <ul>{#each c.removed as r, i (i)}<li><span class="n">{name(r)}</span></li>{/each}</ul>
              <p class="hint">{t("upd.removedNote")}</p>
            </div>
          {/if}
        </section>
      {/each}

      <section class="warncard" role="note">
        <Icon name="info" size={22} />
        <p>{update.disclaimer}</p>
      </section>

      <p class="src hint">
        {t("upd.source", { source: bidi(update.kaynak) })}<br />
        {t("upd.version", { version: update.to_version })} · <span class="tnum">{update.surum_tarihi}</span>
      </p>

      <button type="button" class="btn" onclick={done}>{t("upd.done")}</button>
    {/if}
  </div>
</main>

<style>
  .body { gap: 16px; padding-bottom: calc(env(safe-area-inset-bottom, 0px) + 28px); }
  header { display: flex; align-items: center; gap: 12px; }
  h1 { font-weight: 800; font-size: 20px; }
  .box { border-radius: 20px; padding: 16px; display: flex; flex-direction: column; gap: 14px; }
  h2 { font-weight: 800; font-size: 20px; overflow-wrap: anywhere; }
  h3 { font-family: var(--font-body); font-size: 13px; font-weight: 700; color: var(--text-2); margin: 0 0 4px; }
  .grp ul { list-style: none; margin: 0; padding: 0; }
  .grp li { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 4px 12px; min-height: 44px; padding: 6px 0; }
  .grp li + li { border-top: 1px solid var(--line-soft); }
  .n { font-size: 15px; font-weight: 600; }
  .d { font-size: 14px; color: var(--text-2); }
  .mv { display: inline-flex; align-items: center; gap: 4px; }
  .mv b { color: var(--primary); font-weight: 700; }
  .mv > :global(svg) { color: var(--icon-muted); }
  .src { line-height: 1.6; }
</style>
