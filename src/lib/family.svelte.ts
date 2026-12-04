// Aile eşitlemesi durumu ve ortak işlemler: durum önbelleği, gelen dosya, gönderme (paylaşım menüsü),
// takvim güncelleme özeti. Kod/anahtar burada TUTULMAZ; davet kodu yalnızca davet ekranında bellekte yaşar.
import { api, type FamilyStatus, type ScheduleUpdate } from "./api";
import { hasScheduleChanges } from "./family";
import { errorText, t } from "./i18n.svelte";
import { NativeUnavailableError, shareSyncFile } from "./native";
import { navigate } from "./router.svelte";
import { showToast } from "./toast.svelte";

interface FamilyState {
  status: FamilyStatus | null;
  update: ScheduleUpdate | null;
  /** Açılan eşitleme dosyasının (uygulama önbelleğindeki) yolu; önizleme ekranı bunu okur. */
  incoming: string | null;
  /** Derin bağlantıyla gelen kod (yalnızca önizleme için; asla otomatik katılmaz). */
  joinCode: string;
  /** Telefon adı taslağı (Aile kur / Aileye katıl arasında taşınır). */
  draftName: string;
  /** Birden çok dosyalı gönderimde dosya yolları (ekranda sırayla paylaştırılır). */
  outbox: string[];
  sending: boolean;
}

export const family = $state<FamilyState>({ status: null, update: null, incoming: null, joinCode: "", draftName: "", outbox: [], sending: false });

export async function refreshFamily(): Promise<void> {
  try {
    family.status = await api.familyStatus();
  } catch {
    family.status = null;
  }
}

export async function refreshScheduleUpdate(): Promise<void> {
  try {
    const u = await api.scheduleUpdateSummary();
    family.update = hasScheduleChanges(u) ? u : null;
  } catch {
    family.update = null;
  }
}

export async function dismissScheduleUpdate(): Promise<void> {
  try {
    await api.scheduleUpdateDismiss();
  } catch (e) {
    showToast(errorText(e), "error");
    return;
  }
  family.update = null;
}

function shareError(e: unknown): void {
  showToast(e instanceof NativeUnavailableError ? t("family.send.unavailable") : errorText(e), "error");
}

/** Bekleyen değişiklikleri dosyaya yazar ve paylaşım menüsünü açar. Birden çok dosya varsa `family.outbox` doldurulur. */
export async function sendChanges(peer?: string | null): Promise<boolean> {
  if (family.sending) return false;
  family.sending = true;
  try {
    const r = await api.syncExport(peer);
    if (r.paths.length === 0) return false;
    if (r.paths.length === 1) {
      await shareSyncFile(r.paths[0], t("family.share.title"));
      return true;
    }
    family.outbox = r.paths;
    return true;
  } catch (e) {
    shareError(e);
    return false;
  } finally {
    family.sending = false;
    void refreshFamily();
  }
}

/** Çok dosyalı gönderimde `i`. dosyayı paylaştırır. */
export async function shareOutboxFile(i: number): Promise<void> {
  const path = family.outbox[i];
  if (!path) return;
  try {
    await shareSyncFile(path, t("family.share.titleN", { n: i + 1, total: family.outbox.length }));
  } catch (e) {
    shareError(e);
  }
}

export function closeOutbox(): void {
  family.outbox = [];
}

/** Dışarıdan açılan `.asitakvimi` dosyası: yolu saklar, önizleme ekranına götürür. */
export function openIncoming(path: string): void {
  family.incoming = path;
  navigate("/esitleme");
}
