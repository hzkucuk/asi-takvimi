<script lang="ts" module>
  export type Hair = "curl" | "tuft" | "hat" | "bun";
  export const HAIRS: Hair[] = ["curl", "tuft", "hat", "bun"];
</script>

<script lang="ts">
  // Bebek yüzü çizimi (viewBox 0 0 200 200, baş merkezi 100,108). Süs: ekran okuyucudan gizli.
  interface Props { hair?: Hair; eyes?: "open" | "closed"; ears?: boolean; sw?: number }
  let { hair = "curl", eyes = "open", ears = true, sw = 6 }: Props = $props();
</script>

<g class="bf" stroke-width={sw} stroke-linecap="round" stroke-linejoin="round">
  {#if ears}
    <circle class="sk" cx="40" cy="112" r="13" /><circle class="sk" cx="160" cy="112" r="13" />
  {/if}
  <circle class="sk" cx="100" cy="108" r="62" />
  {#if hair === "curl"}
    <path class="ln" d="M100 47c-5-17 19-24 24-9 3 9-8 14-13 7" />
  {:else if hair === "tuft"}
    <path class="ln" d="M86 50c2-14 8-18 12-6M98 47c1-17 10-21 13-8M110 50c4-12 11-12 12-3" />
  {:else if hair === "hat"}
    <path class="hat" d="M37 104C38 34 162 34 163 104Z" />
    <path class="band" d="M36 98q64-20 128 0v14q-64-20-128 0Z" />
    <circle class="band" cx="100" cy="40" r="14" />
  {:else}
    <circle class="hat" cx="100" cy="42" r="16" />
    <path class="ln" d="M72 60q28-14 56 0" />
  {/if}
  {#if eyes === "open"}
    <circle class="ink" cx="78" cy="110" r="7" /><circle class="ink" cx="122" cy="110" r="7" />
    <circle class="hi" cx="76" cy="107" r="2.4" /><circle class="hi" cx="120" cy="107" r="2.4" />
  {:else}
    <path class="ln" d="M67 108q11 10 22 0M111 108q11 10 22 0" />
  {/if}
  <ellipse class="ck" cx="64" cy="131" rx="12" ry="8" /><ellipse class="ck" cx="136" cy="131" rx="12" ry="8" />
  <path class="ln" d="M89 137q11 10 22 0" />
</g>

<style>
  .bf { stroke: var(--deep); }
  .sk { fill: var(--skin0); }
  .ln { fill: none; }
  .ink { fill: var(--deep); stroke: none; }
  .hi { fill: #ffffff; stroke: none; }
  .ck { fill: #ff9c86; stroke: none; }
  .hat { fill: var(--cob); }
  .band { fill: var(--brass); }
</style>
