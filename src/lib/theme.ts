import { storage } from "./storage";

export type ThemeSetting = "system" | "light" | "dark";

export function isTheme(v: string | null | undefined): v is ThemeSetting {
  return v === "system" || v === "light" || v === "dark";
}

/** "system" iken öznitelik kaldırılır ve CSS prefers-color-scheme'e bırakılır. */
export function applyTheme(t: string | null | undefined): void {
  const root = document.documentElement;
  if (t === "light" || t === "dark") root.setAttribute("data-theme", t);
  else root.removeAttribute("data-theme");
  if (isTheme(t)) storage.setTheme(t);
}

export type Tint = "blue" | "pink";

/** Seçili çocuğun rengi: kızsa pembe, erkekse mavi. Değişim View Transitions ile yumuşak solmayla yapılır
 *  (destek yoksa ya da hareket azaltıldıysa anında). */
export function applyTint(tint: Tint): void {
  const root = document.documentElement;
  const cur: Tint = root.getAttribute("data-tint") === "pink" ? "pink" : "blue";
  if (cur === tint) return;
  const set = () => {
    if (tint === "pink") root.setAttribute("data-tint", "pink");
    else root.removeAttribute("data-tint");
  };
  const reduce = typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
  const vt = (document as Document & { startViewTransition?: (cb: () => void) => unknown }).startViewTransition;
  if (!reduce && typeof vt === "function" && root.hasAttribute("data-tint-ready")) vt.call(document, set);
  else set();
  root.setAttribute("data-tint-ready", "");
}
