<script lang="ts">
  import { onMount } from "svelte";
  import { router, replace, navigate, intParam } from "./lib/router.svelte";
  import { api } from "./lib/api";
  import { voiceRoute } from "./lib/voice";
  import { showToast } from "./lib/toast.svelte";
  import { app, init, refresh, loadPermission, childById, contactById } from "./lib/state.svelte";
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
  import SaglikUyarisi from "./screens/SaglikUyarisi.svelte";
  import Doktorlar from "./screens/Doktorlar.svelte";
  import DoktorForm from "./screens/DoktorForm.svelte";
  import Rapor from "./screens/Rapor.svelte";

  type Screen =
    | "karsilama" | "gizlilik" | "cocukEkle" | "cocukDuzenle" | "gecmis" | "izin" | "bugun" | "cocuklar"
    | "cocukDetay" | "cocukOzel" | "ozel" | "rehber" | "asi" | "ayarlar" | "bildirimAyar" | "yedek" | "uyari"
    | "doktorlar" | "doktorEkle" | "doktorDuzenle" | "rapor";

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
    }
    if (a === "ozel" && seg.length === 1) return "ozel";
    if (a === "rehber" && seg.length === 1) return "rehber";
    if (a === "asi" && b && seg.length === 2) return "asi";
    if (a === "ayarlar") {
      if (seg.length === 1) return "ayarlar";
      if (seg.length === 2 && b === "bildirim") return "bildirimAyar";
      if (seg.length === 2 && b === "yedek") return "yedek";
      if (seg.length === 2 && b === "uyari") return "uyari";
      if (seg.length === 2 && b === "doktorlar") return "doktorlar";
      if (seg.length === 2 && b === "doktor-ekle") return "doktorEkle";
      if (seg.length === 3 && b === "doktor" && intParam(c) !== null) return "doktorDuzenle";
    }
    return null;
  });

  // Rota koruması: yönlendirmeler geçmiş girdisini değiştirir (geri tuşu döngüye girmez).
  $effect(() => {
    if (!app.ready) return;
    const home = !hasChildren && !app.onboardingDone ? "/karsilama" : "/bugun";
    if (screen === null) return replace(home);
    // Çocuğu olan kullanıcı karşılama ekranlarına dönmez (Gizlilik, Ayarlar'dan ?bilgi ile açılır).
    if (hasChildren && (screen === "karsilama" || (screen === "gizlilik" && !query.has("bilgi")))) return replace("/bugun");
    // Var olmayan çocuğa işaret eden rotalar.
    if ((screen === "cocukDetay" || screen === "cocukDuzenle" || screen === "cocukOzel" || screen === "rapor" || screen === "gecmis" || screen === "izin") && !childById(id)) {
      return replace("/bugun");
    }
    // Var olmayan kişiye işaret eden rota (silinmiş ya da elle yazılmış).
    if (screen === "doktorDuzenle" && !contactById(intParam(seg[2]))) return replace("/ayarlar/doktorlar");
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
      navigate(r.to);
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

  onMount(() => {
    void init();
    const onVisible = () => {
      if (document.visibilityState !== "visible" || !app.ready) return;
      void loadPermission();
      void refresh().catch(() => {}); // gün değişmiş ya da dışarıda izin durumu değişmiş olabilir
      void takeVoice();
    };
    const onVoice = () => void takeVoice();
    document.addEventListener("visibilitychange", onVisible);
    window.addEventListener("asi-voice", onVoice);
    return () => {
      document.removeEventListener("visibilitychange", onVisible);
      window.removeEventListener("asi-voice", onVoice);
    };
  });
</script>

{#if app.loadError}
  <main class="boot">
    <h1>Aşı Takvimi</h1>
    <p role="alert">{app.loadError}</p>
    <button type="button" class="btn" onclick={() => init()}>Yeniden dene</button>
  </main>
{:else if !app.ready}
  <main class="boot" aria-busy="true"><span class="sr-only">Yükleniyor</span></main>
{:else}
  {#if screen === "karsilama"}<Karsilama />
  {:else if screen === "gizlilik"}<Gizlilik />
  {:else if screen === "cocukEkle"}<CocukEkle />
  {:else if screen === "cocukDuzenle" && id !== null}<CocukEkle editId={id} />
  {:else if screen === "gecmis" && id !== null}<GecmisAsilar childId={id} />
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
  {:else if screen === "uyari"}<SaglikUyarisi />
  {:else if screen === "doktorlar"}<Doktorlar />
  {:else if screen === "doktorEkle"}<DoktorForm />
  {:else if screen === "doktorDuzenle"}<DoktorForm editId={intParam(seg[2])} />
  {:else if screen === "rapor" && id !== null}<Rapor childId={id} />
  {/if}

  {#if sheetId !== null}
    {#key sheetId}<AsiKaydet doseId={sheetId} />{/key}
  {/if}
{/if}

<Toast />

<style>
  .boot {
    min-height: 100dvh; display: flex; flex-direction: column; align-items: center; justify-content: center;
    gap: 16px; padding: 24px; max-width: 420px; margin: 0 auto; text-align: center;
  }
  .boot h1 { font-weight: 800; font-size: 24px; }
  .boot p { color: var(--warn); line-height: 1.5; }
</style>
