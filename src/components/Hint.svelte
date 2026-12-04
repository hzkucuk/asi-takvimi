<script lang="ts">
  // Bir ekranda yalnızca bir kez gösterilen, kapatılabilir ipucu kartı. Kapatma localStorage'da kalır
  // (lib/help/seen.ts). Kullanım: <Hint id="hint.ring" />
  import Icon from "./Icon.svelte";
  import Rich from "./Rich.svelte";
  import { helpPack, HINT_TOPIC, type HintId } from "../lib/help";
  import { hintSeen, markHintSeen } from "../lib/help/seen";
  import { i18n } from "../lib/i18n.svelte";

  interface Props {
    id: HintId;
    /** "Nasıl yapılır?" bağlantısı; verilmezse ilgili Yardım konusuna (#/yardim/<konu>) gider. */
    href?: string;
    /** Bağlantıyı gizler. */
    noLink?: boolean;
  }
  let { id, href, noLink = false }: Props = $props();

  let dismissed = $state(false);
  const pack = $derived(helpPack(i18n.lang));
  const visible = $derived(!dismissed && !hintSeen(id));
  const link = $derived(href ?? `#/yardim/${HINT_TOPIC[id]}`);

  function dismiss() {
    markHintSeen(id);
    dismissed = true;
  }
</script>

{#if visible}
  <aside class="hint card" role="note" aria-label={pack.ui.tipLabel}>
    <span class="ico"><Icon name="info" size={20} /></span>
    <div class="body">
      <p><Rich text={pack.hints[id]} /></p>
      <div class="acts">
        {#if !noLink}<a class="more" href={link} onclick={dismiss}>{pack.ui.hintMore}</a>{/if}
        <button type="button" class="ok" onclick={dismiss}>{pack.ui.hintDismiss}</button>
      </div>
    </div>
  </aside>
{/if}

<style>
  .hint { display: flex; gap: 12px; align-items: flex-start; padding: 14px; background: var(--primary-soft); color: var(--primary-ink); border-radius: 18px; }
  .ico { flex-shrink: 0; margin-block-start: 1px; }
  .body { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 8px; }
  p { margin: 0; font-size: 14px; line-height: 1.5; }
  .acts { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; justify-content: space-between; }
  .more { min-height: 44px; display: inline-flex; align-items: center; font-size: 14px; font-weight: 600; color: var(--primary-ink); text-underline-offset: 3px; }
  .ok { min-height: 44px; padding-inline: 18px; border-radius: 999px; border: 1px solid var(--line-strong); background: var(--card); color: var(--text); font-family: var(--font-body); font-size: 14px; font-weight: 600; }
</style>
