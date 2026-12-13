<script lang="ts">
  import { onMount } from "svelte";
  import { router, replace, navigate, intParam } from "./lib/router.svelte";
  import { api } from "./lib/api";
  import { closeOutbox, family, openIncoming, refreshFamily, refreshScheduleUpdate, shareOutboxFile } from "./lib/family.svelte";
  import { onSyncFileOpened, takePendingSyncFile } from "./lib/native";
  import { voiceRoute } from "./lib/voice";
  import { showToast } from "./lib/toast.svelte";
  import { applyDocumentLang, i18n, setLangSetting, t } from "./lib/i18n.svelte";
  import { app, init, refresh, refreshContacts, finishOnboarding, loadPermission, childById, contactById } from "./lib/state.svelte";
  import Modal from "./components/Modal.svelte";
  import Toast from "./components/Toast.svelte";
  import Karsilama from "./screens/Karsilama.svelte";
  import Gizlilik from "./screens/Gizlilik.svelte";
  import CocukEkle from "./screens/CocukEkle.svelte";
  import GecmisAsilar from "./screens/GecmisAsilar.svelte";
  import BildirimIzni from "./screens/BildirimIzni.svelte";
  import Bugun from "./screens/Bugun.svelte";
  import Cocuklar from "./screens/Cocuklar.svelte";
  import CocukDetay from "./screens/CocukDetay.svelte";
  import AsiKaydet from "./screens/AsiKaydet.svelte";
  import Rehber from "./screens/Rehber.svelte";
  import AsiBilgi from "./screens/AsiBilgi.svelte";
  import OzelAsi from "./screens/OzelAsi.svelte";
  import Ayarlar from "./screens/Ayarlar.svelte";
  import BildirimAyar from "./screens/BildirimAyar.svelte";
  import Yedek from "./screens/Yedek.svelte";
  import HataKaydi from "./screens/HataKaydi.svelte";
  import SaglikUyarisi from "./screens/SaglikUyarisi.svelte";
  import Doktorlar from "./screens/Doktorlar.svelte";
  import DoktorForm from "./screens/DoktorForm.svelte";
  import Rapor from "./screens/Rapor.svelte";
  import Aile from "./screens/Aile.svelte";
  import AileDavet from "./screens/AileDavet.svelte";
  import AileKatil from "./screens/AileKatil.svelte";
  import EsitlemeGelen from "./screens/EsitlemeGelen.svelte";
  import TakvimGuncelleme from "./screens/TakvimGuncelleme.svelte";
  import Yardim from "./screens/Yardim.svelte";
  import ENabizAktar from "./screens/ENabizAktar.svelte";
  import { applyTint } from "./lib/theme";
  import CinsiyetSec from "./screens/CinsiyetSec.svelte";
  import { HINT_TOPIC, isTopicId } from "./lib/help";
  import { markHintSeen } from "./lib/help/seen";

  type Screen =
    | "karsilama" | "gizlilik" | "cocukEkle" | "cocukDuzenle" | "gecmis" | "izin" | "bugun" | "cocuklar"
    | "cocukDetay" | "cocukOzel" | "ozel" | "rehber" | "asi" | "ayarlar" | "bildirimAyar" | "yedek" | "hataKaydi" | "uyari"
    | "doktorlar" | "doktorEkle" | "doktorDuzenle" | "rapor" | "aile" | "aileDavet" | "aileKatil" | "esitleme" | "takvimGuncelleme" | "yardim" | "enabiz" | "cinsiyet";

  const seg = $derived(router.route.segs);
  const query = $derived(router.route.query);
  const id = $derived(intParam(seg[1]));
  const sheetId = $derived(intParam(query.get("kaydet") ?? undefined));
  const hasChildren = $derived(app.children.length > 0);

  const screen = $derived.by((): Screen | null => {
    const [a, b, c] = seg;
    if (a === "karsilama" && seg.length === 1) return "karsilama";
    if (a === "gizlilik" && seg.length === 1) return "gizlilik";
    if (a === "cocuk-ekle" && seg.length === 1) return "cocukEkle";
    if (a === "gecmis" && id !== null && seg.length === 2) return "gecmis";
    if (a === "izin" && id !== null && seg.length === 2) return "izin";
    if (a === "bugun" && seg.length === 1) return "bugun";
    if (a === "cocuklar" && seg.length === 1) return "cocuklar";
    if (a === "cocuk" && id !== null) {
      if (seg.length === 2) return "cocukDetay";
      if (seg.length === 3 && c === "duzenle") return "cocukDuzenle";
      if (seg.length === 3 && c === "ozel") return "cocukOzel";
      if (seg.length === 3 && c === "rapor") return "rapor";
      if (seg.length === 3 && c === "enabiz") return "enabiz";
    }
    if (a === "cinsiyet" && seg.length === 1) return "cinsiyet";
    if (a === "esitleme" && seg.length === 1) return "esitleme";
    if (a === "takvim-guncellemesi" && seg.length === 1) return "takvimGuncelleme";
    if (a === "yardim" && seg.length <= 2) return "yardim";
    if (a === "ozel" && seg.length === 1) return "ozel";
    if (a === "rehber" && seg.length === 1) return "rehber";
    if (a === "asi" && b && seg.length === 2) return "asi";
    if (a === "ayarlar") {
      if (seg.length === 1) return "ayarlar";
      if (seg.length === 2 && b === "bildirim") return "bildirimAyar";
      if (seg.length === 2 && b === "yedek") return "yedek";
      if (seg.length === 2 && b === "hata-kaydi") return "hataKaydi";
      if (seg.length === 2 && b === "uyari") return "uyari";
      if (b === "aile") {
        if (seg.length === 2) return "aile";
        if (seg.length === 3 && c === "davet") return "aileDavet";
        if (seg.length === 3 && c === "katil") return "aileKatil";
      }
      if (seg.length === 2 && b === "doktorlar") return "doktorlar";
      if (seg.length === 2 && b === "doktor-ekle") return "doktorEkle";
      if (seg.length === 3 && b === "doktor" && intParam(c) !== null) return "doktorDuzenle";
    }
    return null;
  });

  // Debug derlemesi: ekran görüntüleri için açılış (bkz. src-tauri/src/demo.rs). Release'te komut null döner.
  let debugBooted = false;
  $effect(() => {
    if (!app.ready || debugBooted) return;
    debugBooted = true;
    api.debugBoot().then(async (b) => {
      if (!b) return;
      if (b.lang) setLangSetting(b.lang);
      for (const h of Object.keys(HINT_TOPIC)) markHintSeen(h);
      finishOnboarding();
      await refresh();
      await refreshContacts();
      if (b.route) replace(b.route);
      // Ekran görüntüsü için sayfanın sonunu göster (ör. ASI_ROUTE=/ayarlar?kaydir=son).
      if (b.route?.includes("kaydir=son")) {
        setTimeout(() => {
          for (const el of document.querySelectorAll<HTMLElement>("main, main *")) {
            if (el.scrollHeight > el.clientHeight + 4) el.scrollTop = el.scrollHeight;
          }
          window.scrollTo(0, document.documentElement.scrollHeight);
        }, 800);
      }
    }).catch(() => {});
  });

  // Renk teması: açık çocuk ekranı o çocuğu seçili yapar; seçili çocuk kızsa pembe, değilse mavi.
  const CHILD_SCREENS: (Screen | null)[] = ["cocukDetay", "cocukDuzenle", "cocukOzel", "rapor", "enabiz", "gecmis", "izin"];
  $effect(() => {
    if (id !== null && CHILD_SCREENS.includes(screen) && childById(id)) app.activeChildId = id;
  });
  $effect(() => {
    const c = childById(app.activeChildId) ?? app.children[0];
    applyTint(c?.gender === "k" ? "pink" : "blue");
  });

  // <html lang dir>: dil değişince (Ayarlar) anında güncellenir.
  $effect(() => applyDocumentLang(i18n.lang));

  // Rota koruması: yönlendirmeler geçmiş girdisini değiştirir (geri tuşu döngüye girmez).
  $effect(() => {
    if (!app.ready) return;
    const home = !hasChildren && !app.onboardingDone ? "/karsilama" : "/bugun";
    if (screen === null) return replace(home);
    // Bilinmeyen yardım konusu: konu listesine.
    if (screen === "yardim" && seg.length === 2 && !isTopicId(seg[1])) return replace("/yardim");
    // Çocuğu olan kullanıcı karşılama ekranlarına dönmez (Gizlilik, Ayarlar'dan ?bilgi ile açılır).
    // Çocuğu olmadan kurulumu bitiren (karşılamadan aileye katılan) de geri tuşuyla karşılamaya düşmez.
    if ((hasChildren || app.onboardingDone) && screen === "karsilama") return replace("/bugun");
    if (hasChildren && screen === "gizlilik" && !query.has("bilgi")) return replace("/bugun");
    // Var olmayan çocuğa işaret eden rotalar.
    if ((screen === "cocukDetay" || screen === "cocukDuzenle" || screen === "cocukOzel" || screen === "rapor" || screen === "enabiz" || screen === "gecmis" || screen === "izin") && !childById(id)) {
      return replace("/bugun");
    }
    // Gelen eşitleme dosyası yoksa (uygulandı/silindi ya da elle yazılmış adres) önizleme ekranı açılmaz.
    if (screen === "esitleme" && !family.incoming) return replace("/bugun");
    // Var olmayan kişiye işaret eden rota (silinmiş ya da elle yazılmış).
    if (screen === "doktorDuzenle" && !contactById(intParam(seg[2]))) return replace("/ayarlar/doktorlar");
    // Cinsiyet zorunlu: boş kalmış eski kayıtlar için seçim ekranı (gelen eşitleme önizlemesi bölünmez).
    const noGender = app.children.some((c) => c.gender !== "k" && c.gender !== "e");
    if (noGender && screen !== "cinsiyet" && screen !== "esitleme" && screen !== "gizlilik") return replace("/cinsiyet");
    if (!noGender && screen === "cinsiyet") return replace("/bugun");
    // Çocuklar sekmesi: tek çocuk varsa doğrudan çizelgesi.
    if (screen === "cocuklar" && app.children.length === 1) return replace(`/cocuk/${app.children[0].id}`);
  });

  // Sesli asistan / kısayol: Rust doğrulanmış hedefi verir; yalnızca yönlendirilir, kayıt kullanıcıda.
  let voiceBusy = false;
  async function takeVoice(): Promise<void> {
    if (voiceBusy || !app.ready) return;
    voiceBusy = true;
    try {
      const target = await api.takeVoiceLink();
      if (!target) return;
      await refresh(); // dozlar güncel olsun; AsiKaydet app.doses'tan okur
      const r = voiceRoute(target);
      // Aile bağlantısı: kod yalnızca katılma formuna konur; kullanıcı onaylamadan ASLA katılınmaz.
      if (r.familyCode) family.joinCode = r.familyCode;
      // Katılma ekranı zaten açıksa (ör. karşılamadan gelinip QR okutuldu) geçmişe yeni kayıt eklenmez;
      // yoksa katıldıktan sonra geri tuşu yeniden katılma formunu açardı.
      if (router.route.path === r.to) { const q = router.route.query.toString(); replace(q ? `${r.to}?${q}` : r.to); }
      else navigate(r.to);
      if (r.toast) showToast(r.toast);
    } catch {
      // Sesli bağlantı hatası uygulamayı bozmaz.
    } finally {
      voiceBusy = false;
    }
  }

  // Soğuk açılışta bekleyen bağlantıyı hazır olunca al.
  $effect(() => {
    if (app.ready) void takeVoice();
  });

  // Dil Rust tarafına da bildirilir (bildirim metinleri, hata iletileri, eşitleme özetleri o dilde üretilsin).
  $effect(() => {
    if (!app.ready) return;
    const lang = i18n.lang;
    void api.setSetting("dil", lang).catch(() => {});
  });

  // Takvim güncelleme özeti ve aile durumu: açılışta bir kez.
  $effect(() => {
    if (!app.ready) return;
    void refreshScheduleUpdate();
    void refreshFamily();
  });

  // Gelen .asitakvimi eşitleme dosyası: soğuk açılışta bekleyen yol + çalışırken olay. Veritabanı hazır olunca önizleme açılır.
  let pendingIncoming = $state<string | null>(null);
  $effect(() => {
    if (!app.ready || pendingIncoming === null) return;
    const p = pendingIncoming;
    pendingIncoming = null;
    openIncoming(p);
  });
  async function takeIncoming(): Promise<void> {
    try {
      const p = await takePendingSyncFile();
      if (p) pendingIncoming = p;
    } catch {
      // dosya açma hatası uygulamayı bozmaz
    }
  }

  // Açılış ekranı (index.html #splash): ilk ekran ya da yükleme hatası hazır olunca solarak kalkar.
  $effect(() => {
    if (!app.ready && !app.loadError) return;
    const splash = document.getElementById("splash");
    if (!splash) return;
    requestAnimationFrame(() => {
      splash.classList.add("out");
      setTimeout(() => splash.remove(), 300);
    });
  });

  onMount(() => {
    void init();
    void takeIncoming();
    const offFile = onSyncFileOpened((p) => (pendingIncoming = p));
    const onVisible = () => {
      if (document.visibilityState !== "visible" || !app.ready) return;
      void takeIncoming();
      void refreshScheduleUpdate();
      void loadPermission();
      void refresh().catch(() => {}); // gün değişmiş ya da dışarıda izin durumu değişmiş olabilir
      void takeVoice();
    };
    const onVoice = () => void takeVoice();
    document.addEventListener("visibilitychange", onVisible);
    window.addEventListener("asi-voice", onVoice);
    return () => {
      offFile();
      document.removeEventListener("visibilitychange", onVisible);
      window.removeEventListener("asi-voice", onVoice);
    };
  });
