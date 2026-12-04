// Fotoğraf yardımcıları: yerel katmandan sayfa alma + içe aktarma, profil fotoğrafı önbelleği.
import { api, type Photo, type PhotoKind } from "./api";
import { isScannerUnavailable, pickImage, scanDocument, type NativePage } from "./native";

export const DATA_URL = "data:image/jpeg;base64,";

/** Profil fotoğrafı küçük görüntüleri (çocuk kimliği -> data URL). */
export const profilePhotos = $state<{ map: Record<number, string> }>({ map: {} });

export function profileSrc(childId: number): string | undefined {
  return profilePhotos.map[childId];
}

export async function loadProfilePhotos(childIds: number[]): Promise<void> {
  const next: Record<number, string> = {};
  await Promise.all(childIds.map(async (id) => {
    try {
      const p = (await api.photoList(id)).find((x) => x.kind === "profil");
      if (p) next[id] = DATA_URL + (await api.photoData(p.id, "sync"));
    } catch { /* fotoğraf yoksa çizim kalır */ }
  }));
  profilePhotos.map = next;
}

export async function setProfileFromPage(childId: number, page: NativePage): Promise<Photo> {
  const p = await api.photoImport(childId, "profil", null, page.mainPath, page.syncPath);
  profilePhotos.map = { ...profilePhotos.map, [childId]: DATA_URL + (await api.photoData(p.id, "sync")) };
  return p;
}

export async function removeProfile(childId: number): Promise<void> {
  const list = await api.photoList(childId);
  for (const p of list.filter((x) => x.kind === "profil")) await api.photoDelete(p.id);
  const { [childId]: _gone, ...rest } = profilePhotos.map;
  profilePhotos.map = rest;
}

/** Belge tarayıcıdan (çok sayfa) ya da seçiciden sayfaları alır; tarayıcı yoksa seçiciye düşer. */
export async function acquirePages(mode: "scan" | "pick"): Promise<NativePage[]> {
  if (mode === "scan") {
    try {
      return (await scanDocument()) ?? [];
    } catch (e) {
      if (!isScannerUnavailable(e)) throw e;
    }
  }
  const one = await pickImage();
  return one ? [one] : [];
}

export async function importPages(
  pages: NativePage[], childId: number, kind: PhotoKind, doseId: number | null,
): Promise<Photo[]> {
  const out: Photo[] = [];
  for (const pg of pages) out.push(await api.photoImport(childId, kind, doseId, pg.mainPath, pg.syncPath));
  return out;
}
