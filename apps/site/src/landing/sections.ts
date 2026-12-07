import type { Lang } from "../i18n/ui";
import { TRANSLATED_SECTIONS } from "../i18n/translations";

// Landing anchors in nav order. Ids are the same in every language (spec: same section ids).
const IDS = ["how", "evening", "alarm", "status", "compare", "privacy"] as const;

const LABELS: Record<Lang, Record<(typeof IDS)[number], string>> = {
  en: {
    how: "How it works",
    evening: "The evening",
    alarm: "Alarm",
    status: "Status",
    compare: "Compare",
    privacy: "Privacy",
  },
  ...TRANSLATED_SECTIONS,
};

export function sectionLinks(lang: Lang): [string, string][] {
  return IDS.map((id) => [id, LABELS[lang][id]]);
}
