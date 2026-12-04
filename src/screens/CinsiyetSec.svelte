<script lang="ts">
  // Cinsiyeti boş çocuklar (eski sürüm, yedek ya da eşitlemeden gelen kayıt) için zorunlu seçim.
  // Uygulama tahmin etmez; her çocuk için Kız ya da Erkek seçilmeden geçilmez.
  import { api, type Gender } from "../lib/api";
  import { errorText, t } from "../lib/i18n.svelte";
  import { app, refresh } from "../lib/state.svelte";
  import { formatLong } from "../lib/date";
  import { replace } from "../lib/router.svelte";
  import Avatar from "../components/Avatar.svelte";

  const missing = $derived(app.children.filter((c) => c.gender !== "k" && c.gender !== "e"));
  let pick = $state<Record<number, Gender>>({});
  let busy = $state(false);
  let error = $state("");
  const ready = $derived(missing.length > 0 && missing.every((c) => pick[c.id] === "k" || pick[c.id] === "e"));

  async function save() {
    if (busy) return;
    if (!ready) { error = t("child.err.genderRequired"); return; }
    busy = true;
    error = "";
    try {
      for (const c of missing) {
        await api.updateChild(c.id, { name: c.name, birth_date: c.birth_date, gender: pick[c.id], color: c.color, photo_path: c.photo_path });
      }
      await refresh();
      replace("/bugun");
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }
</script>

<main class="screen">
  <header>
    <h1>{t("genderFix.title")}</h1>
    <p>{t("genderFix.intro")}</p>
  </header>
  <div class="list">
    {#each missing as c (c.id)}
      <section class="card box" role="group" aria-label={c.name}>
        <div class="who"><Avatar name={c.name} color={c.color} childId={c.id} size={40} /><span><b>{c.name}</b><span>{formatLong(c.birth_date)}</span></span></div>
        <div class="genders">
          <button type="button" class="g" aria-pressed={pick[c.id] === "k"} onclick={() => (pick[c.id] = "k")}>{t("child.gender.k")}</button>
          <button type="button" class="g" aria-pressed={pick[c.id] === "e"} onclick={() => (pick[c.id] = "e")}>{t("child.gender.e")}</button>
        </div>
      </section>
    {/each}
  </div>
  <div class="foot">
    {#if error}<p class="err" role="alert">{error}</p>{/if}
    <button type="button" class="btn" disabled={busy} onclick={save}>{t("common.save")}</button>
  </div>
</main>

<style>
  .screen { padding-top: var(--top); }
  header { display: flex; flex-direction: column; gap: 10px; padding: 0 calc(24px + env(safe-area-inset-right, 0px)) 16px calc(24px + env(safe-area-inset-left, 0px)); }
  h1 { font-weight: 800; font-size: 24px; line-height: 1.25; letter-spacing: -0.4px; }
  header p { font-size: 15px; line-height: 1.45; color: var(--text-2); }
  .list { flex: 1; min-height: 0; overflow-y: auto; padding: 0 calc(24px + env(safe-area-inset-right, 0px)) 16px calc(24px + env(safe-area-inset-left, 0px)); display: flex; flex-direction: column; gap: 14px; }
  .box { padding: 14px 16px 16px; display: flex; flex-direction: column; gap: 12px; }
  .who { display: flex; align-items: center; gap: 12px; }
  .who > span { display: flex; flex-direction: column; gap: 2px; }
  .who b { font-size: 16px; font-weight: 700; }
  .who span span { font-size: 13px; color: var(--text-2); }
  .genders { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; }
  .g { height: 46px; border-radius: 12px; border: 1px solid var(--line-strong); background: var(--card); font-size: 14px; font-weight: 600; }
  .g[aria-pressed="true"] { background: var(--primary-solid); border-color: var(--primary-solid); color: var(--on-primary); }
  .foot { display: flex; flex-direction: column; gap: 10px; padding-top: 16px; padding-bottom: calc(env(safe-area-inset-bottom, 0px) + 16px); padding-left: calc(24px + env(safe-area-inset-left, 0px)); padding-right: calc(24px + env(safe-area-inset-right, 0px)); }
</style>
