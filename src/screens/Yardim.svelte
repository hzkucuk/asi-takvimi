<script lang="ts" module>
  // Konudan listeye dönülünce (bileşen yeniden kurulur) arama metni kaybolmasın.
  let lastQ = "";
</script>

<script lang="ts">
  // Yardım: bölümlere göre gruplanmış, aranabilir konu listesi; konuya dokununca adımlar ve örnek senaryolar.
  // `topic` verilirse o konu doğrudan açılır. Metin düz metin olarak basılır (Rich.svelte), HTML yok.
  import BackButton from "../components/BackButton.svelte";
  import Icon from "../components/Icon.svelte";
  import Rich from "../components/Rich.svelte";
  import { groupTopics, helpPack, isTopicId, TOPIC_IDS, TOPIC_SECTION, type TopicId } from "../lib/help";
  import { searchTopics } from "../lib/help/search";
  import { i18n, t } from "../lib/i18n.svelte";
  import { goBack, navigate } from "../lib/router.svelte";

  interface Props { topic?: string }
  let { topic }: Props = $props();

  // Açık konu adres çubuğundadır (#/yardim/<konu>): Android geri tuşu konudan listeye döner.
  let q = $state(lastQ);
  $effect(() => { lastQ = q; });

  const pack = $derived(helpPack(i18n.lang));
  const openId = $derived<TopicId | null>(isTopicId(topic) ? topic : null);
  const open = $derived(openId ? pack.topics[openId] : null);
  const results = $derived(searchTopics(pack, q, i18n.lang));
  const groups = $derived(groupTopics(pack, results));
  const related = $derived(
    openId ? TOPIC_IDS.filter((id) => id !== openId && TOPIC_SECTION[id] === TOPIC_SECTION[openId]).slice(0, 3) : [],
  );

  function show(id: TopicId | null) {
    if (id) navigate(`/yardim/${id}`);
    else goBack("/yardim");
  }
</script>

