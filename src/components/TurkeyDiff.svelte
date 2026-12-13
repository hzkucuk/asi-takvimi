<script lang="ts">
  // Rehber: seçili ülkenin takvimi ile Türkiye takvimi arasındaki farklar (hastalık bazında).
  import { app } from "../lib/state.svelte";
  import { countryName, countryOf, diffSide, diseaseList } from "../lib/catalog-i18n";
  import { diffWithTurkey } from "../lib/country-diff";
  import { t } from "../lib/i18n.svelte";

  interface Props { country: string }
  let { country }: Props = $props();

  const diff = $derived(diffWithTurkey(app.catalog?.asilar ?? [], country));
  const name = $derived(countryName(countryOf(app.catalog, country)));
  const trName = $derived(countryName(countryOf(app.catalog, "TR")));
</script>

{#if diff}
  <section class="card diff" aria-labelledby="diff-h">
    <h2 id="diff-h">{t("diff.title")}</h2>
    <p class="intro">{t("diff.intro")}</p>

    {#if diff.onlyThere.length}
      <h3>{t("diff.onlyThere", { country: name })}</h3>
      <ul>
        {#each diff.onlyThere as r (r.diseases.join())}
          <li><b>{diseaseList(r.diseases)}</b><span>{name}: {diffSide(r.there!)}</span></li>
        {/each}
      </ul>
    {/if}

    {#if diff.onlyTR.length}
      <h3>{t("diff.onlyTR", { country: name })}</h3>
      <ul>
        {#each diff.onlyTR as r (r.diseases.join())}
          <li><b>{diseaseList(r.diseases)}</b><span>{trName}: {diffSide(r.tr!)}</span></li>
        {/each}
      </ul>
    {/if}

    {#if diff.changed.length}
      <h3>{t("diff.changed")}</h3>
      <ul>
        {#each diff.changed as r (r.diseases.join())}
          <li>
            <b>{diseaseList(r.diseases)}</b>
            <span>{trName}: {diffSide(r.tr!)}</span>
            <span>{name}: {diffSide(r.there!)}</span>
          </li>
        {/each}
      </ul>
    {/if}

    {#if diff.same.length}
      <p class="same">{t("diff.same", { list: diseaseList(diff.same.flatMap((r) => r.diseases)) })}</p>
    {/if}
  </section>
{/if}

<style>
  .diff { border-radius: 16px; padding: 14px; display: flex; flex-direction: column; gap: 8px; }
  h2 { font-weight: 700; font-size: 16px; }
  h3 { font-weight: 700; font-size: 14px; margin-top: 6px; color: var(--primary-ink); }
  .intro, .same { font-size: 13px; line-height: 1.5; color: var(--text-2); margin: 0; }
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 8px; }
  li { display: flex; flex-direction: column; gap: 2px; padding-top: 8px; border-top: 1px solid var(--line); }
  li b { font-weight: 600; font-size: 14px; }
  li span { font-size: 13px; color: var(--text-2); }
</style>
