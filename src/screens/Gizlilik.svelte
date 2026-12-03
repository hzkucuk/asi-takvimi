<script lang="ts">
  import Icon, { type IconName } from "../components/Icon.svelte";
  import BackButton from "../components/BackButton.svelte";
  import { router, goBack } from "../lib/router.svelte";

  // Ayarlar'dan (?bilgi) açıldığında yalnızca bilgi sayfasıdır.
  const info = $derived(router.route.query.has("bilgi"));

  const items: { icon: IconName; title: string; text: string }[] = [
    { icon: "shield", title: "Hesap yok, bulut yok", text: "Çocuğunuzun sağlık bilgileri telefonunuzdan çıkmaz." },
    { icon: "download", title: "Şifreli yedek sizde", text: "Telefon değiştirirken parolayla korunan yedek dosyasını taşırsınız." },
    { icon: "info", title: "Hatırlatma amaçlıdır", text: "Tıbbi tavsiye değildir. Esas olan aile hekiminiz ve resmi kayıtlardır." },
  ];
</script>

<main class="screen">
  <div class="scroll pad24 body">
    <header>
      <BackButton fallback={info ? "/ayarlar" : "/karsilama"} />
      {#if !info}<a class="linkbtn" href="#/cocuk-ekle">Atla</a>{/if}
    </header>

    <span class="badge"><Icon name="phone" size={36} stroke={1.8} /></span>

    <div class="copy">
      <h1>Bilgileriniz yalnızca bu telefonda.</h1>
      <p>Hesap açmanız gerekmiyor. Hiçbir veri sunucuya gönderilmiyor, reklam ya da analiz aracı yok.</p>
    </div>

    <ul>
      {#each items as it (it.title)}
        <li class="card">
          <span class="ic"><Icon name={it.icon} size={22} /></span>
          <div>
            <b>{it.title}</b>
            <span>{it.text}</span>
          </div>
        </li>
      {/each}
    </ul>

    <p class="note">Sesli asistan (Siri, Google Asistan/Gemini) kullanırsanız söyledikleriniz Apple'a veya Google'a iletilir. Uygulama sesli asistana yalnızca çocuk adı ve sıradaki aşı bilgisini verir.</p>

    {#if info}
      <button type="button" class="btn outline end" onclick={() => goBack("/ayarlar")}>Tamam</button>
    {:else}
      <div class="dots" aria-hidden="true"><span></span><span class="on"></span><span></span></div>
      <a class="btn" href="#/cocuk-ekle">Anladım, devam</a>
    {/if}
  </div>
</main>

<style>
  .body { gap: 24px; padding-bottom: calc(env(safe-area-inset-bottom, 0px) + 28px); }
  header { display: flex; justify-content: space-between; align-items: center; }
  .badge { width: 72px; height: 72px; flex-shrink: 0; border-radius: 22px; background: var(--primary-soft); color: var(--primary); display: flex; align-items: center; justify-content: center; }
  .copy { display: flex; flex-direction: column; gap: 10px; }
  h1 { font-weight: 800; font-size: 28px; line-height: 1.2; letter-spacing: -0.5px; }
  p { font-size: 16px; line-height: 1.5; color: var(--text-2); }
  .note { font-size: 14px; line-height: 1.45; }
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 12px; }
  li { display: flex; gap: 14px; align-items: flex-start; padding: 16px; }
  .ic { color: var(--primary); margin-top: 1px; flex-shrink: 0; display: flex; }
  li div { display: flex; flex-direction: column; gap: 4px; }
  li b { font-weight: 600; font-size: 15px; }
  li span:not(.ic) { font-size: 14px; line-height: 1.45; color: var(--text-2); }
  .end { margin-top: auto; }
</style>
