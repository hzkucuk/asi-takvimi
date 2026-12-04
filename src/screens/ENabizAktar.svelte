<script lang="ts">
  // e-Nabız "Elektronik Aşı Kartı" PDF'inden yapılmış aşıları aktarma: PDF cihazda okunur,
  // önizleme gösterilir, yalnızca kullanıcının seçtiği satırlar yazılır.
  import { api, type ENabizItem, type ENabizPreview } from "../lib/api";
  import { doseLabel } from "../lib/catalog-i18n";
  import { errorText, t, type MessageKey } from "../lib/i18n.svelte";
  import { app, childById, refresh } from "../lib/state.svelte";
  import { formatShort } from "../lib/date";
  import { shortName } from "../lib/schedule";
  import { replace } from "../lib/router.svelte";
  import { showToast } from "../lib/toast.svelte";
  import BackButton from "../components/BackButton.svelte";
  import Icon from "../components/Icon.svelte";

  interface Props { childId: number; onboarding?: boolean }
  let { childId, onboarding = false }: Props = $props();

  const child = $derived(childById(childId));
  let preview = $state<ENabizPreview | null>(null);
  let on = $state<Record<number, boolean>>({});
  let busy = $state(false);
  let error = $state("");

  type Section = "mark" | "custom" | "differs" | "same" | "invalid";
  const SECTIONS: Section[] = ["mark", "custom", "differs", "same", "invalid"];
  const selectable = (s: string) => s === "mark" || s === "custom" || s === "differs";

  const rows = $derived((preview?.items ?? []).map((it, i) => ({ it, i })));
  const chosen = $derived(rows.filter(({ it, i }) => selectable(it.action) && on[i]));

  function appName(it: ENabizItem): string {
    if (it.vaccine_code === "OZEL") return "";
    const n = shortName(app.index, { vaccine_code: it.vaccine_code, dose_label: it.label, vaccine_name: it.name, is_custom: false });
    return n === it.name ? "" : n;
  }

  function finish() {
    replace(onboarding && !app.onboardingDone ? `/izin/${childId}` : `/cocuk/${childId}`);
  }

  async function pick() {
    if (busy) return;
    busy = true;
    error = "";
    try {
      const p = await api.enabizPick(childId);
      if (!p) return;
      preview = p;
      // Yeni olanlar seçili; tarihi farklı kayıtlılar seçili değil (kullanıcının kaydı öncelikli).
      on = Object.fromEntries(p.items.map((it, i) => [i, it.action === "mark" || it.action === "custom"]));
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }

  async function apply() {
    if (busy || chosen.length === 0) return;
    busy = true;
    error = "";
    try {
      const items = chosen.map(({ it }) => ({ dose_id: it.dose_id, name: it.name, label: it.label, date: it.date }));
      const n = await api.enabizApply(childId, items, t("enabiz.note"));
      await refresh();
      showToast(t("enabiz.done", { count: n }));
      finish();
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }
</script>

<main class="screen">
  <header>
    <div class="top"><BackButton fallback={`/cocuk/${childId}`} /></div>
    <h1>{t("enabiz.title")}</h1>
    {#if !preview}
      <p>{t("enabiz.intro")}</p>
    {/if}
  </header>

  <div class="list">
    {#if !preview}
      <section class="card how">
        <Icon name="file" size={22} />
        <p>{t("enabiz.how")}</p>
      </section>
      <p class="note">{t("enabiz.verifyNote")}</p>
    {:else}
      {#if preview.person}<p class="note">{t("enabiz.person", { name: preview.person })}</p>{/if}
      {#if !preview.birth_matches}
        <div class="warncard" role="alert"><Icon name="warning" size={22} />
          <p>{t("enabiz.birthMismatch", { card: preview.birth_date ? formatShort(preview.birth_date) : t("common.dash"), child: child ? formatShort(child.birth_date) : "", name: child?.name ?? "" })}</p>
        </div>
      {/if}
      {#if !rows.some(({ it }) => selectable(it.action))}
        <p class="note strong">{t("enabiz.nothing")}</p>
      {/if}
      {#each SECTIONS as s (s)}
        {@const list = rows.filter(({ it }) => it.action === s)}
        {#if list.length > 0}
          <section class="card">
            <div class="gh"><h2>{t(`enabiz.sec.${s}` as MessageKey)}</h2></div>
            {#if s === "custom"}<p class="sub">{t("enabiz.customNote")}</p>{/if}
            {#each list as { it, i } (i)}
              {@const sel = selectable(it.action)}
              <label class="item" class:dim={!sel}>
                {#if sel}
                  <input type="checkbox" class="check" checked={!!on[i]} onchange={() => (on[i] = !on[i])} />
                {:else}
                  <span class="mark"><Icon name={it.action === "same" ? "check" : "close"} size={18} /></span>
                {/if}
                <span class="t">
                  <b>{it.name} · {doseLabel(it.label)}</b>
                  <span>
                    {formatShort(it.date)}
                    {#if appName(it)} · {t("enabiz.inApp", { name: appName(it) })}{/if}
                    {#if it.action === "differs" && it.existing_date} · {t("enabiz.existing", { date: formatShort(it.existing_date) })}{/if}
                  </span>
                </span>
              </label>
            {/each}
          </section>
        {/if}
      {/each}
      {#if preview.pending.length > 0}
        <section class="card">
          <div class="gh"><h2>{t("enabiz.sec.pending")}</h2></div>
          <p class="sub">{t("enabiz.pendingNote")}</p>
          {#each preview.pending as p, k (k)}
            <div class="item dim">
              <span class="mark"><Icon name="clock" size={18} /></span>
              <span class="t"><b>{p.name} · {doseLabel(p.label)}</b>{#if p.date}<span>{formatShort(p.date)}</span>{/if}</span>
            </div>
          {/each}
        </section>
      {/if}
      <p class="note">{t("enabiz.verifyNote")}</p>
    {/if}
  </div>

  <div class="foot">
    {#if error}<p class="err" role="alert">{error}</p>{/if}
    {#if !preview}
      <button type="button" class="btn" disabled={busy} onclick={pick}>{busy ? t("enabiz.reading") : t("enabiz.pick")}</button>
    {:else}
      <span class="sum" aria-live="polite">{t("enabiz.sum", { count: chosen.length })}</span>
      <button type="button" class="btn" disabled={busy || chosen.length === 0} onclick={apply}>{t("enabiz.apply")}</button>
      <button type="button" class="btn outline" disabled={busy} onclick={pick}>{t("enabiz.another")}</button>
    {/if}
  </div>
</main>

<style>
  .screen { padding-top: var(--top); }
  header { display: flex; flex-direction: column; gap: 10px; padding: 0 calc(24px + env(safe-area-inset-right, 0px)) 16px calc(24px + env(safe-area-inset-left, 0px)); }
  .top { display: flex; align-items: center; gap: 12px; }
  h1 { font-weight: 800; font-size: 24px; line-height: 1.25; letter-spacing: -0.4px; }
  header p { font-size: 15px; line-height: 1.45; color: var(--text-2); }
  .list { flex: 1; min-height: 0; overflow-y: auto; padding: 0 calc(24px + env(safe-area-inset-right, 0px)) 16px calc(24px + env(safe-area-inset-left, 0px)); display: flex; flex-direction: column; gap: 14px; }
  section { padding: 6px 16px; }
  .how { display: flex; gap: 12px; align-items: flex-start; padding: 16px; color: var(--primary); }
  .how p { color: var(--text); font-size: 15px; line-height: 1.45; }
  .gh { padding: 10px 0 6px; }
  h2 { font-weight: 700; font-size: 15px; }
  .sub { font-size: 13px; line-height: 1.45; color: var(--text-2); padding-bottom: 8px; }
  .item { display: flex; align-items: center; gap: 12px; min-height: 52px; border-top: 1px solid var(--line-soft); cursor: pointer; }
  .item.dim { cursor: default; }
  .item.dim .t b { color: var(--text-2); }
  .mark { width: 24px; display: flex; justify-content: center; color: var(--text-2); }
  .t { display: flex; flex-direction: column; gap: 2px; padding: 6px 0; }
  .t b { font-size: 15px; font-weight: 600; }
  .t span { font-size: 13px; color: var(--text-2); }
  .note { font-size: 13px; line-height: 1.45; color: var(--text-2); }
  .note.strong { font-size: 15px; color: var(--text); }
  .foot { display: flex; flex-direction: column; gap: 10px; padding-top: 16px; padding-bottom: calc(env(safe-area-inset-bottom, 0px) + 16px); padding-left: calc(24px + env(safe-area-inset-left, 0px)); padding-right: calc(24px + env(safe-area-inset-right, 0px)); }
  .sum { font-size: 14px; color: var(--text-2); text-align: center; }
</style>
