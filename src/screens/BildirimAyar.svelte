<script lang="ts">
  import { onMount } from "svelte";
  import { api, type AlarmStatus, type SettingKey } from "../lib/api";
  import { errorText, t, type MessageKey } from "../lib/i18n.svelte";
  import { app, loadPermission, setting } from "../lib/state.svelte";
  import { showToast } from "../lib/toast.svelte";
  import BackButton from "../components/BackButton.svelte";
  import Icon from "../components/Icon.svelte";

  interface Opt { v: number; label: () => string }
  const key = (k: MessageKey) => () => t(k);
  const BEFORE: Opt[] = [
    { v: 0, label: key("notif.before.0") },
    { v: 1, label: key("notif.before.1") },
    { v: 3, label: key("notif.before.3") },
    { v: 7, label: key("notif.before.7") },
  ];
  const REPEAT: Opt[] = [
    { v: 0, label: key("notif.repeat.0") },
    { v: 1, label: key("notif.repeat.1") },
    { v: 3, label: key("notif.repeat.3") },
    { v: 7, label: key("notif.repeat.7") },
  ];
  const HOURS = Array.from({ length: 24 }, (_, h) => h);

  const num = (k: SettingKey, d: number) => {
    const n = parseInt(setting(k, String(d)), 10);
    return Number.isFinite(n) ? n : d;
  };
  const before = $derived(num("reminder_days_before", 3));
  const hour = $derived(num("reminder_hour", 10));
  const repeat = $derived(num("overdue_repeat_days", 7));
  // Listede olmayan (ör. başka yoldan gelen) değerler de seçili görünsün.
  const beforeOpts = $derived(BEFORE.some((o) => o.v === before) ? BEFORE : [...BEFORE, { v: before, label: () => t("notif.before.n", { count: before }) }]);
  const repeatOpts = $derived(REPEAT.some((o) => o.v === repeat) ? REPEAT : [...REPEAT, { v: repeat, label: () => t("notif.repeat.n", { count: repeat }) }]);

  let scheduled = $state<number | null>(null);
  let note = $state("");

  async function recount() {
    try {
      const r = await api.rescheduleNotifications();
      scheduled = r.supported && r.permission_granted ? r.scheduled : null;
    } catch {
      scheduled = null;
    }
  }

  const fluOn = $derived(setting("grip_hatirlatma", "1") === "1");
  async function toggleFlu(el: HTMLInputElement) {
    const want = el.checked;
    try {
      await api.setSetting("grip_hatirlatma", want ? "1" : "0");
      if (app.settings) app.settings = { ...app.settings, grip_hatirlatma: want ? "1" : "0" };
      await recount();
    } catch (e) {
      el.checked = !want;
      showToast(errorText(e), "error");
    }
  }

  let alarmState = $state<AlarmStatus>("unsupported");
  let alarmDenied = $state(false);
  let alarmBusy = $state(false);
  const alarmOn = $derived(setting("alarm_enabled", "0") === "1");

  async function toggleAlarm(el: HTMLInputElement) {
    if (alarmBusy) return;
    alarmBusy = true;
    alarmDenied = false;
    const want = el.checked;
    try {
      if (want) {
        alarmState = await api.alarmRequest();
        if (alarmState !== "authorized") {
          el.checked = false;
          alarmDenied = true;
          return;
        }
      }
      await api.setSetting("alarm_enabled", want ? "1" : "0");
      if (app.settings) app.settings = { ...app.settings, alarm_enabled: want ? "1" : "0" };
    } catch (e) {
      el.checked = !want;
      showToast(errorText(e), "error");
    } finally {
      alarmBusy = false;
    }
  }

  onMount(async () => {
    try {
      alarmState = await api.alarmStatus();
    } catch {
      alarmState = "unsupported";
    }
    await loadPermission();
    await recount();
  });

  async function save(key: SettingKey, value: number) {
    note = "";
    const prev = app.settings;
    if (app.settings) app.settings = { ...app.settings, [key]: String(value) };
    try {
      await api.setSetting(key, String(value));
      await recount();
    } catch (e) {
      app.settings = prev;
      note = errorText(e);
      showToast(note, "error");
    }
  }

  async function ask() {
    try {
      app.permission = await api.notificationPermission(true);
      await recount();
    } catch (e) {
      showToast(errorText(e), "error");
    }
  }

  // Pil kısıtı ipucu yalnız Android'de anlamlı.
  const isAndroid = typeof navigator !== "undefined" && /Android/i.test(navigator.userAgent);
</script>

