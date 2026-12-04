<script lang="ts">
  import Icon, { type IconName } from "./Icon.svelte";
  import { t, type MessageKey } from "../lib/i18n.svelte";

  interface Props { active: "bugun" | "cocuklar" | "rehber" | "ayarlar" }
  let { active }: Props = $props();

  const items: { id: Props["active"]; label: MessageKey; href: string; icon: IconName }[] = [
    { id: "bugun", label: "nav.today", href: "#/bugun", icon: "home" },
    { id: "cocuklar", label: "nav.children", href: "#/cocuklar", icon: "users" },
    { id: "rehber", label: "nav.guide", href: "#/rehber", icon: "book" },
    { id: "ayarlar", label: "nav.settings", href: "#/ayarlar", icon: "settings" },
  ];
</script>

<nav aria-label={t("nav.main")}>
  {#each items as it (it.id)}
    <a href={it.href} class:on={active === it.id} aria-current={active === it.id ? "page" : undefined}>
      <Icon name={it.icon} />{t(it.label)}
    </a>
  {/each}
</nav>

<style>
  /* Yüzen hap: altta güvenli alan payı, etkin sekme dolu. */
  nav {
    display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 4px;
    margin: 0 calc(14px + env(safe-area-inset-right, 0px)) calc(env(safe-area-inset-bottom, 0px) + 12px) calc(14px + env(safe-area-inset-left, 0px));
    padding: 6px; border-radius: 999px; background: var(--card);
    box-shadow: 0 10px 28px var(--shadow);
  }
  a {
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 2px;
    min-height: 52px; border-radius: 999px; color: var(--text-2); text-decoration: none; font-size: 11px; font-weight: 600;
    transition: background-color 200ms cubic-bezier(0.16, 1, 0.3, 1), color 200ms cubic-bezier(0.16, 1, 0.3, 1);
  }
  a.on { background: var(--primary-solid); color: var(--on-primary); font-weight: 700; }
</style>