<main class="screen">
  <div class="scroll">
    {#if open && openId}
      <header>
        <button type="button" class="iconbtn" aria-label={pack.ui.back} onclick={() => show(null)}>
          <Icon name="back" />
        </button>
        <h1>{open.title}</h1>
      </header>

      <p class="lead"><Rich text={open.summary} /></p>

      <section aria-labelledby="h-steps">
        <h2 class="subh" id="h-steps">{pack.ui.stepsHeading}</h2>
        <ol class="steps card">
          {#each open.steps as s}
            <li><span class="txt"><Rich text={s} /></span></li>
          {/each}
        </ol>
      </section>

      {#each open.scenarios as sc}
        <section class="scn card" aria-label={pack.ui.scenarioHeading}>
          <span class="tag">{pack.ui.scenarioHeading}</span>
          <h2 class="subh">{sc.title}</h2>
          {#each sc.text as p}
            <p><Rich text={p} /></p>
          {/each}
        </section>
      {/each}

      {#each open.tips ?? [] as tip}
        <aside class="tip" role="note">
          <Icon name="info" size={18} />
          <p><b>{pack.ui.tipLabel}:</b> <Rich text={tip} /></p>
        </aside>
      {/each}

      {#if related.length > 0}
        <section>
          <h2 class="subh">{pack.ui.relatedHeading}</h2>
          <div class="card list">
            {#each related as id}
              <button type="button" class="row" onclick={() => show(id)}>
                <span class="rt">{pack.topics[id].title}</span>
                <Icon name="chevron" size={18} />
              </button>
            {/each}
          </div>
        </section>
      {/if}

      <p class="disc">{pack.ui.disclaimer}</p>
    {:else}
      <header>
        <BackButton fallback="/ayarlar" />
        <h1>{pack.ui.title}</h1>
      </header>

      <label class="search">
        <Icon name="search" size={18} />
        <span class="sr-only">{pack.ui.searchLabel}</span>
        <input type="search" bind:value={q} placeholder={pack.ui.searchPh} autocomplete="off" enterkeyhint="search" />
      </label>

      <h2 class="count" aria-live="polite">
        {#if results.length > 0}{pack.ui.topicCount.replace("{count}", String(results.length))}{:else}{pack.ui.noResult.replace("{q}", q.trim())}{/if}
      </h2>

      {#each groups as g (g.id)}
        <section aria-labelledby={`sec-${g.id}`}>
          <h2 class="subh sec" id={`sec-${g.id}`}>{g.title}</h2>
          <div class="card list">
            {#each g.topics as { id, topic: tp } (id)}
              <button type="button" class="row" onclick={() => show(id)}>
                <span class="rt">
                  <b>{tp.title}</b>
                  <span>{tp.summary}</span>
                </span>
                <Icon name="chevron" size={18} />
              </button>
            {/each}
          </div>
        </section>
      {/each}

      <p class="disc">{pack.ui.disclaimer}</p>
    {/if}
  </div>
</main>

<style>
  header { display: flex; align-items: center; gap: 12px; }
  h1 { font-weight: 800; font-size: 24px; letter-spacing: -0.4px; line-height: 1.15; text-wrap: balance; }
  .lead { margin: 0; font-size: 16px; line-height: 1.5; color: var(--text-3); }
  .search { display: flex; align-items: center; gap: 10px; height: 48px; border-radius: 14px; background: var(--card); border: 1px solid var(--line-strong); padding-inline: 14px; color: var(--text-2); }
  .search:focus-within { outline: 2px solid var(--primary); outline-offset: 1px; }
  .search input { border: 0; flex: 1; min-width: 0; height: 44px; font-size: 15px; background: transparent; color: var(--text); outline: none; font-family: var(--font-body); }
  .count { margin: 0; font-size: 13px; font-weight: 500; color: var(--text-2); }
  .sec { padding-block-end: 10px; }
  .list { display: flex; flex-direction: column; padding: 4px 14px; }
  .row { width: 100%; background: transparent; border: 0; padding-block: 10px; text-align: start; font-family: var(--font-body); color: var(--text); }
  .row + .row { border-top: 1px solid var(--line-soft); }
  .rt { display: flex; flex-direction: column; gap: 2px; flex: 1; min-width: 0; font-size: 15px; font-weight: 600; }
  .rt b { font-weight: 600; font-size: 15px; }
  .rt span { font-size: 13px; font-weight: 400; color: var(--text-2); line-height: 1.4; }
  .row > :global(svg) { flex-shrink: 0; color: var(--icon-muted, var(--text-2)); }

  .steps { margin: 0; padding: 14px 16px; list-style: none; counter-reset: step; display: flex; flex-direction: column; gap: 14px; }
  .steps li { display: flex; gap: 12px; align-items: flex-start; counter-increment: step; }
  .steps li::before { content: counter(step); flex-shrink: 0; width: 28px; height: 28px; border-radius: 999px; background: var(--primary-soft); color: var(--primary-ink); display: flex; align-items: center; justify-content: center; font-size: 14px; font-weight: 700; font-variant-numeric: tabular-nums; }
  .txt { flex: 1; min-width: 0; font-size: 15px; line-height: 1.55; color: var(--text-3); padding-block-start: 2px; }

  .scn { padding: 16px; display: flex; flex-direction: column; gap: 10px; }
  .scn p { margin: 0; font-size: 15px; line-height: 1.55; color: var(--text-3); }
  .tag { align-self: flex-start; padding: 4px 8px; border-radius: 8px; background: var(--primary-soft); color: var(--primary-ink); font-size: 12px; font-weight: 700; }

  .tip { display: flex; gap: 10px; align-items: flex-start; padding: 12px 14px; border-radius: 14px; background: var(--card-alt, var(--card)); border: 1px solid var(--line); color: var(--text-3); }
  .tip :global(svg) { flex-shrink: 0; margin-block-start: 2px; color: var(--primary); }
  .tip p { margin: 0; font-size: 14px; line-height: 1.5; }
  .disc { margin: 0; font-size: 12px; line-height: 1.5; color: var(--text-2); }
</style>
