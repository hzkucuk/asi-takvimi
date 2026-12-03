<script lang="ts">
  import { app } from "../lib/state.svelte";
  import { trLower } from "../lib/date";
  import BottomNav from "../components/BottomNav.svelte";

  let q = $state("");
  const vaccines = $derived(app.catalog?.asilar ?? []);
  const needle = $derived(trLower(q.trim()));
  const list = $derived(
    needle ? vaccines.filter((v) => trLower(`${v.ad} ${v.kisa_ad} ${v.tam_ad} ${v.aciklama}`).includes(needle)) : vaccines,
  );
  const ozelHref = $derived(
    app.children.length === 1 ? `#/cocuk/${app.children[0].id}/ozel` : app.children.length > 1 ? "#/ozel" : null,
  );
  const upper = (s: string) => s.toLocaleUpperCase("tr-TR");
</script>

<main class="screen">
  <header>
    <h1>Aşı rehberi</h1>
    <label class="search">
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="11" cy="11" r="7"></circle><path d="M20 20l-3.5-3.5"></path></svg>
      <span class="sr-only">Aşı ara</span>
      <input type="search" bind:value={q} placeholder="Aşı ya da hastalık ara" autocomplete="off" enterkeyhint="search" />
    </label>
  </header>

  <div class="list">
    <span class="eyebrow" aria-live="polite">{upper(`Ulusal takvim · ${list.length} aşı`)}</span>
    {#each list as v (v.kod)}
      <a class="v" href="#/asi/{encodeURIComponent(v.kod)}">
        <span class="code">{v.kisa_ad}</span>
        <span class="vt">
          <b>{v.ad}</b>
          <span>{v.aciklama}</span>
        </span>
        <span class="dz">{v.dozlar.length === 1 ? "1 doz" : `${v.dozlar.length} doz`}</span>
      </a>
    {:else}
      <p class="none">"{q.trim()}" için sonuç bulunamadı.</p>
    {/each}

    {#if !needle}
      <span class="eyebrow sec">{upper("Program dışı (özel) aşılar")}</span>
      {#if ozelHref}
        <a class="v col" href={ozelHref}>
          <b>Rotavirüs, meningokok, grip, HPV</b>
          <span>Ücretsiz programda değil. Doktorunuz önerirse çocuğunuzun takvimine ekleyebilirsiniz.</span>
        </a>
      {:else}
        <div class="v col">
          <b>Rotavirüs, meningokok, grip, HPV</b>
          <span>Ücretsiz programda değil. Doktorunuz önerirse, çocuk ekledikten sonra takvime ekleyebilirsiniz.</span>
        </div>
      {/if}
    {/if}

    {#if app.catalog}
      <p class="src">Kaynak: {app.catalog.kaynak_ozet}. Bilgilendirme amaçlıdır.</p>
    {/if}
  </div>
  <BottomNav active="rehber" />
</main>

<style>
  header { padding: var(--top) calc(20px + env(safe-area-inset-right, 0px)) 12px calc(20px + env(safe-area-inset-left, 0px)); display: flex; flex-direction: column; gap: 14px; }
  h1 { font-weight: 800; font-size: 28px; letter-spacing: -0.5px; }
  .search { display: flex; align-items: center; gap: 10px; height: 48px; border-radius: 14px; background: var(--card); border: 1px solid var(--line-strong); padding: 0 14px; color: var(--text-2); }
  .search:focus-within { outline: 2px solid var(--primary); outline-offset: 1px; }
  .search input { border: 0; flex: 1; min-width: 0; height: 44px; font-size: 15px; background: transparent; color: var(--text); outline: none; }
  .list { flex: 1; min-height: 0; overflow-y: auto; padding: 0 calc(20px + env(safe-area-inset-right, 0px)) 16px calc(20px + env(safe-area-inset-left, 0px)); display: flex; flex-direction: column; gap: 10px; }
  .sec { padding-top: 8px; }
  .v { display: flex; align-items: center; gap: 12px; background: var(--card); border-radius: 16px; padding: 14px; text-decoration: none; color: var(--text); }
  .v.col { flex-direction: column; align-items: flex-start; gap: 4px; }
  .v.col b { font-weight: 600; font-size: 15px; }
  .v.col span { font-size: 13px; color: var(--text-2); line-height: 1.4; }
  .code { min-width: 48px; max-width: 76px; min-height: 32px; padding: 4px 6px; border-radius: 9px; background: var(--primary-soft); color: var(--primary-ink); display: flex; align-items: center; justify-content: center; text-align: center; font-size: 12px; font-weight: 700; flex-shrink: 0; overflow-wrap: anywhere; }
  .vt { display: flex; flex-direction: column; gap: 2px; flex: 1; min-width: 0; }
  .vt b { font-weight: 600; font-size: 15px; }
  .vt span { font-size: 13px; color: var(--text-2); line-height: 1.4; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .dz { font-size: 12px; color: var(--text-2); white-space: nowrap; }
  .none { color: var(--text-2); font-size: 14px; padding: 12px 4px; }
  .src { margin-top: 4px; font-size: 12px; line-height: 1.5; color: var(--text-2); }
</style>
