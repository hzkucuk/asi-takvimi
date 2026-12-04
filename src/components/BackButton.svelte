<script lang="ts">
  import { goBack } from "../lib/router.svelte";
  import Icon from "./Icon.svelte";
  import { t } from "../lib/i18n.svelte";

  interface Props { fallback: string; soft?: boolean }
  let { fallback, soft = false }: Props = $props();
</script>

<button type="button" class="iconbtn" class:soft aria-label={t("common.back")} onclick={() => goBack(fallback)}>
  <Icon name="back" />
</button>
