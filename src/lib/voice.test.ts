import { describe, expect, it } from "vitest";
import { cleanFamilyCode, voiceRoute, type VoiceTarget } from "./voice";

const t = (p: Partial<VoiceTarget>): VoiceTarget => ({ kind: "kaydet", child_id: null, dose_id: null, notice: null, ...p });

describe("voiceRoute", () => {
  it("siradaki -> Bugün", () => {
    expect(voiceRoute(t({ kind: "siradaki" }))).toEqual({ to: "/bugun", toast: null });
  });
  it("çocuk + doz -> kayıt alt sayfası", () => {
    expect(voiceRoute(t({ child_id: 3, dose_id: 41 }))).toEqual({ to: "/cocuk/3?kaydet=41", toast: null });
  });
  it("doz bulunamadı -> çocuğun çizelgesi + toast", () => {
    expect(voiceRoute(t({ child_id: 3, notice: "Aşı bulunamadı." }))).toEqual({ to: "/cocuk/3", toast: "Aşı bulunamadı." });
  });
  it("çocuk yok -> Bugün + toast", () => {
    expect(voiceRoute(t({ notice: "Çocuk bulunamadı." }))).toEqual({ to: "/bugun", toast: "Çocuk bulunamadı." });
    expect(voiceRoute(t({}))).toEqual({ to: "/bugun", toast: null });
  });
  it("geçersiz kimlikler yok sayılır", () => {
    expect(voiceRoute(t({ child_id: -1, dose_id: 5 })).to).toBe("/bugun");
    expect(voiceRoute(t({ child_id: 1.5, dose_id: 5 })).to).toBe("/bugun");
    expect(voiceRoute(t({ child_id: 2, dose_id: 1e12 })).to).toBe("/cocuk/2");
  });
  it("beklenmeyen tür Bugün'e düşer", () => {
    expect(voiceRoute({ kind: "x" as never, child_id: 1, dose_id: 2, notice: null }).to).toBe("/bugun");
  });
  it("aşırı uzun bildirim atılır", () => {
    expect(voiceRoute(t({ notice: "a".repeat(201) })).toast).toBeNull();
  });
  it("aile bağlantısı -> katılma ekranı, kod bellekte taşınır (adrese yazılmaz)", () => {
    const r = voiceRoute(t({ kind: "aile", family_code: "ABCD-EFGH-JKMN-PQRS-TVWX-YZ01" }));
    expect(r).toEqual({ to: "/ayarlar/aile/katil", toast: null, familyCode: "ABCD-EFGH-JKMN-PQRS-TVWX-YZ01" });
    expect(r.to).not.toContain("ABCD");
  });
  it("aile bağlantısı geçersiz kodla yine katılma ekranına gider ama kodsuz", () => {
    expect(voiceRoute(t({ kind: "aile", family_code: "a b<script>" }))).toEqual({ to: "/ayarlar/aile/katil", toast: null });
    expect(voiceRoute(t({ kind: "aile", family_code: null })).familyCode).toBeUndefined();
  });
  it("bugun ve takvim-guncellemesi", () => {
    expect(voiceRoute(t({ kind: "bugun" }))).toEqual({ to: "/bugun", toast: null });
    expect(voiceRoute(t({ kind: "takvim-guncellemesi" }))).toEqual({ to: "/takvim-guncellemesi", toast: null });
  });
  it("cleanFamilyCode", () => {
    expect(cleanFamilyCode("ABCD-1234")).toBe("ABCD-1234");
    expect(cleanFamilyCode("x".repeat(41))).toBeNull();
    expect(cleanFamilyCode(5)).toBeNull();
  });
});
