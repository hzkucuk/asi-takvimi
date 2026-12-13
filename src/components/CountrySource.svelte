<script lang="ts">
  // Türkiye dışındaki ülke takvimlerinin kaynak satırı ve resmî sayfa bağlantısı.
  // Adres Rust'taki gömülü katalogdan açılır; burada yalnızca görünen alan adı durur.
  import { api, type CatalogCountry } from "../lib/api";
  import { countryName } from "../lib/catalog-i18n";
  import { errorText, i18n, t } from "../lib/i18n.svelte";
  import { showToast } from "../lib/toast.svelte";
  import Icon from "./Icon.svelte";

  interface Props { country: CatalogCountry }
  let { country }: Props = $props();

  const host = $derived.by(() => {
    try { return new URL(country.kaynak_url).host; } catch { return ""; }
  });

  let busy = $state(false);
  async function open() {
    if (busy) return;
    busy = true;
    try {
      await api.openCountrySource(country.ulke);
    } catch (e) {
      showToast(errorText(e), "error");
    } finally {
      busy = false;
    }
  }
</script>

{#if country.duyuru}
  <p class="notice">{country.duyuru[i18n.lang as "tr" | "en" | "ar"] ?? country.duyuru.tr}</p>
{/if}
<p class="src">{t("country.source", { country: countryName(country), version: country.surum })}</p>
{#if host}
  <button type="button" class="link" disabled={busy} aria-label={t("src.openAria", { name: t("country.sourceLink") })} onclick={open}>
    <span class="txt">
      <span class="name">{t("country.sourceLink")}</span>
      <span class="host" dir="ltr">{host}</span>
    </span>
    <Icon name="chevron" size={18} />
  </button>
{/if}

<style>
  .src { font-size: 12px; line-height: 1.5; color: var(--text-2); margin: 0; }
  .notice { font-size: 13px; line-height: 1.5; color: var(--warn-ink); background: var(--warn-soft); border: 1px solid var(--warn-line); border-radius: 12px; padding: 10px 12px; margin: 0 0 8px; }
  .link {
    width: 100%; display: flex; align-items: center; justify-content: space-between; gap: 10px; margin-top: 8px;
    min-height: 44px; padding: 8px 12px; border-radius: 12px;
    border: 1px solid var(--line); background: var(--card); color: var(--text);
    font: inherit; text-align: start; cursor: pointer;
  }
  .link:disabled { opacity: 0.6; }
  .txt { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .name { font-size: 14px; font-weight: 600; color: var(--primary-ink); text-decoration: underline; text-underline-offset: 2px; }
  .host { font-size: 12px; opacity: 0.7; }
</style>