<main class="screen">
  <div class="scroll body">
    <header>
      <BackButton fallback="/ayarlar" />
      <h1>{t("notif.title")}</h1>
    </header>

    {#if app.permission === "granted"}
      <div class="banner" role="status">
        <Icon name="check" size={20} stroke={2.2} />
        <span>{scheduled !== null ? t("notif.onCount", { count: scheduled }) : t("notif.on")}</span>
      </div>
    {:else if app.permission === "denied"}
      <div class="warncard" role="status">
        <Icon name="bell" size={22} />
        <p>{t("notif.denied")}</p>
      </div>
    {:else if app.permission === "prompt"}
      <div class="warncard" role="status">
        <Icon name="bell" size={22} />
        <div class="ask">
          <p>{t("notif.prompt")}</p>
          <button type="button" class="btn small outline" onclick={ask}>{t("notif.allow")}</button>
        </div>
      </div>
    {:else if app.permission === "unsupported"}
      <div class="banner neutral" role="status">
        <Icon name="info" size={20} />
        <span>{t("notif.unsupported")}</span>
      </div>
    {/if}

    <label class="setrow">
      <span class="sl">{t("notif.before.label")}<small>{t("notif.before.hint")}</small></span>
      <select class="sel" value={before} onchange={(e) => save("reminder_days_before", +e.currentTarget.value)}>
        {#each beforeOpts as o (o.v)}<option value={o.v}>{o.label()}</option>{/each}
      </select>
    </label>

    <label class="setrow">
      <span class="sl">{t("notif.hour")}</span>
      <select class="sel" value={hour} onchange={(e) => save("reminder_hour", +e.currentTarget.value)}>
        {#each HOURS as h (h)}<option value={h}>{String(h).padStart(2, "0")}:00</option>{/each}
      </select>
    </label>

    <label class="setrow">
      <span class="sl">{t("notif.repeat.label")}<small>{t("notif.repeat.hint")}</small></span>
      <select class="sel" value={repeat} onchange={(e) => save("overdue_repeat_days", +e.currentTarget.value)}>
        {#each repeatOpts as o (o.v)}<option value={o.v}>{o.label()}</option>{/each}
      </select>
    </label>

    {#if note}<p class="err" role="alert">{note}</p>{/if}

    <label class="setrow">
      <span class="sl">{t("notif.flu.label")}<small>{t("notif.flu.hint")}</small></span>
      <input type="checkbox" class="check" checked={fluOn} onchange={(e) => void toggleFlu(e.currentTarget)} />
    </label>

    {#if alarmState !== "unsupported"}
      <section class="card alarm" aria-labelledby="alarm-t">
        <label class="setrow flat">
          <span class="sl" id="alarm-t">{t("notif.alarm.label")}<small>{t("notif.alarm.hint")}</small></span>
          <input
            type="checkbox" class="check" checked={alarmOn} disabled={alarmBusy}
            onchange={(e) => void toggleAlarm(e.currentTarget)}
          />
        </label>
        {#if alarmDenied || alarmState === "denied"}
          <p class="err" role="alert">{t("notif.alarm.denied")}</p>
        {/if}
      </section>
    {/if}

    <!-- Pil kısıtlaması yalnız Android'de var; kalıcı not yeter, aynı şeyi söyleyen ipucu kartı gösterilmez. -->
    {#if isAndroid}
      <div class="info card">
        <Icon name="info" size={20} />
        <p>{t("notif.battery")}</p>
      </div>
    {/if}
  </div>
</main>

<style>
  .body { gap: 18px; padding-bottom: calc(var(--inset-bottom) + 28px); }
  header { display: flex; align-items: center; gap: 12px; }
  h1 { font-weight: 800; font-size: 20px; }
  .banner.neutral { background: var(--chip); color: var(--text-2); }
  .ask { display: flex; flex-direction: column; gap: 8px; align-items: flex-start; }
  .ask .btn { width: auto; padding: 0 18px; }
  .setrow { display: flex; align-items: center; justify-content: space-between; gap: 12px; background: var(--card); border-radius: 18px; padding: 10px 16px; min-height: 56px; }
  .sl { display: flex; flex-direction: column; gap: 2px; font-size: 15px; font-weight: 600; min-width: 0; }
  .sl small { font-size: 12px; font-weight: 400; color: var(--text-2); line-height: 1.35; }
  .sel { height: 44px; border-radius: 10px; border: 1px solid var(--line-strong); padding: 0 10px; font-size: 15px; background: var(--card); color: var(--text); max-width: 50%; flex-shrink: 0; }
  .alarm { display: flex; flex-direction: column; gap: 8px; padding: 6px 0 12px; border-radius: 18px; }
  .setrow.flat { background: transparent; }
  .alarm .err { padding: 0 16px; }
  .info { display: flex; gap: 12px; align-items: flex-start; border-radius: 16px; padding: 14px; color: var(--text-2); }
  .info :global(svg) { flex-shrink: 0; margin-top: 2px; }
  .info p { font-size: 13px; line-height: 1.5; }
</style>
