<script lang="ts">
  const isAndroid = typeof navigator !== "undefined" && /Android/i.test(navigator.userAgent);
  import { version } from "../../package.json";
  import { api } from "../lib/api";
  import { sourceSummary } from "../lib/catalog-i18n";
  import { formatMonthYear } from "../lib/date";
  import { family } from "../lib/family.svelte";
  import { errorText, i18n, LANG_SETTINGS, setLangSetting, t, type LangSetting, type MessageKey } from "../lib/i18n.svelte";
  import { app, setting } from "../lib/state.svelte";
  import { BACKUP_WARN_DAYS, daysSinceBackup } from "../lib/storage";
  import { resetHints } from "../lib/help/seen";
  import { applyTheme, isTheme, type ThemeSetting } from "../lib/theme";
  import { showToast } from "../lib/toast.svelte";
  import BottomNav from "../components/BottomNav.svelte";
  import SourceLinks from "../components/SourceLinks.svelte";
  import FamilyBanner from "../components/FamilyBanner.svelte";
  import Hint from "../components/Hint.svelte";
  import Icon from "../components/Icon.svelte";

  const THEMES: { id: ThemeSetting; label: MessageKey }[] = [
    { id: "system", label: "settings.theme.system" },
    { id: "light", label: "settings.theme.light" },
    { id: "dark", label: "settings.theme.dark" },
  ];
  // Dil adları kendi dillerinde yazılır (kullanıcı arayüzü anlamasa da kendi dilini tanır); "Sistem" çevrilir.
  const LANG_KEY: Record<LangSetting, MessageKey> = { system: "lang.system", tr: "lang.tr", en: "lang.en", ar: "lang.ar" };

  const theme = $derived(isTheme(setting("theme")) ? (setting("theme") as ThemeSetting) : "system");
  const hide = $derived(setting("notify_hide_content", "0") === "1");
  const days = $derived(parseInt(setting("reminder_days_before", "3"), 10) || 0);
  const hour = $derived(String(parseInt(setting("reminder_hour", "10"), 10) || 0).padStart(2, "0"));
  const notifSub = $derived(days > 0 ? t("settings.notifSubBefore", { count: days, hour }) : t("settings.notifSubSame", { hour }));

  const familySub = $derived(
    !family.status?.in_family
      ? t("family.entryOff")
      : family.status.peers.length > 0
        ? t("family.entryPeers", { count: family.status.peers.length })
        : t("family.entryNoPeers"),
  );

  const since = $derived(daysSinceBackup(app.today));
  const stale = $derived(since !== null && since > BACKUP_WARN_DAYS);
  const backupSub = $derived(
    since === null ? t("backup.subNever") : since <= 0 ? t("backup.subToday") : since === 1 ? t("backup.subYesterday") : t("backup.subAgo", { count: since }),
  );

  function showHintsAgain() {
    resetHints();
    showToast(t("settings.resetHintsDone"));
  }

  async function change(key: "theme" | "notify_hide_content", value: string, revert?: () => void) {
    try {
      await api.setSetting(key, value);
      if (app.settings) app.settings = { ...app.settings, [key]: value };
      if (key === "theme") applyTheme(value);
    } catch (e) {
      revert?.();
      showToast(errorText(e), "error");
    }
  }
</script>

