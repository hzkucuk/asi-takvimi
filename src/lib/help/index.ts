// Yardım içeriğine tek giriş noktası: dil seçimi, bölümlere göre gruplama, ipucu-konu bağlantıları.
import type { Lang } from "../i18n.svelte";
import tr, { type HintId, type TopicId } from "./tr";
import en from "./en";
import ar from "./ar";
import type { HelpPack, SectionId, Topic } from "./types";
import { SECTION_ORDER } from "./types";

export type { HintId, TopicId } from "./tr";
export type { HelpPack, HelpUi, Scenario, SectionId, Seg, Topic } from "./types";
export { parseRich, SECTION_ORDER, stripRich } from "./types";

export type Pack = HelpPack<TopicId, HintId>;

const PACKS: Record<Lang, Pack> = { tr, en, ar };

export function helpPack(lang: Lang): Pack {
  return PACKS[lang] ?? tr;
}

/** Her konunun bölümü. Kayıt eksikse tür hatası olur; sıra bu nesnedeki anahtar sırasıdır. */
export const TOPIC_SECTION: Record<TopicId, SectionId> = {
  "ilk-cocuk": "baslarken",
  "bugun-halka": "baslarken",
  "asi-kaydet": "asilar",
  telafi: "asilar",
  "ozel-asi": "asilar",
  "enabiz-aktar": "asilar",
  "takvim-guncelleme": "asilar",
  bildirimler: "hatirlatmalar",
  kisayollar: "hatirlatmalar",
  rapor: "paylasim",
  "aile-eslesme": "aile",
  "aile-gonder-ac": "aile",
  "aile-birlestir": "aile",
  fotograf: "fotograf",
  buyume: "fotograf",
  "asi-sonrasi": "fotograf",
  yedek: "yedek",
  "gizlilik-saglik": "yedek",
  "sorun-bildirim": "sorun",
  "sorun-dosya": "sorun",
  "sorun-es": "sorun",
  "sorun-parola": "sorun",
  "sorun-dogum": "sorun",
};

export const TOPIC_IDS = Object.keys(TOPIC_SECTION) as TopicId[];

export function isTopicId(v: unknown): v is TopicId {
  return typeof v === "string" && Object.prototype.hasOwnProperty.call(TOPIC_SECTION, v);
}

/** İpucu kartındaki "Nasıl yapılır?" bağlantısının açacağı konu. */
export const HINT_TOPIC: Record<HintId, TopicId> = {
  "hint.firstChild": "ilk-cocuk",
  "hint.ring": "bugun-halka",
  "hint.recordDose": "asi-kaydet",
  "hint.catchUp": "telafi",
  "hint.customVaccine": "ozel-asi",
  "hint.report": "rapor",
  "hint.growthGender": "buyume",
  "hint.afterVaccine": "asi-sonrasi",
  "hint.photoAlbum": "fotograf",
  "hint.familyPairing": "aile-eslesme",
  "hint.syncFirstFile": "aile-gonder-ac",
  "hint.syncSendBack": "aile-gonder-ac",
  "hint.backupReminder": "yedek",
  "hint.notifBattery": "sorun-bildirim",
  "hint.voice": "kisayollar",
  "hint.voiceAndroid": "kisayollar",
};

export interface SectionGroup {
  id: SectionId;
  title: string;
  topics: { id: TopicId; topic: Topic }[];
}

/** Bölümlere göre gruplanmış konular (boş bölümler atlanır). */
export function groupTopics(pack: Pack, ids: readonly TopicId[] = TOPIC_IDS): SectionGroup[] {
  return SECTION_ORDER.map((id) => ({
    id,
    title: pack.sections[id],
    topics: ids.filter((t) => TOPIC_SECTION[t] === id).map((t) => ({ id: t, topic: pack.topics[t] })),
  })).filter((g) => g.topics.length > 0);
}
