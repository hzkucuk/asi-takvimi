// Çeviri dosyalarının ortak türleri.
export type PluralCat = "zero" | "one" | "two" | "few" | "many" | "other";
/** Çoğul biçimli ileti: `other` zorunlu; dilin gerektirdiği diğer kategoriler isteğe bağlı. */
export type Plural = Partial<Record<PluralCat, string>> & { other: string };
export type Msg = string | Plural;
