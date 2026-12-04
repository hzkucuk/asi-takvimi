<script lang="ts">
  import Nazar from "../components/Nazar.svelte";
  import { t } from "../lib/i18n.svelte";
</script>

<main class="screen glass drench">
  <div class="scroll pad24 body">
    <header>
      <span class="name">{t("app.name")}</span>
      <a class="linkbtn skip" href="#/cocuk-ekle">{t("common.skip")}</a>
    </header>

    <div class="hero">
      <Nazar size={300} pin label={t("welcome.nazarLabel")} />
    </div>

    <div class="copy">
      <h1>{t("welcome.title")}</h1>
      <p>{t("welcome.text")}</p>
    </div>

    <div class="dots" aria-hidden="true"><span class="on"></span><span></span><span></span></div>
    <a class="btn" href="#/gizlilik">{t("welcome.start")}</a>
    <a class="linkbtn join" href="#/ayarlar/aile/katil?ilk">{t("welcome.join")}</a>
  </div>
</main>

<style>
  .drench { border-radius: 0; }
  .body { gap: 22px; padding-bottom: calc(var(--inset-bottom) + 28px); }
  header { display: flex; justify-content: space-between; align-items: center; }
  .name { font-family: var(--font-head); font-weight: 800; font-size: 20px; letter-spacing: -0.3px; }
  .skip { color: var(--ice); font-weight: 600; font-size: 16px; }
  .hero { display: flex; justify-content: center; flex-shrink: 0; }
  .hero :global(svg) { width: min(78vw, 300px); height: auto; filter: drop-shadow(0 18px 30px rgba(2, 8, 30, 0.45)); }
  .copy { display: flex; flex-direction: column; gap: 12px; text-align: center; align-items: center; }
  h1 { font-weight: 800; font-size: 38px; line-height: 1.02; letter-spacing: -1px; text-wrap: balance; }
  p { font-size: 17px; line-height: 1.5; color: var(--ice); max-width: 34ch; }
  .dots span { background: rgba(255, 255, 255, 0.3); }
  .dots span.on { background: #ffffff; }
  .join { color: var(--ice); font-weight: 600; font-size: 15px; text-align: center; align-self: center; padding: 6px 12px; }
  .btn { background: #ffffff; color: var(--deep); box-shadow: 0 12px 30px rgba(2, 8, 30, 0.45); }
</style>
