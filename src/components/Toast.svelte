<script lang="ts">
  import { dismissToast, toasts } from "../lib/toast.svelte";
  import { t } from "../lib/i18n.svelte";
</script>

<div class="stack" aria-live="polite">
  {#each toasts.list as item (item.id)}
    <div class="toast" class:error={item.kind === "error"} role={item.kind === "error" ? "alert" : "status"}>
      <span>{item.text}</span>
      <button type="button" aria-label={t("common.close")} onclick={() => dismissToast(item.id)}>×</button>
    </div>
  {/each}
</div>

<style>
  .stack {
    position: fixed; inset-inline: 0; z-index: 50; display: flex; flex-direction: column; align-items: center; gap: 8px;
    bottom: calc(env(safe-area-inset-bottom, 0px) + 84px); padding: 0 16px; pointer-events: none;
  }
  .toast {
    pointer-events: auto; display: flex; align-items: center; gap: 8px; max-width: 520px;
    background: var(--text); color: var(--bg); border-radius: 14px; padding-block: 12px; padding-inline: 16px 8px;
    font-size: 14px; line-height: 1.4; box-shadow: 0 8px 24px var(--shadow);
  }
  .toast.error { background: var(--danger-solid); color: var(--on-danger); }
  button {
    background: transparent; border: 0; color: inherit; font-size: 22px; line-height: 1;
    width: 44px; height: 44px; margin: -10px 0; flex-shrink: 0;
  }
</style>