</script>

{#if app.loadError}
  <main class="boot">
    <h1>{t("app.name")}</h1>
    <p role="alert">{app.loadError}</p>
    <button type="button" class="btn" onclick={() => init()}>{t("common.retry")}</button>
  </main>
{:else if !app.ready}
  <main class="boot" aria-busy="true"><span class="sr-only">{t("common.loading")}</span></main>
{:else}
  {#if screen === "karsilama"}<Karsilama />
  {:else if screen === "gizlilik"}<Gizlilik />
  {:else if screen === "cocukEkle"}<CocukEkle />
  {:else if screen === "cocukDuzenle" && id !== null}<CocukEkle editId={id} />
  {:else if screen === "gecmis" && id !== null}<GecmisAsilar childId={id} />
  {:else if screen === "cinsiyet"}<CinsiyetSec />
  {:else if screen === "enabiz" && id !== null}<ENabizAktar childId={id} onboarding={query.has("ilk")} kart={query.has("kart")} />
  {:else if screen === "izin" && id !== null}<BildirimIzni childId={id} />
  {:else if screen === "bugun"}<Bugun />
  {:else if screen === "cocuklar"}<Cocuklar />
  {:else if screen === "cocukDetay" && id !== null}<CocukDetay childId={id} />
  {:else if screen === "cocukOzel" && id !== null}<OzelAsi childId={id} />
  {:else if screen === "ozel"}<OzelAsi childId={null} />
  {:else if screen === "rehber"}<Rehber />
  {:else if screen === "asi"}<AsiBilgi kod={seg[1]} />
  {:else if screen === "ayarlar"}<Ayarlar />
  {:else if screen === "bildirimAyar"}<BildirimAyar />
  {:else if screen === "yedek"}<Yedek />
  {:else if screen === "hataKaydi"}<HataKaydi />
  {:else if screen === "uyari"}<SaglikUyarisi />
  {:else if screen === "doktorlar"}<Doktorlar />
  {:else if screen === "doktorEkle"}<DoktorForm />
  {:else if screen === "doktorDuzenle"}<DoktorForm editId={intParam(seg[2])} />
  {:else if screen === "rapor" && id !== null}<Rapor childId={id} />
  {:else if screen === "aile"}<Aile />
  {:else if screen === "aileDavet"}<AileDavet />
  {:else if screen === "aileKatil"}<AileKatil />
  {:else if screen === "esitleme"}<EsitlemeGelen />
  {:else if screen === "takvimGuncelleme"}<TakvimGuncelleme />
  {:else if screen === "yardim"}{#key seg[1] ?? ""}<Yardim topic={seg[1]} />{/key}
  {/if}

  {#if sheetId !== null}
    {#key sheetId}<AsiKaydet doseId={sheetId} />{/key}
  {/if}
{/if}

<Modal open={family.outbox.length > 0} title={t("family.send.title")} onclose={closeOutbox}>
  <p class="otext">{t("family.send.multi")}</p>
  <div class="obtns">
    {#each family.outbox as _, i (i)}
      <button type="button" class="btn small" onclick={() => shareOutboxFile(i)}>{t("family.send.file", { n: i + 1, total: family.outbox.length })}</button>
    {/each}
    <button type="button" class="btn outline" onclick={closeOutbox}>{t("common.close")}</button>
  </div>
</Modal>

<Toast />

<style>
  .boot {
    min-height: 100dvh; display: flex; flex-direction: column; align-items: center; justify-content: center;
    gap: 16px; padding: 24px; max-width: 420px; margin: 0 auto; text-align: center;
  }
  .otext { font-size: 15px; line-height: 1.5; color: var(--text-2); margin-bottom: 14px; }
  .obtns { display: flex; flex-direction: column; gap: 10px; }
  .boot h1 { font-weight: 800; font-size: 24px; }
  .boot p { color: var(--warn); line-height: 1.5; }
</style>
