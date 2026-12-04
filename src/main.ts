import "@fontsource/bricolage-grotesque/600.css";
import "@fontsource/bricolage-grotesque/700.css";
import "@fontsource/bricolage-grotesque/800.css";
import "@fontsource/onest/400.css";
import "@fontsource/onest/500.css";
import "@fontsource/onest/600.css";
import "@fontsource/onest/700.css";
// Arapça glifler için yedek yazı tipi (OFL, yerel paket; yalnızca "arabic" alt kümesi).
import "@fontsource/noto-sans-arabic/arabic-400.css";
import "@fontsource/noto-sans-arabic/arabic-600.css";
import "@fontsource/noto-sans-arabic/arabic-700.css";
import "./app.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { storage } from "./lib/storage";
import { applyTheme } from "./lib/theme";
import { initI18n } from "./lib/i18n.svelte";

// İlk boyamada tema yanıp sönmesin diye son bilinen tema hemen uygulanır (asıl kaynak arka uç ayarıdır).
applyTheme(storage.theme());
// Kayıtlı (ya da sistem) dili ve <html lang dir> özniteliklerini ilk boyamadan önce uygula.
initI18n();

// Android: gezinme çubuğu/klavye yüksekliği (yerel AsiInsets arayüzü). Sonraki değişiklikleri yerel taraf
// doğrudan yazar; bu yalnız sayfa yüklenmeden önce ölçülen değeri alır.
const nativeInsets = (window as unknown as { AsiInsets?: { bottom(): number } }).AsiInsets;
if (nativeInsets) document.documentElement.style.setProperty("--android-inset-bottom", `${nativeInsets.bottom()}px`);

export default mount(App, { target: document.getElementById("app")! });
