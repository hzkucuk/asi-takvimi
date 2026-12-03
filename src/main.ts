import "@fontsource/manrope/600.css";
import "@fontsource/manrope/700.css";
import "@fontsource/manrope/800.css";
import "@fontsource/inter/400.css";
import "@fontsource/inter/500.css";
import "@fontsource/inter/600.css";
import "./app.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { storage } from "./lib/storage";
import { applyTheme } from "./lib/theme";

// İlk boyamada tema yanıp sönmesin diye son bilinen tema hemen uygulanır (asıl kaynak arka uç ayarıdır).
applyTheme(storage.theme());

export default mount(App, { target: document.getElementById("app")! });
