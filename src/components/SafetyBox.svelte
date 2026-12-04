<script lang="ts">
  import Icon from "./Icon.svelte";
  import { t } from "../lib/i18n.svelte";
  // Sabit güvenlik kutusu: ilaç ya da doz önermez. Her zaman görünür; yüksek ateş ya da
  // dikkat isteyen belirti seçilince (emphasis) uyarı rengine geçer.
  interface Props { emphasis?: boolean }
  let { emphasis = false }: Props = $props();
</script>

<div class="warncard" class:calm={!emphasis} role="note">
  <Icon name="warning" size={22} />
  <div>
    <p><b>{t("after.safety")}</b></p>
    <p class="sub">{t("after.safetyNote")}</p>
  </div>
</div>

<style>
  .sub { margin-top: 6px; font-size: 13px; }
  .calm { background: var(--card); border-color: var(--line); color: var(--text); }
</style>
