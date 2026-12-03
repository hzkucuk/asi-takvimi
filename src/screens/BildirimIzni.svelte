<script lang="ts">
  import { api, errorMessage } from "../lib/api";
  import { app, childById, dosesOf, finishOnboarding, setting } from "../lib/state.svelte";
  import { dayOf, diffDays, monthTag, relativeDays } from "../lib/date";
  import { doseMeta, isPending, shortName } from "../lib/schedule";
  import { replace } from "../lib/router.svelte";
  import { showToast } from "../lib/toast.svelte";
  import Icon from "../components/Icon.svelte";

  interface Props { childId: number }
  let { childId }: Props = $props();

  const child = $derived(childById(childId));
  const doses = $derived(dosesOf(childId));
  const nextDose = $derived(doses.find((d) => isPending(d) && d.due_date >= app.today));
  const nextMeta = $derived(nextDose ? doseMeta(app.index, nextDose) : null);

  const days = $derived(parseInt(setting("reminder_days_before", "3"), 10) || 0);
  const hour = $derived(String(parseInt(setting("reminder_hour", "10"), 10) || 0).padStart(2, "0"));
  const repeat = $derived(parseInt(setting("overdue_repeat_days", "7"), 10) || 0);
  const when = $derived(
    days > 0
      ? `Aşıdan ${days} gün önce ve aşı günü sabah ${hour}:00'da hatırlatırız.`
      : `Aşı günü sabah ${hour}:00'da hatırlatırız.`,
  );
  const repeatText = $derived(repeat === 7 ? "haftada bir" : repeat > 0 ? `${repeat} günde bir` : "");
  let busy = $state(false);

  function done() {
    finishOnboarding();
    replace("/bugun");
  }

  async function allow() {
    if (busy) return;
    busy = true;
    try {
      const st = await api.notificationPermission(true);
      app.permission = st;
      if (st === "granted") await api.rescheduleNotifications();
      // "unsupported" (masaüstü): sessizce geç.
    } catch (e) {
      showToast(errorMessage(e), "error");
    } finally {
      busy = false;
      done();
    }
  }
</script>

<main class="screen">
  <div class="scroll pad24 body">
    <div class="banner">
      <Icon name="check" size={20} stroke={2.2} />
      <span>{child?.name} için takvim hazır · {doses.length} doz</span>
    </div>

    {#if nextDose}
      <div class="next card">
        <span class="eyebrow">SIRADAKİ AŞI</span>
        <div class="nrow">
          <div class="tile" aria-hidden="true">
            <b>{dayOf(nextDose.due_date)}</b>
            <span>{monthTag(nextDose.due_date)}</span>
          </div>
          <div class="ntext">
            <b>{shortName(app.index, nextDose)} · {nextDose.dose_label}</b>
            <span>{nextMeta ? `${nextMeta.yasMetin} · ` : ""}{relativeDays(diffDays(app.today, nextDose.due_date))}</span>
          </div>
        </div>
      </div>
    {/if}

    <div class="copy">
      <h1>Zamanı gelince size haber verelim mi?</h1>
      <p>{when} Saati ve günleri ayarlardan değiştirebilirsiniz.</p>
    </div>

    <ul>
      {#if repeatText}<li>Gecikirse {repeatText} nazikçe hatırlatma</li>{/if}
      <li>Aynı gün yapılacak aşılar tek bildirimde</li>
      <li>İnternet gerekmez, telefonunuz hatırlatır</li>
    </ul>

    <div class="actions">
      <button type="button" class="btn" disabled={busy} onclick={allow}>Evet, hatırlat</button>
      <button type="button" class="btn ghost" disabled={busy} onclick={done}>Şimdilik değil</button>
    </div>
  </div>
</main>

<style>
  .body { gap: 24px; padding-bottom: calc(env(safe-area-inset-bottom, 0px) + 28px); }
  .next { border-radius: 24px; padding: 20px; display: flex; flex-direction: column; gap: 14px; box-shadow: 0 10px 28px var(--shadow); }
  .nrow { display: flex; align-items: center; gap: 14px; }
  .tile { width: 52px; height: 52px; border-radius: 16px; background: var(--peach); color: var(--warn); display: flex; flex-direction: column; align-items: center; justify-content: center; flex-shrink: 0; }
  .tile b { font-family: var(--font-head); font-weight: 800; font-size: 19px; line-height: 1; }
  .tile span { font-size: 11px; font-weight: 600; }
  .ntext { display: flex; flex-direction: column; gap: 3px; }
  .ntext b { font-family: var(--font-head); font-weight: 700; font-size: 17px; }
  .ntext span { font-size: 14px; color: var(--text-2); }
  .copy { display: flex; flex-direction: column; gap: 10px; }
  h1 { font-weight: 800; font-size: 26px; line-height: 1.2; letter-spacing: -0.5px; }
  .copy p { font-size: 16px; line-height: 1.5; color: var(--text-2); }
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 10px; }
  li { display: flex; gap: 12px; align-items: center; font-size: 15px; }
  li::before { content: ""; width: 8px; height: 8px; border-radius: 4px; background: var(--primary-solid); flex-shrink: 0; }
  .actions { margin-top: auto; display: flex; flex-direction: column; gap: 8px; }
</style>
