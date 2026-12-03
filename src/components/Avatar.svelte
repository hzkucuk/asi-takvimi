<script lang="ts">
  import { initialOf } from "../lib/date";

  interface Props { name: string; color: number; size?: number }
  let { name, color, size = 40 }: Props = $props();
  const tone = $derived(((color % 4) + 4) % 4);
</script>

<span
  class="av av{tone}" aria-hidden="true"
  style:width="{size}px" style:height="{size}px" style:font-size="{Math.round(size * 0.4)}px"
>{initialOf(name)}</span>

<style>
  .av {
    border-radius: 50%; display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0;
    font-family: var(--font-head); font-weight: 800;
  }
  .av0 { background: var(--av0-bg); color: var(--av0-fg); }
  .av1 { background: var(--av1-bg); color: var(--av1-fg); }
  .av2 { background: var(--av2-bg); color: var(--av2-fg); }
  .av3 { background: var(--av3-bg); color: var(--av3-fg); }
</style>
