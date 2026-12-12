<script lang="ts">
  // Gün · Ay · Yıl: üç açılır liste. Android'in takvim penceresinde yıllarca geri gitmek zor;
  // burada yıla dokunup doğrudan seçilir. Değer "YYYY-AA-GG", üçü seçilene dek "".
  import { localeTag, t } from "../lib/i18n.svelte";
  import { app } from "../lib/state.svelte";
  import { dayOut, joinParts, monthOut, splitISO, yearRange, type Parts } from "../lib/datepick";

  interface Props { value: string; min?: string; max?: string; id?: string; label?: string; small?: boolean }
  let { value = $bindable(""), min, max, id, label, small = false }: Props = $props();

  let p = $state<Parts>(splitISO(value));
  // Dışarıdan gelen değişiklik (ör. form sıfırlama) parçalara yansır.
  $effect(() => {
    const v = value;
    if (v !== joinParts(p, min, max)) p = splitISO(v);
  });

  function pick(k: keyof Parts, raw: string) {
    p = { ...p, [k]: raw === "" ? null : +raw };
    const v = joinParts(p, min, max);
    if (v) p = splitISO(v); // kırpma/sınır düzeltmesini göster
    value = v;
  }

  const years = $derived.by(() => {
    const [lo, hi] = yearRange(min, max, app.today);
    const out: number[] = [];
    for (let y = hi; y >= lo; y--) out.push(y);
    return out;
  });
  const monthNames = $derived.by(() => {
    const f = new Intl.DateTimeFormat(localeTag(), { month: "long", timeZone: "UTC" });
    return Array.from({ length: 12 }, (_, i) => f.format(new Date(Date.UTC(2000, i, 15))));
  });
  const days = Array.from({ length: 31 }, (_, i) => i + 1);
</script>

<div class="dp" role="group" aria-label={label} {id}>
  <select class="input" class:small aria-label={t("date.day")} value={p.d ?? ""} onchange={(e) => pick("d", e.currentTarget.value)}>
    <option value="" disabled>{t("date.day")}</option>
    {#each days as d (d)}<option value={d} disabled={dayOut(p.y, p.m, d, min, max)}>{d}</option>{/each}
  </select>
  <select class="input m" class:small aria-label={t("date.month")} value={p.m ?? ""} onchange={(e) => pick("m", e.currentTarget.value)}>
    <option value="" disabled>{t("date.month")}</option>
    {#each monthNames as name, i (i)}<option value={i + 1} disabled={monthOut(p.y, i + 1, min, max)}>{name}</option>{/each}
  </select>
  <select class="input" class:small aria-label={t("date.year")} value={p.y ?? ""} onchange={(e) => pick("y", e.currentTarget.value)}>
    <option value="" disabled>{t("date.year")}</option>
    {#each years as y (y)}<option value={y}>{y}</option>{/each}
  </select>
</div>

<style>
  .dp { display: grid; grid-template-columns: 1fr 1.6fr 1.2fr; gap: 8px; }
  select { padding: 0 10px; appearance: auto; }
  .dp:has(.small) { margin-top: 10px; }
  select.small { height: 46px; border-radius: 12px; font-size: 15px; }
</style>
