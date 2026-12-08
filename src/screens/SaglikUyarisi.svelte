<script lang="ts">
  import BackButton from "../components/BackButton.svelte";
  import SourceLinks from "../components/SourceLinks.svelte";
  import Icon from "../components/Icon.svelte";
  import { app } from "../lib/state.svelte";
  import { sourceSummary } from "../lib/catalog-i18n";
  import { t } from "../lib/i18n.svelte";
</script>

<main class="screen">
  <div class="scroll">
    <header>
      <BackButton fallback="/ayarlar" />
      <h1>{t("warning.title")}</h1>
    </header>

    <div class="warncard">
      <Icon name="warning" size={22} />
      <p>{t("warning.p1")}</p>
    </div>

    <section class="card">
      <p>{t("warning.p2")}</p>
      <p>{t("warning.p3")}</p>
      {#if app.catalog}
        <p class="src">{t("warning.source", { source: sourceSummary(app.catalog) })}</p>
        <SourceLinks links={["schedule", "card"]} />
        <p class="src url" dir="ltr">{app.catalog.kaynak_url}</p>
      {/if}
    </section>
  </div>
</main>

<style>
  header { display: flex; align-items: center; gap: 12px; }
  h1 { font-weight: 800; font-size: 20px; }
  section { padding: 18px; display: flex; flex-direction: column; gap: 12px; font-size: 15px; line-height: 1.55; color: var(--text-3); }
  .src { font-size: 12px; color: var(--text-2); line-height: 1.5; }
  .url { overflow-wrap: anywhere; }
</style>
