// Site chrome strings. The site's copy lives here and in apps/site/src, not in locales/*.json:
// the app catalogue is for the app, and the UI-literal lint does not scan apps/site (design D4).

export const LANGS = ["en", "de", "fr", "es"] as const;
export type Lang = (typeof LANGS)[number];

export const LANG_NAMES: Record<Lang, string> = {
  en: "English",
  de: "Deutsch",
  fr: "Français",
  es: "Español",
};

export const GITHUB_URL = "https://github.com/ditschi/GuardedSleep";

import { TRANSLATED_UI } from "./translations";

export interface Ui {
  skip: string;
  alphaTitle: string;
  alphaText: string;
  alphaLink: string;
  home: string;
  navPrimary: string;
  navDocs: string;
  navFaq: string;
  navGet: string;
  navMenu: string;
  navLanguage: string;
  navGithub: string;
  external: string;
  footerMachine: string;
  footerLegal: string;
}

export const UI: Record<Lang, Ui> = {
  en: {
    skip: "Skip to content",
    alphaTitle: "Early alpha. Not ready to monitor a child.",
    alphaText: "Please do not rely on it yet.",
    alphaLink: "See exactly what exists",
    home: "GuardedSleep, home",
    navPrimary: "Primary",
    navDocs: "Docs",
    navFaq: "FAQ",
    navGet: "Get it",
    navMenu: "MENU",
    navLanguage: "Language",
    navGithub: "GuardedSleep on GitHub",
    external: "(external link)",
    footerMachine: "",
    footerLegal:
      "Please do not rely on GuardedSleep to watch over a child. This page sets no cookies and loads nothing from anywhere else: no third-party fonts, no analytics, no trackers.",
  },
  ...TRANSLATED_UI,
};

const BASE = import.meta.env.BASE_URL.replace(/\/$/, "");

/** Language of a site path such as /GuardedSleep/de/faq/. */
export function langOf(pathname: string): Lang {
  const rest = pathname.startsWith(BASE) ? pathname.slice(BASE.length) : pathname;
  const first = rest.split("/").filter(Boolean)[0];
  return (LANGS as readonly string[]).includes(first ?? "") && first !== "en"
    ? (first as Lang)
    : "en";
}

/** Path of the same page in another language (the part after the language prefix is kept). */
export function pathIn(lang: Lang, pathname: string): string {
  const rest = pathname.startsWith(BASE) ? pathname.slice(BASE.length) : pathname;
  const current = langOf(pathname);
  const tail = current === "en" ? rest : rest.replace(new RegExp(`^/${current}`), "");
  const prefix = lang === "en" ? "" : `/${lang}`;
  const joined = `${prefix}${tail || "/"}`;
  return `${BASE}${joined === "" ? "/" : joined}`;
}

/** Site-absolute path in a language, e.g. href("de", "/faq/"). */
export function href(lang: Lang, path: string): string {
  return `${BASE}${lang === "en" ? "" : `/${lang}`}${path}`;
}
