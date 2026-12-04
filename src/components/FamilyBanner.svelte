<script lang="ts">
  import { family, sendChanges } from "../lib/family.svelte";
  import { t } from "../lib/i18n.svelte";
  import Icon from "./Icon.svelte";

  const count = $derived(family.status?.in_family ? family.status.pending_changes : 0);
</script>

{#if count > 0}
  <div class="banner fam" role="status">
    <Icon name="share" size={18} />
    <span class="tx">{t("family.banner", { count })}</span>
    <button type="button" class="send" disabled={family.sending} onclick={() => sendChanges()}>{t("family.banner.send")}</button>
  </div>
{/if}

<style>
  .fam { padding-block: 6px; padding-inline: 14px 6px; }
  .fam > :global(svg) { flex-shrink: 0; }
  .tx { flex: 1; min-width: 0; line-height: 1.35; }
  .send {
    min-height: 44px; min-width: 72px; padding: 0 16px; border: 0; border-radius: 999px; flex-shrink: 0;
    background: var(--primary-solid); color: var(--on-primary); font-weight: 700; font-size: 14px;
  }
  .send:disabled { opacity: 0.6; }
</style>
