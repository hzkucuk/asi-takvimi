<script lang="ts">
  import Icon, { type IconName } from "../components/Icon.svelte";
  import BackButton from "../components/BackButton.svelte";
  import { router, goBack } from "../lib/router.svelte";
  import { t, type MessageKey } from "../lib/i18n.svelte";

  // Ayarlar'dan (?bilgi) açıldığında yalnızca bilgi sayfasıdır.
  const info = $derived(router.route.query.has("bilgi"));

  const items: { icon: IconName; title: MessageKey; text: MessageKey }[] = [
    { icon: "shield", title: "privacy.noAccount.title", text: "privacy.noAccount.text" },
    { icon: "users", title: "privacy.family.title", text: "privacy.family.text" },
    { icon: "download", title: "privacy.backup.title", text: "privacy.backup.text" },
    { icon: "info", title: "privacy.reminder.title", text: "privacy.reminder.text" },
  ];
</script>

<main class="screen">
  <div class="scroll pad24 body">
    <header>
      <BackButton fallback={info ? "/ayarlar" : "/karsilama"} />
      {#if !info}<a class="linkbtn" href="#/cocuk-ekle">{t("common.skip")}</a>{/if}
    </header>

    <span class="badge"><Icon name="phone" size={36} stroke={1.8} /></span>

    <div class="copy">
      <h1>{t("privacy.title")}</h1>
      <p>{t("privacy.text")}</p>
    </div>

    <ul>
      {#each items as it (it.title)}
        <li class="card">
          <span class="ic"><Icon name={it.icon} size={22} /></span>
          <div>
            <b>{t(it.title)}</b>
            <span>{t(it.text)}</span>
          </div>
        </li>
      {/each}
    </ul>

    <p class="note">{t("privacy.voiceNote")}</p>

    {#if info}
      <button type="button" class="btn outline end" onclick={() => goBack("/ayarlar")}>{t("common.ok")}</button>
    {:else}
      <div class="dots" aria-hidden="true"><span></span><span class="on"></span><span></span></div>
      <a class="btn" href="#/cocuk-ekle">{t("privacy.continue")}</a>
    {/if}
  </div>
</main>

<style>
  .body { gap: 24px; padding-bottom: calc(env(safe-area-inset-bottom, 0px) + 28px); }
  header { display: flex; justify-content: space-between; align-items: center; }
  .badge { width: 72px; height: 72px; flex-shrink: 0; border-radius: 22px; background: var(--primary-soft); color: var(--primary); display: flex; align-items: center; justify-content: center; }
  .copy { display: flex; flex-direction: column; gap: 10px; }
  h1 { font-weight: 800; font-size: 28px; line-height: 1.2; letter-spacing: -0.5px; }
  p { font-size: 16px; line-height: 1.5; color: var(--text-2); }
  .note { font-size: 14px; line-height: 1.45; }
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 12px; }
  li { display: flex; gap: 14px; align-items: flex-start; padding: 16px; }
  .ic { color: var(--primary); margin-top: 1px; flex-shrink: 0; display: flex; }
  li div { display: flex; flex-direction: column; gap: 4px; }
  li b { font-weight: 600; font-size: 15px; }
  li span:not(.ic) { font-size: 14px; line-height: 1.45; color: var(--text-2); }
  .end { margin-top: auto; }
</style>
