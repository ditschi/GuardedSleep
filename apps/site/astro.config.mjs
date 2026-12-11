import starlight from "@astrojs/starlight";
import { defineConfig } from "astro/config";
import { SIDEBAR_LABELS as L } from "./src/i18n/translations.ts";

// The site lives at https://ditschi.github.io/GuardedSleep/ (no custom domain, design D1).
// Astro `site` and `base`: https://docs.astro.build/en/reference/configuration-reference/#base
export default defineConfig({
  site: "https://ditschi.github.io",
  base: "/GuardedSleep",
  trailingSlash: "always",
  // No remote images or fonts at build time: the site makes no third-party request (design D6).
  // https://docs.astro.build/en/reference/configuration-reference/#imageservice
  image: { remotePatterns: [] },
  integrations: [
    starlight({
      title: "GuardedSleep",
      description: "A privacy-first baby monitor. Audio only, fully local-capable, open source.",
      favicon: "/favicon.svg",
      // Starlight settings: https://starlight.astro.build/reference/configuration/
      defaultLocale: "root",
      locales: {
        root: { label: "English", lang: "en" },
        de: { label: "Deutsch", lang: "de" },
        fr: { label: "Francais", lang: "fr" },
        es: { label: "Espanol", lang: "es" },
      },
      customCss: [
        "./src/styles/fonts.css",
        "./src/styles/tokens.css",
        "./src/styles/chrome.css",
        "./src/styles/starlight.css",
      ],
      // Search is Pagefind, built into Starlight and served from the same origin.
      pagefind: true,
      credits: false,
      components: {
        Header: "./src/components/starlight/Header.astro",
        Banner: "./src/components/starlight/Banner.astro",
        Footer: "./src/components/starlight/Footer.astro",
      },
      sidebar: [
        {
          slug: "docs",
          translations: L.docs,
        },
        {
          slug: "docs/install",
          translations: L.install,
        },
        {
          slug: "faq",
          translations: L.faq,
        },
        // English only: the public URL for the store's privacy policy field (add-android-release 8.4).
        { slug: "privacy" },
        {
          label: "Understand the idea",
          translations: L.idea,
          items: [
            { slug: "idea/readme" },
            { slug: "idea/why-guardedsleep" },
            { slug: "idea/vision" },
            { slug: "idea/personas" },
          ],
        },
      ],
    }),
  ],
});
