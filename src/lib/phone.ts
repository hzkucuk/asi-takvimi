/** Kayıtlı (E.164) telefonu okunur gösterir: Türkiye numaraları "0532 123 45 67", diğerleri olduğu gibi. */
export function phoneDisplay(s: string): string {
  const m = /^\+90(\d{3})(\d{3})(\d{2})(\d{2})$/.exec(s.replace(/\s/g, ""));
  return m ? `0${m[1]} ${m[2]} ${m[3]} ${m[4]}` : s;
}
