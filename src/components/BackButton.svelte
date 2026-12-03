<script lang="ts">
  import { goBack } from "../lib/router.svelte";
  import Icon from "./Icon.svelte";

  interface Props { fallback: string; soft?: boolean }
  let { fallback, soft = false }: Props = $props();
</script>

<button type="button" class="iconbtn" class:soft aria-label="Geri" onclick={() => goBack(fallback)}>
  <Icon name="back" />
</button>
