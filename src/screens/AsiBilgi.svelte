<script lang="ts">
  import { app, dosesOf } from "../lib/state.svelte";
  import { diffDays, formatDayMonth, relativeDays } from "../lib/date";
  import { isOverdue, isPending } from "../lib/schedule";
  import { intParam, router, withQuery } from "../lib/router.svelte";
  import BackButton from "../components/BackButton.svelte";
  import Icon from "../components/Icon.svelte";

  interface Props { kod: string }
  let { kod }: Props = $props();

  const vaccine = $derived(app.index.vaccines.get(kod));

  // Seçili çocuk: ?cocuk=ID, yoksa tek çocuk ya da ilk çocuk.
  const fromQuery = intParam(router.route.query.get("cocuk") ?? undefined);
  let picked = $state<number | null>(fromQuery !== null && app.children.some((c) => c.id === fromQuery) ? fromQuery : null);
  const childId = $derived(picked ?? app.children[0]?.id ?? null);
  const child = $derived(app.children.find((c) => c.id === childId));
  const doses = $derived(childId === null ? [] : dosesOf(childId).filter((d) => d.vaccine_code === kod));
  const nextDose = $derived(doses.find(isPending));
  const upper = (s: string) => s.toLocaleUpperCase("tr-TR");
</script>

<main class="screen">
  <div class="scroll">
    <div><BackButton fallback="/rehber" /></div>

    {#if !vaccine}
      <p class="none">Bu aşı rehberde bulunamadı.</p>
    {:else}
      <div class="top">
        <span class="badge">Ulusal takvimde · ücretsiz</span>
        <h1>{vaccine.ad}</h1>
        <p class="full">{vaccine.tam_ad}</p>
        <p class="lead">{vaccine.aciklama}</p>
      </div>

      <section class="card doses">
        {#if app.children.length > 1}
          <div class="kids" role="group" aria-label="Çocuk seçin">
            {#each app.children as c (c.id)}
              <button type="button" class="chip" aria-pressed={c.id === childId} onclick={() => (picked = c.id)}>{c.name}</button>
            {/each}
          </div>
        {/if}
        <h2>{child ? `${child.name} için dozlar` : "Takvimdeki dozlar"}</h2>
        <div class="grid">
          {#if child}
            {#each doses as d (d.id)}
              {@const meta = app.index.doses.get(`${kod}|${d.dose_label}`)}
              <div class="dz" class:next={nextDose?.id === d.id}>
                <span class="lbl" class:nx={nextDose?.id === d.id}>{upper(d.dose_label)}</span>
                <b>{meta?.yasMetin ?? ""}</b>
                <span class="dt">
                  {#if d.status === "done"}Yapıldı{:else if d.status === "skipped"}Yapılmayacak
                  {:else}{formatDayMonth(d.due_date)} · {relativeDays(diffDays(app.today, d.due_date))}{/if}
                </span>
                {#if isOverdue(d, app.today)}<span class="sr-only">gecikmiş</span>{/if}
              </div>
            {:else}
              <p class="hint">{child.name} için bu aşıya ait kayıt yok.</p>
            {/each}
          {:else}
            {#each vaccine.dozlar as d (d.etiket)}
              <div class="dz">
                <span class="lbl">{upper(d.etiket)}</span>
                <b>{d.yas_metin}</b>
              </div>
            {/each}
          {/if}
        </div>
        {#if !child}<p class="hint">Çocuk eklediğinizde bu dozların tarihleri burada görünür.</p>{/if}
      </section>

      <section class="warn">
        <Icon name="warning" size={22} />
        <p>Yüksek ateş, nefes darlığı ya da sizi endişelendiren her durumda hemen doktorunuza başvurun.</p>
      </section>

      <p class="src">Kaynak: {app.catalog?.kaynak_ozet}. Bu sayfa bilgilendirme amaçlıdır, tıbbi tavsiye yerine geçmez.</p>
    {/if}
  </div>

  {#if nextDose}
    <div class="foot">
      <a class="btn cta" href={withQuery(router.route, { kaydet: nextDose.id })}>Sıradaki dozu kaydet · {nextDose.dose_label}</a>
    </div>
  {/if}
</main>

<style>
  .scroll { gap: 18px; }
  .top { display: flex; flex-direction: column; gap: 8px; }
  .badge { align-self: flex-start; font-size: 12px; font-weight: 700; color: var(--primary-ink); background: var(--primary-soft); border-radius: 8px; padding: 4px 10px; }
  h1 { font-weight: 800; font-size: 28px; letter-spacing: -0.5px; }
  .full { font-size: 13px; color: var(--text-2); line-height: 1.4; }
  .lead { font-size: 16px; line-height: 1.5; color: var(--text-2); }
  .doses { border-radius: 20px; padding: 16px; display: flex; flex-direction: column; gap: 14px; }
  h2 { font-weight: 700; font-size: 16px; }
  .kids { display: flex; gap: 8px; flex-wrap: wrap; }
  .chip { height: 40px; padding: 0 14px; border-radius: 20px; border: 1px solid var(--line-strong); background: var(--card); font-size: 14px; font-weight: 600; }
  .chip[aria-pressed="true"] { background: var(--primary-solid); border-color: var(--primary-solid); color: var(--on-primary); }
  .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(96px, 1fr)); gap: 8px; }
  .dz { border: 1px solid var(--line); border-radius: 14px; padding: 12px 10px; display: flex; flex-direction: column; gap: 4px; }
  .dz.next { border: 1.5px solid var(--primary); }
  .lbl { font-size: 12px; font-weight: 700; color: var(--text-2); }
  .lbl.nx { color: var(--primary); }
  .dz b { font-family: var(--font-head); font-weight: 800; font-size: 16px; }
  .dt { font-size: 12px; color: var(--text-2); }
  .warn { display: flex; gap: 12px; background: var(--warn-soft); border: 1px solid var(--warn-line); border-radius: 16px; padding: 14px; color: var(--warn); }
  .warn p { margin: 0; font-size: 14px; line-height: 1.5; color: var(--warn-ink); }
  .warn :global(svg) { flex-shrink: 0; }
  .src { font-size: 12px; line-height: 1.5; color: var(--text-2); }
  .none { color: var(--text-2); }
  .cta { height: 54px; font-size: 16px; }
</style>
