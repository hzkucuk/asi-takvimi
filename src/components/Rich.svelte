<script lang="ts">
  // **kalın** işaretli metni düz metin + <strong> olarak basar; HTML dizgesi ya da {@html} yok.
  import { parseRich } from "../lib/help/types";
  interface Props { text: string }
  let { text }: Props = $props();
  const segs = $derived(parseRich(text));
</script>

{#each segs as seg}{#if seg.b}<strong>{seg.t}</strong>{:else}{seg.t}{/if}{/each}
