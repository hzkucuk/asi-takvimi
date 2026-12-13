<script lang="ts">
  import { app } from "../lib/state.svelte";
  import { countryName, countryOf, localizeVaccine, sourceSummary } from "../lib/catalog-i18n";
  import CountrySource from "../components/CountrySource.svelte";
  import TurkeyDiff from "../components/TurkeyDiff.svelte";
  import { lowerLocale, t } from "../lib/i18n.svelte";
  import BottomNav from "../components/BottomNav.svelte";
  import SourceLinks from "../components/SourceLinks.svelte";

  let q = $state("");
  // Hangi ülkenin takvimi: çocukların ülkeleri (hiç çocuk yoksa Türkiye); seçili çocuğunki önce gelir.
  const countries = $derived.by(() => {
    const active = app.children.find((c) => c.id === app.activeChildId)?.country;
    const set = [...new Set([active, ...app.children.map((c) => c.country)].filter((x): x is string => !!x))];
    return set.length ? set : ["TR"];
  });
  let pickedCountry = $state<string | null>(null);
  const country = $derived(pickedCountry && countries.includes(pickedCountry) ? pickedCountry : countries[0]);
  const countryInfo = $derived(countryOf(app.catalog, country));
  const vaccines = $derived((app.catalog?.asilar ?? []).filter((v) => v.ulke === country));
  const needle = $derived(lowerLocale(q.trim()));
  // Çeviri bindirilmiş metin gösterilir; arama hem çeviride hem Türkçe özgün adlarda (hekimin söylediği) eşleşir.
  const shown = $derived(vaccines.map((v) => ({ v: localizeVaccine(v), orig: v })));
  const list = $derived(
    needle
      ? shown.filter(({ v, orig }) =>
          lowerLocale(`${v.ad} ${v.kisa_ad} ${v.tam_ad} ${v.aciklama} ${orig.ad} ${orig.kisa_ad} ${orig.tam_ad}`).includes(needle),
        )
      : shown,
  );
  const ozelHref = $derived(
    app.children.length === 1 ? `#/cocuk/${app.children[0].id}/ozel` : app.children.length > 1 ? "#/ozel" : null,
  );
</script>

<main class="screen">
  <header>
    <h1>{t("guide.title")}</h1>
    <label class="search">
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="11" cy="11" r="7"></circle><path d="M20 20l-3.5-3.5"></path></svg>
      <span class="sr-only">{t("guide.searchLabel")}</span>
      <input type="search" bind:value={q} placeholder={t("guide.searchPh")} autocomplete="off" enterkeyhint="search" />
    </label>
  </header>

  <div class="list">
    {#if countries.length > 1}
      <div class="kids" role="group" aria-label={t("guide.countryPick")}>
        {#each countries as c (c)}
          <button type="button" class="chip" aria-pressed={c === country} onclick={() => (pickedCountry = c)}>{countryName(countryOf(app.catalog, c))}</button>
        {/each}
      </div>
    {/if}
    <h2 class="subh" aria-live="polite">{t("guide.heading", { count: list.length })}</h2>
    {#each list as { v } (v.kod)}
      <a class="v" href="#/asi/{encodeURIComponent(v.kod)}">
        <span class="code">{v.kisa_ad}</span>
        <span class="vt">
          <b>{v.ad}</b>
          <span>{v.aciklama}</span>
        </span>
        <span class="dz">{t("guide.doses", { count: v.dozlar.length })}</span>
      </a>
    {:else}
      <p class="none">{t("guide.noResult", { q: q.trim() })}</p>
    {/each}

    {#if !needle && country !== "TR"}
      <TurkeyDiff {country} />
    {/if}

    {#if !needle}
      <h2 class="subh sec">{t("guide.otherHeading")}</h2>
      {#if ozelHref}
        <a class="v col" href={ozelHref}>
          <b>{t("guide.otherTitle")}</b>
          <span>{t("guide.otherTextWithChild")}</span>
        </a>
      {:else}
        <div class="v col">
          <b>{t("guide.otherTitle")}</b>
          <span>{t("guide.otherTextNoChild")}</span>
        </div>
      {/if}
    {/if}

    {#if !needle && country === "TR"}
      <!-- Gebelik bilgisi yalnızca Sağlık Bakanlığı Aşı Portalı "Erişkin Aşılama" sayfasından (doğrulandı, 2026-12-04):
           https://asi.saglik.gov.tr/kimlere-asi-yapilir/eriskin-asilama.html
           ("tüm gebelere grip aşısı uygulaması gereklidir", gebeliğin her döneminde, tek doz, her gebelikte tekrar;
           tetanos Td/Tdab gebelere uygulanır). Zamanlama/şema yazılmadı; hekime bırakıldı. -->
      <h2 class="subh sec">{t("guide.preg.title")}</h2>
      <div class="v col preg">
        <span>{t("guide.preg.text")}</span>
        <span>{t("guide.preg.doctor")}</span>
        <span class="psrc">{t("guide.preg.source")}</span>
        <SourceLinks links={["adult"]} />
      </div>
    {/if}

    {#if app.catalog && country === "TR"}
      <p class="src">{t("guide.source", { source: sourceSummary(app.catalog) })}</p>
      <SourceLinks links={["schedule", "card", "updates"]} />
    {:else if countryInfo}
      <CountrySource country={countryInfo} />
    {/if}
  </div>
  <BottomNav active="rehber" />
</main>

<style>
  .kids { display: flex; gap: 8px; flex-wrap: wrap; }
  .chip { height: 40px; padding: 0 14px; border-radius: 20px; border: 1px solid var(--line-strong); background: var(--card); font-size: 14px; font-weight: 600; }
  .chip[aria-pressed="true"] { background: var(--primary-solid); border-color: var(--primary-solid); color: var(--on-primary); }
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
  .preg { gap: 8px; }
  .psrc { font-size: 12px; overflow-wrap: anywhere; }
  .src { margin-top: 4px; font-size: 12px; line-height: 1.5; color: var(--text-2); }
</style>
