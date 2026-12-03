<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    open: boolean;
    title: string;
    onclose: () => void;
    children: Snippet;
  }
  let { open, title, onclose, children }: Props = $props();
  let el = $state<HTMLDialogElement>();
  const uid = $props.id();

  $effect(() => {
    if (!el) return;
    if (open && !el.open) el.showModal();
    else if (!open && el.open) el.close();
  });
</script>

<dialog bind:this={el} aria-labelledby="{uid}-t" onclose={onclose}>
  {#if open}
    <h2 id="{uid}-t">{title}</h2>
    {@render children()}
  {/if}
</dialog>

<style>
  dialog {
    border: 0; border-radius: 22px; padding: 22px 20px 18px; background: var(--card); color: var(--text);
    width: min(92vw, 420px); max-height: 90dvh; overflow: auto; box-shadow: 0 20px 50px var(--shadow);
  }
  dialog::backdrop { background: var(--scrim); }
  h2 { font-weight: 800; font-size: 20px; margin-bottom: 12px; }
</style>
