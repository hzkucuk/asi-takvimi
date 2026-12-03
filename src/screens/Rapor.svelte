<script lang="ts">
  import { untrack } from "svelte";
  import { api, errorMessage, type ReportOptions, type ShareChannel } from "../lib/api";
  import { app, childById, contactById, ROLE_LABELS } from "../lib/state.svelte";
  import { showToast } from "../lib/toast.svelte";
  import BackButton from "../components/BackButton.svelte";
  import Icon from "../components/Icon.svelte";

  interface Props { childId: number }
  let { childId }: Props = $props();

  const child = $derived(childById(childId));

  let includePlanned = $state(true);
  let includeDetails = $state(false);
  // Alıcı: varsayılan çocuğun doktoru; kullanıcı değiştirebilir (null = alıcı yok).
  let recipientId = $state<number | null>(untrack(() => childById(childId)?.doctor_id ?? null));
  const recipient = $derived(contactById(recipientId));

  let text = $state("");
  let loading = $state(true);
  let loadError = $state("");
  let sending = $state(false);

  const options = $derived<ReportOptions>({ include_planned: includePlanned, include_details: includeDetails });

  // Yarış koşulu: yalnızca son isteğin yanıtı uygulanır.
  let seq = 0;
  $effect(() => {
    const opts = options;
    const my = ++seq;
    loading = true;
    loadError = "";
    api.buildReport(childId, opts).then(
      (t) => { if (my === seq) { text = t; loading = false; } },
      (e) => { if (my === seq) { loadError = errorMessage(e); loading = false; } },
    );
  });

  type Part = { s: string; b: boolean };
  /** `*kalın*` bölümlerini ayırır; ham HTML basılmaz, parçalar each ile basılır. */
  function split(src: string): Part[] {
    const out: Part[] = [];
    const re = /\*([^*\n]+)\*/g;
    let last = 0;
    for (const m of src.matchAll(re)) {
      if (m.index > last) out.push({ s: src.slice(last, m.index), b: false });
      out.push({ s: m[1], b: true });
      last = m.index + m[0].length;
    }
    if (last < src.length) out.push({ s: src.slice(last), b: false });
    return out;
  }
  const parts = $derived(split(text));

  async function share(channel: ShareChannel, contactId: number | null) {
    if (sending || loading) return;
    sending = true;
    try {
      await api.shareReport(childId, options, channel, contactId);
    } catch (e) {
      showToast(errorMessage(e), "error");
    } finally {
      sending = false;
    }
  }

  async function copy() {
    if (loading || !text) return;
    try {
      await navigator.clipboard.writeText(text);
      showToast("Rapor kopyalandı.");
    } catch {
      showToast("Kopyalanamadı. Metni önizlemeden seçip kopyalayabilirsiniz.", "error");
    }
  }

  const noReport = $derived(loading || !!loadError || !text);
</script>

