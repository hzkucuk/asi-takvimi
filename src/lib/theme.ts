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
