<script lang="ts">
  import DatePick from "../components/DatePick.svelte";
  import { onMount, untrack } from "svelte";
  import { api, type Dose, type DoseStatus } from "../lib/api";
  import { doseLabel, doseVaccineName, ineligibleText, periodLabel } from "../lib/catalog-i18n";
  import { errorText, t, type MessageKey } from "../lib/i18n.svelte";
  import { addDays, formatLong, isValidISO } from "../lib/date";
  import { app, childById, dosesOf, findDose, refresh } from "../lib/state.svelte";
  import { doseMeta, isPending, sameVisit } from "../lib/schedule";
  import { closeSheet, router } from "../lib/router.svelte";
  import { showToast } from "../lib/toast.svelte";
  import DoseExtras from "../components/DoseExtras.svelte";
  import Icon from "../components/Icon.svelte";
  import Hint from "../components/Hint.svelte";

  interface Props { doseId: number }
  let { doseId }: Props = $props();

  type Choice = "a" | "b" | "other";
  const STATUSES: { id: Exclude<DoseStatus, "planned">; label: MessageKey }[] = [
    { id: "done", label: "record.status.done" },
    { id: "postponed", label: "record.status.postponed" },
    { id: "skipped", label: "record.status.skipped" },
  ];

  // Başlangıç değerleri açıldığı andaki doza göre bir kez alınır (alt sayfa {#key} ile yeniden kurulur).
  const dose0 = untrack(() => findDose(doseId));
  const wantPostpone = router.route.query.get("durum") === "ertelendi";

  const dose = $derived(findDose(doseId));
  const child = $derived(dose ? childById(dose.child_id) : undefined);
  const visit = $derived(dose && isPending(dose) ? sameVisit(dosesOf(dose.child_id), dose) : []);
  const list = $derived<Dose[]>(dose ? [dose, ...visit] : []);
  const meta = $derived(dose ? doseMeta(app.index, dose) : null);
  const yesterday = $derived(addDays(app.today, -1));

  let status = $state<Exclude<DoseStatus, "planned">>(
    wantPostpone ? "postponed" : dose0 && dose0.status !== "planned" ? dose0.status : "done",
  );
  let selected = $state<Record<number, boolean>>({});
  let choice = $state<Choice>(initialChoice());
  let custom = $state(initialCustom());
  let more = $state(!!(dose0?.place || dose0?.lot_no || dose0?.note));
  let place = $state(dose0?.place ?? "");
  let lot = $state(dose0?.lot_no ?? "");
  let note = $state(dose0?.note ?? "");
  let busy = $state(false);
  let error = $state("");
  // Erteleme kaydedildikten sonra "Takvime ekle" önerisi için doz kimliği.
  let offer = $state<number | null>(null);
  // "Yapıldı" kaydından sonra isteğe bağlı ekler (aşı sonrası takip, etiket fotoğrafı) için ilk dozun kimliği.
  let afterDone = $state<number | null>(null);
  const canCalendar = $derived(!!dose && isPending(dose) && dose.due_date >= app.today);

  function initialChoice(): Choice {
    if (!dose0) return "a";
    if (dose0.status === "done" && dose0.done_date && !wantPostpone) {
      if (dose0.done_date === app.today) return "a";
      if (dose0.done_date === addDays(app.today, -1)) return "b";
      return "other";
    }
    if (dose0.status === "postponed" && !wantPostpone) return "other";
    return "a";
  }
  function initialCustom(): string {
    if (!dose0) return "";
    if (dose0.status === "done" && dose0.done_date && !wantPostpone) return dose0.done_date;
    if (dose0.status === "postponed" && !wantPostpone) return dose0.due_date;
    return "";
  }

  const targets = $derived(list.filter((d) => selected[d.id] !== false));
  const single = $derived(targets.length === 1);
  const showMore = $derived(more || status === "skipped");

  const dateOptions = $derived(
    status === "done"
      ? [t("record.dateOpt.today"), t("record.dateOpt.yesterday"), t("record.dateOpt.other")]
      : status === "postponed"
        ? [t("record.dateOpt.week1"), t("record.dateOpt.week2"), t("record.dateOpt.pick")]
        : [],
  );
  const dateLabel = $derived(
    status === "postponed" ? t("record.label.postponed") : status === "skipped" ? t("record.label.skipped") : t("record.label.done"),
  );
  const cta = $derived(
    status === "done" ? t("record.cta.done", { count: targets.length }) : status === "postponed" ? t("record.cta.postponed") : t("record.cta.skipped"),
  );

  function chosenDate(): string {
    if (status === "done") return choice === "a" ? app.today : choice === "b" ? yesterday : custom;
    if (status === "postponed") return choice === "a" ? addDays(app.today, 7) : choice === "b" ? addDays(app.today, 14) : custom;
    return "";
  }

  function pickStatus(s: typeof status) {
    status = s;
    choice = "a";
    custom = "";
    error = "";
  }

  function validate(date: string): string {
    if (targets.length === 0) return t("record.err.none");
    if (status === "done") {
      if (!isValidISO(date)) return t("record.err.doneDate");
      if (date > app.today) return t("record.err.doneFuture");
      if (child && date < child.birth_date) return t("record.err.doneBirth");
    } else if (status === "postponed") {
      if (!isValidISO(date)) return t("record.err.newDate");
      if (date < app.today) return t("record.err.newPast");
    }
    return "";
  }

  async function save() {
    if (busy || !dose) return;
    const date = chosenDate();
    error = validate(date);
    if (error) return;
    busy = true;
    try {
      const ids = targets.map((d) => d.id);
      const p = place.trim(), n = note.trim(), l = lot.trim();
      const bulkOk = ids.length > 1 && !p && !n;
      if (status === "postponed") {
        for (const d of targets) await api.updateDose(d.id, payload(d, date, p, l, n));
      } else if (bulkOk) {
        await api.bulkMarkDoses(ids, status, status === "done" ? date : null);
      } else {
        for (const d of targets) await api.updateDose(d.id, payload(d, date, p, l, n));
      }
      await refresh();
      if (status === "postponed") {
        showToast(t("record.saved.newDate"));
        offer = ids[0];
        return;
      }
      showToast(ids.length > 1 ? t("record.saved.many", { count: ids.length }) : t("record.saved.one"));
      if (status === "done") {
        afterDone = ids[0];
        return;
      }
      closeSheet(router.route);
    } catch (e) {
      error = errorText(e);
      await refresh().catch(() => {});
    } finally {
      busy = false;
    }
  }

  function payload(d: Dose, date: string, p: string, l: string, n: string) {
    return {
      status,
      done_date: status === "done" ? date : null,
      due_date: status === "postponed" ? date : null,
      place: single ? p || null : p || d.place,
      lot_no: single ? l || null : d.lot_no,
      note: single ? n || null : n || d.note,
    };
  }

  async function addToCalendar(id: number) {
    if (busy) return;
    busy = true;
    try {
      await api.addDoseToCalendar(id);
    } catch (e) {
      showToast(errorText(e), "error");
    } finally {
      busy = false;
    }
  }

  async function undo() {
    if (busy || !dose) return;
    busy = true;
    error = "";
    try {
      await api.updateDose(dose.id, { status: "planned", done_date: null, place: null, lot_no: null, note: null });
      await refresh();
      showToast(t("record.undone"));
      closeSheet(router.route);
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }

  // Odak yönetimi: alt sayfa açılınca içine odaklan, kapanınca önceki öğeye dön, Tab'ı sayfa içinde tut.
  let sheet = $state<HTMLDivElement>();
  let opener: Element | null = null;
  onMount(() => {
    opener = document.activeElement;
    sheet?.focus();
    return () => {
      if (opener instanceof HTMLElement && document.contains(opener)) opener.focus();
    };
  });

  // Doz silinmiş/kaybolmuşsa alt sayfayı kapat.
  $effect(() => {
    if (app.ready && !dose) closeSheet(router.route);
  });

  function onKey(ev: KeyboardEvent) {
    if (ev.key === "Escape") {
      ev.preventDefault();
      closeSheet(router.route);
      return;
    }
    if (ev.key !== "Tab" || !sheet) return;
    const f = [...sheet.querySelectorAll<HTMLElement>("a[href], button:not([disabled]), input:not([disabled]), textarea:not([disabled]), select:not([disabled])")]
      .filter((el) => el.offsetParent !== null);
    if (f.length === 0) return;
    const first = f[0], last = f[f.length - 1];
    if (ev.shiftKey && (document.activeElement === first || document.activeElement === sheet)) {
      ev.preventDefault();
      last.focus();
    } else if (!ev.shiftKey && document.activeElement === last) {
      ev.preventDefault();
      first.focus();
    }
  }
</script>

{#if dose}
  <div class="overlay" role="presentation" onkeydown={onKey}>
    <button type="button" class="scrim" tabindex="-1" aria-label={t("common.close")} onclick={() => closeSheet(router.route)}></button>
    <div class="sheet" role="dialog" aria-modal="true" aria-labelledby="ak-t" tabindex="-1" bind:this={sheet}>
      <div class="grab" aria-hidden="true"></div>
      <div class="head">
        <div class="ht">
          <span class="sub">{t("record.sub", { child: child?.name ?? "", what: meta ? periodLabel(meta.yasMetin) : doseVaccineName(dose), date: formatLong(dose.due_date) })}</span>
          <h1 id="ak-t">{t("record.title")}</h1>
        </div>
        <button type="button" class="x" aria-label={t("common.close")} onclick={() => closeSheet(router.route)}><Icon name="close" size={18} stroke={2.2} /></button>
      </div>

      <div class="seg stat" role="radiogroup" aria-label={t("record.status")}>
        {#each STATUSES as s (s.id)}
          <button type="button" role="radio" aria-checked={status === s.id} onclick={() => pickStatus(s.id)}>{t(s.label)}</button>
        {/each}
      </div>

      {#if offer === null && afterDone === null}
      {#if list.length > 1}
        <fieldset class="visit">
          <legend>{t("record.sameVisit")}</legend>
          {#each list as d (d.id)}
            <label class="vrow">
              <input type="checkbox" class="check" checked={selected[d.id] !== false} onchange={() => (selected[d.id] = selected[d.id] === false)} />
              <b>{doseVaccineName(d)}</b>
              <span>{doseLabel(d.dose_label)}</span>
            </label>
          {/each}
        </fieldset>
      {:else}
        <p class="one"><b>{doseVaccineName(dose)}</b> · {doseLabel(dose.dose_label)}</p>
      {/if}
      {#if list.some((d) => d.shifted && isPending(d))}<p class="shn">{t("dose.shifted")}</p>{/if}
      {#each list.filter((d) => ineligibleText(d)) as d (d.id)}<p class="shn">{ineligibleText(d)}</p>{/each}

      {#if dateOptions.length > 0}
        <fieldset class="dates">
          <legend>{dateLabel}</legend>
          <div class="chips">
            {#each dateOptions as label, i (label)}
              {@const c = (["a", "b", "other"] as const)[i]}
              <button type="button" class="chip" aria-pressed={choice === c} onclick={() => (choice = c)}>{label}</button>
            {/each}
          </div>
          {#if choice === "other"}
            <DatePick
              small label={status === "done" ? t("record.aria.doneDate") : t("record.aria.newDate")}
              bind:value={custom} max={status === "done" ? app.today : undefined}
              min={status === "done" ? child?.birth_date : app.today}
            />
          {/if}
        </fieldset>
      {:else}
        <p class="hint">{dateLabel}</p>
      {/if}

      <button type="button" class="more" aria-expanded={showMore} aria-controls="ak-more" disabled={status === "skipped"} onclick={() => (more = !more)}>
        <span>{t("record.more")}</span>
        <small>{t("record.moreSmall")}</small>
      </button>
      {#if showMore}
        <div class="details" id="ak-more">
          {#if status !== "skipped"}
            <label>{t("record.place")}
              <input class="input small" type="text" bind:value={place} maxlength="100" placeholder={t("record.placePh")} />
            </label>
            <label>{t("record.lot")}
              <input class="input small" type="text" dir="auto" bind:value={lot} maxlength="50" disabled={!single} placeholder={t("record.lotPh")} />
              {#if !single}<span class="hint">{t("record.lotMulti")}</span>{/if}
            </label>
          {/if}
          <label>{status === "skipped" ? t("record.note.skipped") : t("record.note.other")}
            <textarea class="input small" rows="2" bind:value={note} maxlength="500" placeholder={status === "skipped" ? t("record.notePh.skipped") : t("record.notePh.other")}></textarea>
          </label>
        </div>
      {/if}

      {#if error}<p class="err" role="alert">{error}</p>{/if}

      {#if dose.status === "done" && status === "done"}<DoseExtras childId={dose.child_id} doseId={dose.id} />{/if}

      <button type="button" class="btn" disabled={busy || targets.length === 0} onclick={save}>{cta}</button>
      {#if canCalendar}
        <button type="button" class="btn outline" disabled={busy} onclick={() => addToCalendar(doseId)}>{t("common.addToCalendar")}</button>
      {/if}

      {#if list.some((d) => d.shifted && isPending(d))}<Hint id="hint.catchUp" />{:else}<Hint id="hint.recordDose" />{/if}

      {:else if afterDone !== null}
        <div class="offer">
          <p>{t("record.after.title")}</p>
          <DoseExtras childId={dose.child_id} doseId={afterDone} />
          <button type="button" class="btn" onclick={() => closeSheet(router.route)}>{t("common.ok")}</button>
        </div>
      {:else}
        <div class="offer">
          <p>{t("record.offer")}</p>
          <button type="button" class="btn outline" disabled={busy} onclick={() => addToCalendar(offer!)}>{t("common.addToCalendar")}</button>
          <button type="button" class="btn" onclick={() => closeSheet(router.route)}>{t("common.ok")}</button>
        </div>
      {/if}

      <div class="links">
        {#if !dose.is_custom}
          <a href="#/asi/{encodeURIComponent(dose.vaccine_code)}?cocuk={dose.child_id}">{t("record.info")}</a>
        {/if}
        {#if dose.status !== "planned"}
          <button type="button" disabled={busy} onclick={undo}>{t("record.undo")}</button>
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .overlay { position: fixed; inset: 0; z-index: 40; display: flex; flex-direction: column; justify-content: flex-end; align-items: center; }
  .scrim { position: absolute; inset: 0; border: 0; padding: 0; background: var(--scrim); cursor: default; animation: fade 0.18s ease-out; }
  .sheet {
    position: relative; width: 100%; max-width: 560px; max-height: 92dvh; overflow-y: auto; background: var(--card);
    border-radius: 28px 28px 0 0; padding: 10px calc(20px + env(safe-area-inset-right, 0px)) calc(var(--inset-bottom) + 24px) calc(20px + env(safe-area-inset-left, 0px));
    display: flex; flex-direction: column; gap: 16px; outline: none; animation: rise 0.22s ease-out;
  }
  /* İçerik uzayınca öğeler sıkışmasın (düğmeler eziliyordu); pencere kaydırılır. */
  .sheet > :global(*) { flex-shrink: 0; }
  @keyframes fade { from { opacity: 0; } to { opacity: 1; } }
  @keyframes rise { from { transform: translateY(24px); opacity: 0.4; } to { transform: none; opacity: 1; } }
  .grab { width: 40px; height: 5px; border-radius: 3px; background: var(--line-strong); align-self: center; flex-shrink: 0; }
  .head { display: flex; justify-content: space-between; align-items: flex-start; gap: 12px; }
  .ht { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .sub { font-size: 13px; color: var(--text-2); overflow-wrap: anywhere; }
  h1 { font-weight: 800; font-size: 22px; letter-spacing: -0.3px; }
  .x { width: 44px; height: 44px; margin: -2px 0 0; margin-inline-end: -4px; border: 0; background: transparent; color: var(--text); display: flex; align-items: center; justify-content: center; flex-shrink: 0; }
  .stat { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .visit { display: flex; flex-direction: column; gap: 4px; }
  .visit legend, .dates legend { font-size: 14px; font-weight: 600; margin-bottom: 8px; }
  .vrow { display: flex; align-items: center; gap: 12px; min-height: 46px; padding: 0 12px; border-radius: 12px; background: var(--bg); cursor: pointer; }
  .vrow b { font-size: 15px; font-weight: 600; }
  .vrow span { font-size: 13px; color: var(--text-2); margin-inline-start: auto; white-space: nowrap; }
  .one { font-size: 15px; }
  .one b { font-weight: 600; }
  .chips { display: flex; gap: 8px; flex-wrap: wrap; }
  .chip { height: 44px; padding: 0 14px; border-radius: 12px; border: 1px solid var(--line-strong); background: var(--card); font-size: 14px; font-weight: 600; }
  .chip[aria-pressed="true"] { background: var(--primary-soft); color: var(--primary-ink); border: 1.5px solid var(--primary); }
  .input.small { height: 46px; border-radius: 12px; font-size: 15px; padding: 0 14px; margin-top: 10px; }
  textarea.input.small { height: auto; padding: 12px 14px; }
  .more { display: flex; align-items: center; justify-content: space-between; min-height: 46px; border: 0; border-top: 1px solid var(--line-soft); background: transparent; padding: 0; font-size: 15px; font-weight: 600; color: var(--primary); text-align: start; gap: 8px; }
  .more small { font-size: 13px; color: var(--text-2); font-weight: 500; }
  .more:disabled { cursor: default; }
  .details { display: flex; flex-direction: column; gap: 10px; }
  .details label { display: flex; flex-direction: column; gap: 6px; font-size: 13px; font-weight: 600; }
  .details .input.small { margin-top: 0; font-weight: 400; }
  .details .input:disabled { opacity: 0.55; }
  .offer { display: flex; flex-direction: column; gap: 12px; }
  .offer p { font-size: 15px; line-height: 1.5; }
  .links { display: flex; justify-content: space-between; align-items: center; gap: 12px; flex-wrap: wrap; }
  .links a, .links button { min-height: 44px; display: inline-flex; align-items: center; font-size: 14px; font-weight: 600; background: none; border: 0; padding: 0 4px; color: var(--primary); text-decoration: none; }
  .links button { color: var(--warn); margin-inline-start: auto; }
</style>