<main class="screen">
  <div class="scroll pad24 body">
    <header>
      <BackButton fallback="/cocuk/{childId}" />
      <h1>Rapor ve paylaş{child ? ` · ${child.name}` : ""}</h1>
    </header>

    <div class="warncard" role="note">
      <Icon name="warning" size={22} />
      <p>Rapor çocuğunuzun sağlık bilgilerini içerir. Yalnızca güvendiğiniz kişilerle paylaşın.</p>
    </div>

    <fieldset class="opts card">
      <legend class="sr-only">Rapor seçenekleri</legend>
      <label class="row"><span>Planlanan aşıları ekle</span><input type="checkbox" class="check" bind:checked={includePlanned} /></label>
      <label class="row"><span>Yer, seri no ve notları ekle</span><input type="checkbox" class="check" bind:checked={includeDetails} /></label>
    </fieldset>

    <section aria-labelledby="onizleme">
      <h2 id="onizleme">ÖNİZLEME</h2>
      <!-- svelte-ignore a11y_no_noninteractive_tabindex (kaydırılabilir alan klavye ile odaklanabilmeli) -->
      <div class="preview card" aria-busy={loading} tabindex="0" role="region" aria-label="Rapor önizlemesi">
        {#if loadError}
          <p class="err" role="alert">{loadError}</p>
        {:else if !text && loading}
          <p class="hint">Rapor hazırlanıyor…</p>
        {:else}
          <pre class:dim={loading}>{#each parts as p}{#if p.b}<strong>{p.s}</strong>{:else}{p.s}{/if}{/each}</pre>
        {/if}
      </div>
    </section>

    <section aria-labelledby="gonder">
      <h2 id="gonder">GÖNDER</h2>

      {#if app.contacts.length > 0}
        <div class="field">
          <label for="alici">Alıcı</label>
          <select id="alici" class="input" bind:value={recipientId}>
            <option value={null}>Alıcı seçmeden paylaş</option>
            {#each app.contacts as c (c.id)}
              <option value={c.id}>{c.name} · {ROLE_LABELS[c.role]}</option>
            {/each}
          </select>
        </div>
      {:else}
        <p class="hint">Raporu doğrudan bir doktora göndermek için <a href="#/ayarlar/doktor-ekle">doktor ekleyin</a>.</p>
      {/if}

      <div class="btns">
        {#if recipient?.phone}
          <button type="button" class="btn small" disabled={noReport || sending} onclick={() => share("whatsapp", recipient.id)}>
            <Icon name="message" size={18} />WhatsApp — {recipient.name}
          </button>
        {/if}
        {#if recipient?.email}
          <button type="button" class="btn small" disabled={noReport || sending} onclick={() => share("email", recipient.id)}>
            <Icon name="mail" size={18} />E-posta — {recipient.name}
          </button>
        {/if}
        {#if recipient?.phone}
          <button type="button" class="btn small outline" disabled={noReport || sending} onclick={() => share("sms", recipient.id)}>
            <Icon name="message" size={18} />SMS — {recipient.name}
          </button>
        {/if}
        <button type="button" class="btn small outline" disabled={noReport || sending} onclick={() => share("whatsapp", null)}>
          <Icon name="message" size={18} />WhatsApp'ta paylaş
        </button>
        <button type="button" class="btn small outline" disabled={noReport || sending} onclick={() => share("system", null)}>
          <Icon name="share" size={18} />Diğer uygulamalarla paylaş
        </button>
        <button type="button" class="btn small outline" disabled={noReport} onclick={copy}>
          <Icon name="copy" size={18} />Kopyala
        </button>
      </div>
    </section>

    <p class="hint foot-note">Bu rapor resmi belge değildir; resmi kayıt için e-Nabız'ı kullanın.</p>
  </div>
</main>

<style>
  .body { gap: 18px; padding-bottom: calc(env(safe-area-inset-bottom, 0px) + 28px); }
  header { display: flex; align-items: center; gap: 12px; }
  h1 { font-weight: 800; font-size: 20px; overflow-wrap: anywhere; }
  section { display: flex; flex-direction: column; gap: 10px; }
  h2 { margin: 0 4px; font-family: var(--font-body); font-size: 13px; font-weight: 600; color: var(--text-2); letter-spacing: 0.3px; }
  .opts { padding: 0 16px; display: flex; flex-direction: column; }
  .opts .row { font-size: 15px; font-weight: 500; cursor: pointer; }
  .preview { padding: 14px 16px; max-height: 320px; overflow: auto; border: 1px solid var(--line); }
  pre {
    margin: 0; font-family: var(--font-body); font-size: 14px; line-height: 1.5; white-space: pre-wrap; overflow-wrap: anywhere;
    user-select: text; -webkit-user-select: text;
  }
  pre.dim { opacity: 0.5; }
  pre strong { font-weight: 700; }
  .btns { display: flex; flex-direction: column; gap: 10px; }
  .btns .btn { height: auto; min-height: 50px; padding: 8px 14px; text-align: center; overflow-wrap: anywhere; }
  .foot-note { text-align: center; }
</style>
