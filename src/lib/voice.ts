// Sesli asistan / kısayol bağlantılarının ön yüz tarafı. Ham URL ön yüze HİÇ gelmez:
// Rust (voice.rs) URL'yi doğrular, çocuğu/dozu çözer ve yalnızca bu `VoiceTarget`'ı verir.
// Buradaki işlem yalnızca yönlendirmedir; kayıt, AsiKaydet'te kullanıcı "Kaydet"e basınca yapılır.
import { intParam } from "./router.svelte";

export interface VoiceTarget {
  kind: "kaydet" | "siradaki" | "aile" | "bugun" | "takvim-guncellemesi";
  /** Yalnızca "aile": katılma önizlemesine verilecek kod. Kullanıcı onaylamadan ASLA katılınmaz. */
  family_code?: string | null;
  child_id: number | null;
  dose_id: number | null;
  /** Rust'ta üretilmiş hazır Türkçe bilgi mesajı (URL'den gelen metin içermez). */
  notice: string | null;
}

export interface VoiceRoute {
  to: string;
  toast: string | null;
  /** "aile" bağlantısından gelen kod; adres çubuğuna/geçmişe yazılmaz, bellekte taşınır. */
  familyCode?: string;
}

/** Kod yalnızca harf, rakam ve tire içerebilir (en çok 40 karakter); aksi halde yok sayılır. */
export function cleanFamilyCode(c: unknown): string | null {
  return typeof c === "string" && /^[0-9A-Za-z-]{1,40}$/.test(c) ? c : null;
}

/** Kimlikleri `intParam` ile yeniden doğrular; doğrulanamayan kimlik "yok" sayılır. */
function id(n: number | null): number | null {
  return n === null ? null : intParam(String(n));
}

export function voiceRoute(t: VoiceTarget): VoiceRoute {
  const toast = typeof t.notice === "string" && t.notice.length <= 200 ? t.notice : null;
  if (t.kind === "aile") {
    const code = cleanFamilyCode(t.family_code);
    return code ? { to: "/ayarlar/aile/katil", toast: null, familyCode: code } : { to: "/ayarlar/aile/katil", toast: null };
  }
  if (t.kind === "takvim-guncellemesi") return { to: "/takvim-guncellemesi", toast: null };
  if (t.kind !== "kaydet") return { to: "/bugun", toast: null };
  const child = id(t.child_id);
  const dose = id(t.dose_id);
  if (child !== null && dose !== null) return { to: `/cocuk/${child}?kaydet=${dose}`, toast: null };
  if (child !== null) return { to: `/cocuk/${child}`, toast };
  return { to: "/bugun", toast };
}