<main class="screen">
  <div class="scroll">
    <h1>{t("settings.title")}</h1>

    {#if stale}
      <div class="warncard" role="status">
        <Icon name="clock" size={22} />
        <p>{t("backup.lastAgo", { count: since ?? 0 })} {t("backup.staleNote")}</p>
      </div>
    {/if}

    <FamilyBanner />

    <section aria-labelledby="s0">
      <h2 id="s0">{t("settings.help")}</h2>
      <div class="card list">
        <a class="row" href="#/yardim">
          <span class="t"><b>{t("settings.help")}</b><span>{t("settings.helpSub")}</span></span>
          <Icon name="chevron" size={20} />
        </a>
        <button type="button" class="row rbtn" onclick={showHintsAgain}>
          <span class="t"><b>{t("settings.resetHints")}</b><span>{t("settings.resetHintsSub")}</span></span>
        </button>
        <a class="row" href="#/ayarlar/hata-kaydi">
          <span class="t"><b>{t("settings.errorLog")}</b><span>{t("settings.errorLogSub")}</span></span>
          <Icon name="chevron" size={20} />
        </a>
      </div>
    </section>

    <section aria-labelledby="s1">
      <h2 id="s1">{t("settings.dataSection")}</h2>
      <div class="card list">
        <a class="row" href="#/ayarlar/bildirim">
          <span class="t"><b>{t("settings.notifications")}</b><span>{notifSub}</span></span>
          <Icon name="chevron" size={20} />
        </a>
        <a class="row" href="#/ayarlar/doktorlar">
          <span class="t"><b>{t("doctors.title")}</b><span>{app.contacts.length > 0 ? t("settings.contactsCount", { count: app.contacts.length }) : t("settings.contactsNone")}</span></span>
          <Icon name="chevron" size={20} />
        </a>
        <a class="row" href="#/ayarlar/aile">
          <span class="t"><b>{t("family.title")}</b><span>{familySub}</span></span>
          <Icon name="chevron" size={20} />
        </a>
        <a class="row" href="#/ayarlar/yedek">
          <span class="t"><b>{t("backup.title")}</b><span class:amber={stale || since === null}>{backupSub}</span></span>
          <Icon name="chevron" size={20} />
        </a>
      </div>
    </section>

    <section aria-labelledby="s2">
      <h2 id="s2">{t("settings.privacySection")}</h2>
      <div class="card list">
        <label class="row">
          <span class="t"><b>{t("settings.hideContent")}</b><span>{t("settings.hideContentHint")}</span></span>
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
      <h2 id="s3">{t("settings.appearance")}</h2>
      <div class="seg themes" role="radiogroup" aria-label={t("settings.theme")}>
        {#each THEMES as th (th.id)}
          <button type="button" role="radio" aria-checked={theme === th.id} class:on={theme === th.id} onclick={() => change("theme", th.id)}>{t(th.label)}</button>
        {/each}
      </div>
    </section>

    <section aria-labelledby="s3b">
      <h2 id="s3b">{t("lang.label")}</h2>
      <div class="seg langs" role="radiogroup" aria-labelledby="s3b">
        {#each LANG_SETTINGS as l (l)}
          <button type="button" role="radio" aria-checked={i18n.setting === l} class:on={i18n.setting === l} lang={l === "system" ? undefined : l} onclick={() => setLangSetting(l)}>{t(LANG_KEY[l])}</button>
        {/each}
      </div>
    </section>

    <section aria-labelledby="s4">
      <h2 id="s4">{t("settings.about")}</h2>
      <div class="card list">
        <div class="row plain"><span>{t("settings.scheduleVersion")}</span><span class="v">{app.catalog ? formatMonthYear(app.catalog.surum) : "-"}</span></div>
        {#if app.catalog}
          <div class="row plain src"><span>{t("settings.source")}</span><span class="v">{sourceSummary(app.catalog)}</span></div>
        {/if}
        <a class="row plain" href="#/ayarlar/uyari"><span>{t("settings.healthWarning")}</span><Icon name="chevron" size={20} /></a>
        <a class="row plain" href="#/gizlilik?bilgi=1"><span>{t("settings.privacyPolicy")}</span><Icon name="chevron" size={20} /></a>
        <div class="row plain"><span>{t("settings.appVersion")}</span><span class="v" dir="ltr">{version}</span></div>
      </div>
    </section>

    <section aria-labelledby="s5">
      <h2 id="s5">{t("settings.sources")}</h2>
      <p class="note">{t("settings.sourcesNote")}</p>
      <div class="card list">
        <SourceLinks rows links={["schedule", "card", "updates", "adult", "who_growth"]} />
      </div>
    </section>

    <Hint id={isAndroid ? "hint.voiceAndroid" : "hint.voice"} />
  </div>
  <BottomNav active="ayarlar" />
</main>

<style>
  .scroll { gap: 18px; }
  h1 { font-weight: 800; font-size: 28px; letter-spacing: -0.5px; }
  section { display: flex; flex-direction: column; gap: 8px; }
  h2 { margin: 0 4px; font-family: var(--font-head); font-size: 18px; font-weight: 700; letter-spacing: -0.2px; }
  .list { padding: 0 16px; }
  .row > :global(svg) { color: var(--icon-muted); flex-shrink: 0; }
  .rbtn { width: 100%; background: transparent; border: 0; font: inherit; color: inherit; text-align: start; cursor: pointer; }
  .t { display: flex; flex-direction: column; }
  .t b { font-size: 15px; font-weight: 600; }
  .t span { font-size: 13px; color: var(--text-2); }
  .t span.amber { color: var(--amber); font-weight: 500; }
  .row.plain { min-height: 52px; font-size: 15px; }
  .v { font-size: 14px; color: var(--text-2); text-align: end; }
  .src .v { font-size: 12px; line-height: 1.4; max-width: 62%; }
  .src { padding: 8px 0; align-items: flex-start; }
  .note { font-size: 13px; color: var(--text-2); margin: -4px 4px 8px; line-height: 1.4; }
  .themes, .langs { background: var(--card); border-radius: 14px; }
  .themes { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .langs { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .themes button, .langs button { height: 42px; border-radius: 10px; }
  .themes button.on, .langs button.on { background: var(--primary-solid); color: var(--on-primary); }
</style>
