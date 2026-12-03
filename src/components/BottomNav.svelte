<script lang="ts">
  import Icon, { type IconName } from "./Icon.svelte";

  interface Props { active: "bugun" | "cocuklar" | "rehber" | "ayarlar" }
  let { active }: Props = $props();

  const items: { id: Props["active"]; label: string; href: string; icon: IconName }[] = [
    { id: "bugun", label: "Bugün", href: "#/bugun", icon: "home" },
    { id: "cocuklar", label: "Çocuklar", href: "#/cocuklar", icon: "users" },
    { id: "rehber", label: "Rehber", href: "#/rehber", icon: "book" },
    { id: "ayarlar", label: "Ayarlar", href: "#/ayarlar", icon: "settings" },
  ];
</script>

<nav aria-label="Ana menü">
  {#each items as it (it.id)}
    <a href={it.href} class:on={active === it.id} aria-current={active === it.id ? "page" : undefined}>
      <Icon name={it.icon} />{it.label}
    </a>
  {/each}
</nav>

<style>
  nav {
    display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); background: var(--card);
    border-top: 1px solid var(--line);
    padding: 8px calc(8px + env(safe-area-inset-right, 0px)) calc(env(safe-area-inset-bottom, 0px) + 12px) calc(8px + env(safe-area-inset-left, 0px));
  }
  a {
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px;
    min-height: 48px; padding: 6px 0; color: var(--text-2); text-decoration: none; font-size: 12px; font-weight: 500;
  }
  a.on { color: var(--primary); font-weight: 700; }
</style>
