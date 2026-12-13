/** Kayıtlı (E.164) telefonu okunur gösterir: Türkiye numaraları "0532 123 45 67", diğerleri olduğu gibi. */
export function phoneDisplay(s: string): string {
  const m = /^\+90(\d{3})(\d{3})(\d{2})(\d{2})$/.exec(s.replace(/\s/g, ""));
  return m ? `0${m[1]} ${m[2]} ${m[3]} ${m[4]}` : s;
}

/** Arka uçtaki `validate::phone` ile aynı kural: geçerliyse true. Son söz yine arka ucundur. */
export function phoneValid(raw: string): boolean {
  const c = raw.replace(/[\s\-()]/g, "");
  if (!c || !/^[\x00-\x7f]+$/.test(c)) return false;
  let plus = false;
  let d = c;
  if (d.startsWith("+")) { plus = true; d = d.slice(1); }
  else if (d.startsWith("00")) { plus = true; d = d.slice(2); }
  if (!/^\d+$/.test(d)) return false;
  const trNational = (n: string) => n.length === 10 && /^[2-58]/.test(n);
  if (plus) {
    if (d.startsWith("90")) return trNational(d.slice(2));
    return d.length >= 8 && d.length <= 15 && !d.startsWith("0");
  }
  return trNational(d.startsWith("0") ? d.slice(1) : d);
}

/** Arka uçtaki `validate::email` ile aynı kural (uzunluk ayrıca denetlenir). */
export function emailValid(raw: string): boolean {
  const t = raw.trim();
  if (!t || /[\s\p{Cc}]/u.test(t)) return false;
  if (t.split("@").length !== 2) return false;
  const [local, domain] = t.split("@");
  if (!local || Array.from(local).length > 64) return false;
  if (local.startsWith(".") || local.endsWith(".") || local.includes("..")) return false;
  if (!domain.includes(".") || domain.split(".").some((p) => !p) || domain.startsWith("-")) return false;
  return !/[<>,;:"\\?#%&]/.test(t);
}
