<script lang="ts">
  import { version } from "../../package.json";
  import { api, errorMessage } from "../lib/api";
  import { agoText, formatMonthYear } from "../lib/date";
  import { app, setting } from "../lib/state.svelte";
  import { BACKUP_WARN_DAYS, daysSinceBackup } from "../lib/storage";
  import { applyTheme, isTheme, type ThemeSetting } from "../lib/theme";
  import { showToast } from "../lib/toast.svelte";
  import BottomNav from "../components/BottomNav.svelte";
  import Icon from "../components/Icon.svelte";

  const THEMES: { id: ThemeSetting; label: string }[] = [
    { id: "system", label: "Sistem" },
    { id: "light", label: "Açık" },
    { id: "dark", label: "Koyu" },
  ];

  const theme = $derived(isTheme(setting("theme")) ? (setting("theme") as ThemeSetting) : "system");
  const hide = $derived(setting("notify_hide_content", "0") === "1");
  const days = $derived(parseInt(setting("reminder_days_before", "3"), 10) || 0);
  const hour = $derived(String(parseInt(setting("reminder_hour", "10"), 10) || 0).padStart(2, "0"));
  const notifSub = $derived(`${days > 0 ? `${days} gün önce ve aşı günü` : "Aşı günü"} · ${hour}:00`);

  const since = $derived(daysSinceBackup(app.today));
  const stale = $derived(since !== null && since > BACKUP_WARN_DAYS);
  const backupSub = $derived(since === null ? "Henüz yedek alınmadı" : `Son yedek ${agoText(since).toLocaleLowerCase("tr-TR")}`);

  async function change(key: "theme" | "notify_hide_content", value: string, revert?: () => void) {
    try {
      await api.setSetting(key, value);
      if (app.settings) app.settings = { ...app.settings, [key]: value };
      if (key === "theme") applyTheme(value);
    } catch (e) {
      revert?.();
      showToast(errorMessage(e), "error");
    }
  }
</script>

<main class="screen">
  <div class="scroll">
    <h1>Ayarlar</h1>

    {#if stale}
      <div class="warncard" role="status">
        <Icon name="clock" size={22} />
        <p>Son yedek {since} gün önce alındı. Veriler yalnızca bu telefonda; telefon kaybolursa yedek olmadan geri gelmez.</p>
      </div>
    {/if}

    <section aria-labelledby="s1">
      <h2 id="s1">HATIRLATMA VE VERİ</h2>
      <div class="card list">
        <a class="row" href="#/ayarlar/bildirim">
          <span class="t"><b>Bildirimler</b><span>{notifSub}</span></span>
          <Icon name="chevron" size={20} />
        </a>
        <a class="row" href="#/ayarlar/doktorlar">
          <span class="t"><b>Doktorlar ve aile hekimi</b><span>{app.contacts.length > 0 ? `${app.contacts.length} kişi kayıtlı` : "Henüz kişi eklenmedi"}</span></span>
          <Icon name="chevron" size={20} />
        </a>
        <a class="row" href="#/ayarlar/yedek">
          <span class="t"><b>Yedekle ve geri yükle</b><span class:amber={stale || since === null}>{backupSub}</span></span>
          <Icon name="chevron" size={20} />
        </a>
      </div>
    </section>

    <section aria-labelledby="s2">
      <h2 id="s2">GİZLİLİK</h2>
      <div class="card list">
        <label class="row">
          <span class="t"><b>Bildirimde içeriği gizle</b><span>Kilit ekranında yalnızca "Aşı hatırlatması"</span></span>
          <input
            type="checkbox" class="check" checked={hide}
            onchange={(e) => {
              const el = e.currentTarget;
              void change("notify_hide_content", el.checked ? "1" : "0", () => (el.checked = !el.checked));
            }}
          />
        </label>
      </div>
    </section>

    <section aria-labelledby="s3">
      <h2 id="s3">GÖRÜNÜM</h2>
      <div class="seg themes" role="radiogroup" aria-label="Tema">
        {#each THEMES as t (t.id)}
          <button type="button" role="radio" aria-checked={theme === t.id} class:on={theme === t.id} onclick={() => change("theme", t.id)}>{t.label}</button>
        {/each}
      </div>
    </section>

    <section aria-labelledby="s4">
      <h2 id="s4">HAKKINDA</h2>
      <div class="card list">
        <div class="row plain"><span>Aşı takvimi sürümü</span><span class="v">{app.catalog ? formatMonthYear(app.catalog.surum) : "-"}</span></div>
        {#if app.catalog}
          <div class="row plain src"><span>Kaynak</span><span class="v">{app.catalog.kaynak_ozet}</span></div>
        {/if}
        <a class="row plain" href="#/ayarlar/uyari"><span>Sağlık uyarısı</span><Icon name="chevron" size={20} /></a>
        <a class="row plain" href="#/gizlilik?bilgi=1"><span>Gizlilik politikası</span><Icon name="chevron" size={20} /></a>
        <div class="row plain"><span>Uygulama sürümü</span><span class="v">{version}</span></div>
      </div>
    </section>
  </div>
  <BottomNav active="ayarlar" />
</main>

<style>
  .scroll { gap: 18px; }
  h1 { font-weight: 800; font-size: 28px; letter-spacing: -0.5px; }
  section { display: flex; flex-direction: column; gap: 8px; }
  h2 { margin: 0 4px; font-family: var(--font-body); font-size: 13px; font-weight: 600; color: var(--text-2); letter-spacing: 0.3px; }
  .list { padding: 0 16px; }
  .row > :global(svg) { color: var(--icon-muted); flex-shrink: 0; }
  .t { display: flex; flex-direction: column; }
  .t b { font-size: 15px; font-weight: 600; }
  .t span { font-size: 13px; color: var(--text-2); }
  .t span.amber { color: var(--amber); font-weight: 500; }
  .row.plain { min-height: 52px; font-size: 15px; }
  .v { font-size: 14px; color: var(--text-2); text-align: right; }
  .src .v { font-size: 12px; line-height: 1.4; max-width: 62%; }
  .src { padding: 8px 0; align-items: flex-start; }
  .themes { grid-template-columns: repeat(3, minmax(0, 1fr)); background: var(--card); border-radius: 14px; }
  .themes button { height: 42px; border-radius: 10px; }
  .themes button.on { background: var(--primary-solid); color: var(--on-primary); }
</style>
