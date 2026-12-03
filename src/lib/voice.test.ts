import { describe, expect, it } from "vitest";
import { voiceRoute, type VoiceTarget } from "./voice";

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
});
