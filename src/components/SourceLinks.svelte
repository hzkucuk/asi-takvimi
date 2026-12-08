<script lang="ts">
  import { api, type SourceLink } from "../lib/api";
  import { showToast } from "../lib/toast.svelte";
  import { errorText, t } from "../lib/i18n.svelte";
  import Icon from "./Icon.svelte";

  // Tıbbi bilginin resmî kaynakları, dokununca sistem tarayıcısında açılır (App Store 1.4.1).
  // Adresler Rust'ta sabittir; burada yalnızca görünen alan adı durur.
  interface Props { links: SourceLink[]; rows?: boolean }
  let { links, rows = false }: Props = $props();

  const HOST: Record<SourceLink, string> = {
    schedule: "asi.saglik.gov.tr",
    card: "hsgm.saglik.gov.tr",
    updates: "asi.saglik.gov.tr",
    adult: "asi.saglik.gov.tr",
    who_growth: "who.int",
  };

  let busy = $state(false);
  async function open(link: SourceLink) {
    if (busy) return;
    busy = true;
    try {
      await api.openSource(link);
    } catch (e) {
      showToast(errorText(e), "error");
    } finally {
      busy = false;
    }
  }
</script>

<ul class="links" class:rows>
  {#each links as link (link)}
    <li>
      <button type="button" class="link" disabled={busy} aria-label={t("src.openAria", { name: t(`src.${link}`) })} onclick={() => open(link)}>
        <span class="txt">
          <span class="name">{t(`src.${link}`)}</span>
          <span class="host" dir="ltr">{HOST[link]}</span>
        </span>
        <Icon name="chevron" size={18} />
      </button>
    </li>
  {/each}
</ul>

<style>
  .links { list-style: none; margin: 8px 0 0; padding: 0; display: flex; flex-direction: column; gap: 6px; }
  .link {
    width: 100%; display: flex; align-items: center; justify-content: space-between; gap: 10px;
    min-height: 44px; padding: 8px 12px; border-radius: 12px;
    border: 1px solid var(--line); background: var(--card); color: var(--text);
    font: inherit; text-align: start; cursor: pointer;
  }
  .link:disabled { opacity: 0.6; }
  .txt { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .name { font-size: 14px; font-weight: 600; color: var(--primary-ink); text-decoration: underline; text-underline-offset: 2px; }
  .host { font-size: 12px; opacity: 0.7; }
  .rows { gap: 0; margin: 0; }
  .rows .link { border: 0; border-radius: 0; background: transparent; padding: 12px 0; }
  .rows li + li .link { border-top: 1px solid var(--line); }
</style>
