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
import { api } from "./lib/api";

// İlk boyamada tema yanıp sönmesin diye son bilinen tema hemen uygulanır (asıl kaynak arka uç ayarıdır).
applyTheme(storage.theme());
// Kayıtlı (ya da sistem) dili ve <html lang dir> özniteliklerini ilk boyamadan önce uygula.
initI18n();

// Android: gezinme çubuğu/klavye yüksekliği (yerel AsiInsets arayüzü). Sonraki değişiklikleri yerel taraf
// doğrudan yazar; bu yalnız sayfa yüklenmeden önce ölçülen değeri alır.
const nativeInsets = (window as unknown as { AsiInsets?: { bottom(): number } }).AsiInsets;
if (nativeInsets) document.documentElement.style.setProperty("--android-inset-bottom", `${nativeInsets.bottom()}px`);

// Yakalanmamış arayüz hataları hata kaydına (Ayarlar › Hata kaydı) yazılır; oturum başına en fazla 20.
let reported = 0;
function reportError(msg: string): void {
  if (reported++ >= 20) return;
  void api.errorLogClient(msg).catch(() => {});
}
window.addEventListener("error", (e) => {
  const file = (e.filename || "").split("/").pop() ?? "";
  reportError(`${e.message}${file ? ` @ ${file}:${e.lineno}` : ""}`);
});
window.addEventListener("unhandledrejection", (e) => {
  const r: unknown = e.reason;
  const msg = r instanceof Error ? `${r.name}: ${r.message}` : typeof r === "string" ? r : (JSON.stringify(r) ?? String(r));
  reportError(`söz verilen işlem: ${msg.slice(0, 300)}`);
});

export default mount(App, { target: document.getElementById("app")! });
