<script lang="ts">
  import Nazar from "../components/Nazar.svelte";
</script>

<main class="screen glass drench">
  <div class="scroll pad24 body">
    <header>
      <span class="name">Aşı Takvimi</span>
      <a class="linkbtn skip" href="#/cocuk-ekle">Atla</a>
    </header>

    <div class="hero">
      <Nazar size={300} pin label="Nazar boncuğu; gözbebeğinde bir bebek yüzü" />
    </div>

    <div class="copy">
      <h1>Hiçbir aşıyı kaçırmayın.</h1>
      <p>Sağlık Bakanlığı'nın güncel takvimi, doğum tarihini girdiğiniz anda hazır. Zamanı gelince size hatırlatırız.</p>
    </div>

    <div class="dots" aria-hidden="true"><span class="on"></span><span></span><span></span></div>
    <a class="btn" href="#/gizlilik">Başlayalım</a>
  </div>
</main>

<style>
  .drench { border-radius: 0; }
  .body { gap: 22px; padding-bottom: calc(env(safe-area-inset-bottom, 0px) + 28px); }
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
  .btn { background: #ffffff; color: var(--deep); box-shadow: 0 12px 30px rgba(2, 8, 30, 0.45); }
</style>
