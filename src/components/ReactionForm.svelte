<script lang="ts">
  import DatePick from "../components/DatePick.svelte";
  import { untrack } from "svelte";
  import { api, type Reaction, type Symptom } from "../lib/api";
  import { doseLabel, doseVaccineName } from "../lib/catalog-i18n";
  import { formatShort, isValidISO } from "../lib/date";
  import { parseDecimal } from "../lib/growth";
  import { errorText, formatNumber, t, type MessageKey } from "../lib/i18n.svelte";
  import { app, childById, dosesOf } from "../lib/state.svelte";
  import SafetyBox from "./SafetyBox.svelte";

  // Aşı sonrası takip formu: hem çocuk ekranında (Modal içinde) hem AsiKaydet'te (satır içi) kullanılır.
  interface Props { childId: number; doseId?: number | null; reaction?: Reaction | null; onsaved: () => void; oncancel: () => void }
  let { childId, doseId = null, reaction = null, onsaved, oncancel }: Props = $props();

  const SYMPTOMS: Symptom[] = ["ates", "kizariklik", "sislik", "huzursuzluk", "uyku", "istahsizlik", "kusma", "dokuntu", "diger"];
  /** Güvenlik kutusunu da açan belirtiler (ateş eşiği ayrıca). */
  const ALERT_SYMPTOMS: Symptom[] = ["dokuntu", "kusma", "sislik"];
  const FEVER_ALERT_C10 = 385;

  const child = $derived(childById(childId));
  const doneDoses = $derived(dosesOf(childId).filter((d) => d.status === "done").sort((a, b) => (b.done_date ?? "").localeCompare(a.done_date ?? "")));

  const r0 = untrack(() => reaction);
  let date = $state(r0?.observed_on ?? app.today);
  let fever = $state(r0?.fever_c10 != null ? String(r0.fever_c10 / 10) : "");
  let picked = $state<Symptom[]>(r0 ? [...r0.symptoms] : []);
  let linked = $state<number | null>(r0 ? r0.dose_id : untrack(() => doseId));
  let note = $state(r0?.note ?? "");
  let error = $state("");
  let busy = $state(false);

  const c10 = $derived.by(() => {
    const n = parseDecimal(fever);
    return n === null ? null : Math.round(n * 10);
  });
  const showSafety = $derived((c10 !== null && c10 >= FEVER_ALERT_C10) || picked.some((s) => ALERT_SYMPTOMS.includes(s)));

  function toggle(s: Symptom) {
    picked = picked.includes(s) ? picked.filter((x) => x !== s) : [...picked, s];
  }

  async function save(ev: SubmitEvent) {
    ev.preventDefault();
    if (busy) return;
    if (!isValidISO(date)) return void (error = t("after.err.date"));
    if (date > app.today) return void (error = t("after.err.future"));
    if (child && date < child.birth_date) return void (error = t("after.err.birth"));
    let f: number | null = null;
    if (fever.trim()) {
      if (c10 === null || c10 < 340 || c10 > 430) return void (error = t("after.err.fever"));
      f = c10;
    }
    if (f === null && picked.length === 0 && !note.trim()) return void (error = t("after.err.empty"));
    busy = true;
    try {
      const input = { dose_id: linked, observed_on: date, fever_c10: f, symptoms: picked, note: note.trim() || null };
      if (reaction) await api.updateReaction(reaction.id, input);
      else await api.addReaction(childId, input);
      onsaved();
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }
</script>

<form class="rform" onsubmit={save} novalidate>
  <div class="field"><span class="lbl">{t("after.date")}</span>
    <DatePick bind:value={date} max={app.today} min={child?.birth_date} label={t("after.date")} /></div>
  <div class="field"><label for="r-f">{t("after.fever")} <span class="mut">{t("common.optional")}</span></label>
    <input id="r-f" class="input" type="text" inputmode="decimal" autocomplete="off" placeholder={t("after.feverPh")} bind:value={fever} /></div>
  <fieldset>
    <legend class="lbl">{t("after.symptoms")}</legend>
    <div class="chips">
      {#each SYMPTOMS as s (s)}
        <button type="button" class="chip" aria-pressed={picked.includes(s)} onclick={() => toggle(s)}>{t(`sym.${s}` as MessageKey)}</button>
      {/each}
    </div>
  </fieldset>
  <SafetyBox emphasis={showSafety} />
  <div class="field"><label for="r-l">{t("after.dose")} <span class="mut">{t("common.optional")}</span></label>
    <select id="r-l" class="input" bind:value={linked}>
      <option value={null}>{t("after.doseNone")}</option>
      {#each doneDoses as d (d.id)}
        <option value={d.id}>{doseVaccineName(d)} · {doseLabel(d.dose_label)}{d.done_date ? ` · ${formatShort(d.done_date)}` : ""}</option>
      {/each}
    </select></div>
  <div class="field"><label for="r-n">{t("after.note")} <span class="mut">{t("common.optional")}</span></label>
    <textarea id="r-n" class="input" rows="2" maxlength="500" bind:value={note}></textarea></div>
  {#if error}<p class="err" role="alert">{error}</p>{/if}
  <button type="submit" class="btn" disabled={busy}>{t("common.save")}</button>
  <button type="button" class="btn ghost" onclick={oncancel}>{t("common.cancel")}</button>
</form>

<style>
  .rform { display: flex; flex-direction: column; gap: 14px; }
  .mut { color: var(--text-2); font-weight: 400; }
  .chips { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 8px; }
  .chip { min-height: 44px; padding: 0 14px; border-radius: 12px; border: 1px solid var(--line-strong); background: var(--card); font-size: 14px; font-weight: 600; }
  .chip[aria-pressed="true"] { background: var(--primary-soft); color: var(--primary-ink); border: 1.5px solid var(--primary); }
</style>
