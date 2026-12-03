<script lang="ts">
  import BackButton from "../components/BackButton.svelte";
  import Icon from "../components/Icon.svelte";
  import { app } from "../lib/state.svelte";
</script>

<main class="screen">
  <div class="scroll">
    <header>
      <BackButton fallback="/ayarlar" />
      <h1>Sağlık uyarısı</h1>
    </header>

    <div class="warncard">
      <Icon name="warning" size={22} />
      <p>Yüksek ateş, nefes darlığı ya da sizi endişelendiren her durumda hemen doktorunuza başvurun.</p>
    </div>

    <section class="card">
      <p>Aşı Takvimi bir hatırlatma aracıdır; tıbbi tavsiye vermez ve doktor muayenesinin yerini tutmaz.</p>
      <p>Aşı zamanlaması çocuğunuzun sağlık durumuna göre değişebilir. Aşı tarihleri için aile hekiminize ya da aile sağlığı merkezinize danışın; resmi kayıtlar ve aşı kartı esastır.</p>
      {#if app.catalog}
        <p class="src">Kaynak: {app.catalog.kaynak_ozet}</p>
        <p class="src url">{app.catalog.kaynak_url}</p>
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
