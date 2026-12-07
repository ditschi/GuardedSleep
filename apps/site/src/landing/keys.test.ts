import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { landingKeys } from "./translate";

const en = readFileSync(new URL("./en.html", import.meta.url), "utf8");
const table = (lang: string): Record<string, string> =>
  JSON.parse(readFileSync(new URL(`./${lang}.json`, import.meta.url), "utf8"));

// Tokens that read the same in every language: symbols, numerals, placeholders, brand and licence
// names, repository and spec slugs. Everything else must be translated.
const UNTRANSLATED = new Set([
  ".",
  "·",
  "~",
  "?",
  "6",
  "8",
  "9",
  "01",
  "02",
  "03",
  "9:10",
  "&times;",
  "&#10003;",
  "{{QR}}",
  "{{FINGERPRINT}}",
  "{{REPO_URL}}",
  "GuardedSleep",
  "AGPL-3.0-or-later",
  "AGPL-3.0-or-later{{EXT}}",
  "main",
  "org.guardedsleep.app.dev",
  "apps/android",
  "pairing",
  "link-supervision",
  "i18n",
  "alerts",
  "audio-monitoring · parent-alerts",
  "signaling-relay",
  "web-client",
  "add-offline-lan",
]);

const expected = landingKeys(en).filter((key) => !UNTRANSLATED.has(key));

describe.each(["de", "fr", "es"])("landing translation %s", (lang) => {
  const entries = table(lang);

  it("translates every text node and attribute of en.html", () => {
    expect(expected.filter((key) => !(key in entries))).toEqual([]);
  });

  it("holds no stale key", () => {
    const known = new Set(landingKeys(en));
    expect(Object.keys(entries).filter((key) => !known.has(key))).toEqual([]);
  });

  it("keeps the placeholders of the English text", () => {
    const tokens = (text: string): string[] => text.match(/\{\{\w+\}\}/g) ?? [];
    const broken = Object.entries(entries).filter(
      ([key, value]) => tokens(key).join() !== tokens(value).join(),
    );
    expect(broken.map(([key]) => key)).toEqual([]);
  });
});
