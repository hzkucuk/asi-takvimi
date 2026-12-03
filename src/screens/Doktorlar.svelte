<script lang="ts">
  import { app, ROLE_LABELS } from "../lib/state.svelte";
  import BackButton from "../components/BackButton.svelte";
  import ContactActions from "../components/ContactActions.svelte";
  import Icon from "../components/Icon.svelte";
</script>

<main class="screen">
  <div class="scroll pad24 body">
    <header>
      <BackButton fallback="/ayarlar" />
      <h1>Doktorlar ve aile hekimi</h1>
    </header>

    {#if app.contacts.length === 0}
      <div class="empty">
        <Icon name="user" size={32} />
        <p class="h2">Henüz kişi eklenmedi</p>
        <p class="hint">Aile hekiminizi ya da çocuk doktorunuzu ekleyin. Aşı raporunu onlara tek dokunuşla gönderebilir, hızlıca arayabilirsiniz.</p>
      </div>
    {:else}
      <ul class="list">
        {#each app.contacts as c (c.id)}
          <li class="card item">
            <a class="top" href="#/ayarlar/doktor/{c.id}" aria-label="{c.name}, {ROLE_LABELS[c.role]}, düzenle">
              <span class="ic" aria-hidden="true"><Icon name="user" size={22} /></span>
              <span class="tx">
                <b>{c.name}</b>
                <span class="role">{ROLE_LABELS[c.role]}</span>
                {#if c.phone}<span class="sub">{c.phone}</span>{/if}
                {#if c.email}<span class="sub">{c.email}</span>{/if}
              </span>
              <Icon name="chevron" size={20} />
            </a>
            <ContactActions contact={c} labels />
          </li>
        {/each}
      </ul>
    {/if}

    <a class="btn" href="#/ayarlar/doktor-ekle"><Icon name="plus" size={20} />Doktor ekle</a>
  </div>
</main>

<style>
  .body { gap: 18px; padding-bottom: calc(env(safe-area-inset-bottom, 0px) + 28px); }
  header { display: flex; align-items: center; gap: 12px; }
  h1 { font-weight: 800; font-size: 20px; }
  .list { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 12px; }
  .item { padding: 6px 14px 14px; display: flex; flex-direction: column; gap: 8px; }
  .top { display: flex; align-items: center; gap: 12px; min-height: 64px; text-decoration: none; color: var(--text); }
  .top > :global(svg) { color: var(--icon-muted); flex-shrink: 0; }
  .ic { width: 44px; height: 44px; border-radius: 50%; background: var(--av0-bg); color: var(--av0-fg); display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0; }
  .tx { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 1px; }
  .tx b { font-size: 16px; font-weight: 700; overflow-wrap: anywhere; }
  .role { font-size: 13px; font-weight: 600; color: var(--primary); }
  .sub { font-size: 14px; color: var(--text-2); overflow-wrap: anywhere; }
</style>
