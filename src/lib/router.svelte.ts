// Bağımlılıksız hash yönlendirici. Her geçiş tarayıcı geçmişine girer; Android geri tuşu WebView
// geçmişiyle çalışır. Alt sayfa (AsiKaydet) `?kaydet=ID` sorgusuyla açılır; geri tuşu kapatır.

export interface Route {
  path: string;
  segs: string[];
  query: URLSearchParams;
}

function parse(hash: string): Route {
  const raw = hash.replace(/^#/, "");
  const q = raw.indexOf("?");
  const pathPart = q >= 0 ? raw.slice(0, q) : raw;
  const queryPart = q >= 0 ? raw.slice(q + 1) : "";
  const segs = pathPart.split("/").filter(Boolean).map((s) => {
    try { return decodeURIComponent(s); } catch { return s; }
  });
  return { path: "/" + segs.join("/"), segs, query: new URLSearchParams(queryPart) };
}

let idx = typeof history !== "undefined" && typeof history.state?.i === "number" ? history.state.i : 0;

export const router = $state<{ route: Route }>({ route: parse(typeof location !== "undefined" ? location.hash : "") });

function sync(): void {
  const s = history.state;
  if (s && typeof s.i === "number") idx = s.i;
  else {
    // Bağlantı tıklaması gibi yerel hash geçişi: yeni geçmiş girdisi.
    idx += 1;
    history.replaceState({ i: idx }, "");
  }
  router.route = parse(location.hash);
}

if (typeof window !== "undefined") {
  window.addEventListener("popstate", sync);
  window.addEventListener("hashchange", sync);
}

/** Kök hash'i yoksa (ilk açılış) başlangıç rotasını geçmiş girdisini değiştirerek yazar. */
export function replace(to: string): void {
  history.replaceState({ i: idx }, "", "#" + to);
  router.route = parse(location.hash);
}

export function navigate(to: string): void {
  if (location.hash === "#" + to) return;
  location.hash = to; // hashchange -> sync
}

/** Geçmişte geri gidilebiliyorsa geri; yoksa `fallback`'e yer değiştirir. */
export function goBack(fallback: string): void {
  if (idx > 0) history.back();
  else replace(fallback);
}

/** Geçerli sayfanın sorgusuna parametre ekleyerek (yeni geçmiş girdisi) bağlantı üretir. */
export function withQuery(route: Route, params: Record<string, string | number>): string {
  const q = new URLSearchParams(route.query);
  for (const [k, v] of Object.entries(params)) q.set(k, String(v));
  return `#${route.path}?${q.toString()}`;
}

export function openSheet(route: Route, doseId: number, extra: Record<string, string> = {}): void {
  navigate(withQuery(route, { kaydet: doseId, ...extra }).slice(1));
}

/** Alt sayfayı kapatır: açılırken eklenen geçmiş girdisine geri döner. */
export function closeSheet(route: Route): void {
  const q = new URLSearchParams(route.query);
  q.delete("kaydet");
  q.delete("durum");
  const rest = q.toString();
  goBack(rest ? `${route.path}?${rest}` : route.path);
}

export function intParam(s: string | undefined): number | null {
  if (s === undefined || !/^\d{1,9}$/.test(s)) return null;
  return parseInt(s, 10);
}
