<script lang="ts">
  import Icon from "../components/Icon.svelte";
</script>

<main class="screen">
  <div class="scroll pad24 body">
    <header>
      <div class="brand">
        <span class="logo"><Icon name="shieldCheck" size={20} /></span>
        <span class="name">Aşı Takvimi</span>
      </div>
      <a class="linkbtn" href="#/cocuk-ekle">Atla</a>
    </header>

    <!-- Süsleme: örnek bir kart gösterimi (gerçek veri değil) -->
    <div class="hero" aria-hidden="true">
      <span class="blob a"></span>
      <span class="blob b"></span>
      <div class="sample">
        <div class="who">
          <span class="av">D</span>
          <span class="meta"><b>Defne</b><small>8 aylık</small></span>
        </div>
        <div class="bar"><span></span></div>
        <div class="note"><Icon name="bell" size={18} /><span>KKK ek doz · 11 gün kaldı</span></div>
      </div>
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
  .body { gap: 28px; padding-bottom: calc(env(safe-area-inset-bottom, 0px) + 28px); }
  header { display: flex; justify-content: space-between; align-items: center; }
  .brand { display: flex; align-items: center; gap: 10px; }
  .logo { width: 36px; height: 36px; border-radius: 11px; background: var(--primary-solid); color: var(--on-primary); display: flex; align-items: center; justify-content: center; }
  .name { font-family: var(--font-head); font-weight: 800; font-size: 18px; letter-spacing: -0.2px; }
  .hero { height: 300px; flex-shrink: 0; border-radius: 28px; background: var(--primary-soft); position: relative; overflow: hidden; display: flex; align-items: center; justify-content: center; }
  .blob { position: absolute; border-radius: 50%; }
  .a { width: 260px; height: 260px; background: var(--card); opacity: 0.35; left: -60px; top: -70px; }
  .b { width: 180px; height: 180px; background: var(--av1-bg); right: -40px; bottom: -50px; }
  .sample { position: relative; width: 220px; background: var(--card); border-radius: 20px; padding: 16px; box-shadow: 0 12px 32px var(--shadow); display: flex; flex-direction: column; gap: 10px; }
  .who { display: flex; align-items: center; gap: 10px; }
  .av { width: 34px; height: 34px; border-radius: 50%; background: var(--av1-bg); color: var(--av1-fg); display: flex; align-items: center; justify-content: center; font-family: var(--font-head); font-weight: 800; font-size: 14px; }
  .meta { display: flex; flex-direction: column; }
  .meta b { font-weight: 600; font-size: 14px; }
  .meta small { font-size: 12px; color: var(--text-2); }
  .bar { height: 8px; border-radius: 4px; background: var(--track); overflow: hidden; }
  .bar span { display: block; width: 62%; height: 8px; background: var(--primary-solid); }
  .note { display: flex; align-items: center; gap: 8px; padding: 10px; border-radius: 12px; background: var(--bg); color: var(--amber); }
  .note span { font-size: 12px; font-weight: 500; color: var(--text); }
  .copy { display: flex; flex-direction: column; gap: 12px; }
  h1 { font-weight: 800; font-size: 30px; line-height: 1.15; letter-spacing: -0.6px; }
  p { font-size: 16px; line-height: 1.5; color: var(--text-2); }
  .dots { margin-top: auto; }
</style>
