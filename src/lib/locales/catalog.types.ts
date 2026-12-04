// Aşı kataloğu çevirileri. Katalog (Rust: src-tauri/data/tr-takvim-*.json) Türkçedir ve değiştirilmez;
// ön yüz, dil Türkçe değilken bu tabloları `kod` ve öneri adına göre üstüne bindirir.
// Katalogda yeni bir kod ya da öneri çıkarsa catalog.test.ts bu dosyaların eksiğini yakalar.
export type VaccineCode =
  | "HEPB" | "BCG" | "KPA" | "ALTILI" | "OPA" | "KKK" | "SUCICEGI" | "HEPA" | "DABTIPA" | "TD";

export interface VaccineText { ad: string; kisa_ad: string; tam_ad: string; aciklama: string }
export interface SuggestionText { ad: string; not: string }

/** Önerilerin anahtarı katalogdaki Türkçe `ad` metnidir. */
export type SuggestionKey =
  | "HPV (Human Papilloma Virüsü)"
  | "Rotavirüs"
  | "Meningokok (ACWY ve B)"
  | "Grip (influenza)"
  | "Herpes zoster, RSV vb.";

export interface CatalogTexts {
  vaccines: Record<VaccineCode, VaccineText>;
  suggestions: Record<SuggestionKey, SuggestionText>;
  /** `kaynak_ozet` metninin çevirisi; anahtar katalog sürümü (`surum`). */
  sources: Record<string, string>;
}
