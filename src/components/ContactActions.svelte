<script lang="ts">
  import { api, type Contact, type ContactAction } from "../lib/api";
  import { showToast } from "../lib/toast.svelte";
  import { errorText, t } from "../lib/i18n.svelte";
  import Icon from "./Icon.svelte";

  interface Props { contact: Contact; labels?: boolean; email?: boolean }
  let { contact, labels = false, email = true }: Props = $props();
  let busy = $state(false);

  async function run(action: ContactAction) {
    if (busy) return;
    busy = true;
    try {
      await api.contactAction(contact.id, action);
    } catch (e) {
      showToast(errorText(e), "error");
    } finally {
      busy = false;
    }
  }
</script>

{#if contact.phone || (email && contact.email)}
  <div class="acts" class:labels>
    {#if contact.phone}
      <button type="button" class="act" aria-label={t("contact.callAria", { name: contact.name })} disabled={busy} onclick={() => run("call")}>
        <Icon name="call" size={20} />{#if labels}<span>{t("contact.call")}</span>{/if}
      </button>
      <button type="button" class="act" aria-label={t("contact.whatsappAria", { name: contact.name })} disabled={busy} onclick={() => run("whatsapp")}>
        <Icon name="message" size={20} />{#if labels}<span>{t("contact.whatsapp")}</span>{/if}
      </button>
    {/if}
    {#if email && contact.email}
      <button type="button" class="act" aria-label={t("contact.emailAria", { name: contact.name })} disabled={busy} onclick={() => run("email")}>
        <Icon name="mail" size={20} />{#if labels}<span>{t("contact.email")}</span>{/if}
      </button>
    {/if}
  </div>
{/if}

<style>
  .acts { display: flex; gap: 8px; flex-shrink: 0; }
  .act {
    min-width: 44px; min-height: 44px; border-radius: 14px; border: 0; background: var(--primary-soft); color: var(--primary-ink);
    display: inline-flex; align-items: center; justify-content: center; gap: 6px; padding: 0 12px; font-size: 14px; font-weight: 600;
  }
  .act:disabled { opacity: 0.6; }
  /* Dar ekranda simge değil yazı kısalır (simge eziliyordu). */
  .act span { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .labels { flex-wrap: wrap; }
  .labels .act { flex: 1 1 auto; min-width: 0; padding: 0 10px; }
</style>
