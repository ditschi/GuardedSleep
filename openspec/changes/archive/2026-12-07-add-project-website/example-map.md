# Example map

Source: the owner's choice of mockup v5 and the feedback round on 2026-12-06 (mockup recipe: `GuardedSleep-site-mockups/v5-best-of/RECIPE.md`, outside the repository). Every example is owner-confirmed: the decisions of 2026-12-06, and the planner's proposals, which the owner confirmed in full on 2026-12-06.

## Rule: The site lives at the project's GitHub Pages address, in one deploy with the dev F-Droid repository.

### Examples

- confirmed: The landing page is `https://ditschi.github.io/GuardedSleep/`. There is no custom domain (owner, 2026-12-06).
- confirmed: After a site deploy, `https://ditschi.github.io/GuardedSleep/fdroid/dev/repo/index-v1.jar` still serves the same signed index as before. Testers who added the dev repo notice nothing.
- confirmed: A push to `main` that changes only `apps/site/src/content/docs/en/faq.mdx` redeploys the site within one workflow run, without running the Android build or the emulator gate. The F-Droid repository in that deploy is the one from the latest successful `android-native` run on `main`.
- confirmed: A new dev build passes the gate on `main`. The next deploy carries the new F-Droid index and the current site, and the site is not replaced by the repository alone.
- confirmed (failure): No successful `android-native` artifact is available (for example, it expired after 90 days). The pages workflow fails with a message naming the missing artifact, and the live site stays as it was. Nothing is deployed without `/fdroid/dev/repo`.

### Questions

- [x] Custom domain or GitHub Pages address? GitHub Pages address (owner, 2026-12-06).

### Seam

`scripts/lib/*.test.mjs` (the assembly script that merges the site build and the repository artifact, and refuses to emit a tree without `fdroid/dev/repo/index-v1.jar`).

## Rule: "Try it today" gets a tester from the page to an installed dev build in one step, on two devices.

### Examples

- confirmed: The hero button and the "Try it today" section link directly to `https://github.com/ditschi/GuardedSleep/releases/download/android-dev/guardedsleep-dev.apk`.
- confirmed: Below the button, a collapsed "Add the F-Droid repository" section opens and shows: the repository URL `https://ditschi.github.io/GuardedSleep/fdroid/dev/repo`, the fingerprint `B923BF7A8ABEFF37A1A797BE22ECD38124FC511F1026CF869BA38D64072720AE`, a tappable `fdroidrepos://ditschi.github.io/GuardedSleep/fdroid/dev/repo?fingerprint=B923…20AE` link, a QR code of that link, and a short description of what the repository is.
- confirmed: The copy says "install on two devices": one becomes the baby device and one the parent device. It never says "install twice".
- confirmed: The QR code is generated at build time from the same link string. A test decodes the rendered QR and compares it with the `fdroidrepos://` link byte for byte.
- confirmed: The caption next to the download says it is an unreviewed test build from `main`, arm64 only, with its own app id next to a later release.

### Questions

- [x] Direct APK link or store page? Both: the direct APK and an expandable F-Droid section with QR (owner, 2026-12-06).

### Seam

Playwright (`apps/e2e/tests`) against the built site.

## Rule: Every download target comes from one data file, so that the first release switches them in one place.

### Examples

- confirmed: Once the first release APK ships, the "Try it" download, the F-Droid/IzzyOnDroid steps with their QR code, and every docs link that names the dev build point at the release channel. The dev build stays only as a marked tester option (owner, 2026-12-06; add-android-release task 1.8).
- confirmed: Changing the APK URL in `apps/site/src/data/downloads.ts` changes the hero button, the "Try it today" button and the docs install page together. A test fails if any page contains `releases/download/android-dev` without reading it from that file.

### Seam

Playwright (`apps/e2e/tests`): it scans every built page for download URLs that differ from the data file.

## Rule: "Understand the idea" shows the repository's own documents as site pages, without the internal STATUS tags.

### Examples

- confirmed: `README.md`, `docs/concept/why-guardedsleep.md`, `docs/concept/vision.md` and `docs/concept/personas.md` render as site subpages at build time. The site carries no copies, so an edit to `vision.md` shows up on the next deploy.
- confirmed: A blockquote line `> STATUS: DECIDED -- …` and the lines of that blockquote do not appear on the page. An inline `` `STATUS: **IDEA**` `` reads as the plain word "idea" (owner, 2026-12-06).
- confirmed: "For the technically curious" keeps plain links to GitHub, marked as external links.
- confirmed: A relative link inside a rendered document to another rendered document (for example, `vision.md` → `personas.md`) points to the site subpage. A link to any other repository file points to GitHub `blob/main/…`.
- confirmed (failure): A rendered document is renamed or deleted in the repository. The site build fails with the missing path; it does not publish an empty page.

### Seam

Vitest unit tests of the remark plugin (`apps/site/src/**/*.test.ts`, added to the test paths). Playwright checks one rendered page.

## Rule: The site makes no request to anyone but itself.

### Examples

- confirmed: No analytics, no cookies, no third-party fonts or CDNs. Fonts, scripts and the QR code are served from `ditschi.github.io/GuardedSleep/` (mockup rules, kept by the owner's choice of v5).
- confirmed: Loading the landing page, the docs hub, the FAQ, one rendered document and the search page in Playwright records zero requests to another origin and `document.cookie === ""`.
- confirmed (failure): A content change embeds `<img src="https://img.shields.io/…">`. The site check fails and names the page and the URL.

### Seam

Playwright (`apps/e2e/tests`) with request interception.

## Rule: The site is available in English, German, French and Spanish.

### Examples

- confirmed: The landing page, the docs hub and the FAQ exist in en, de, fr and es (owner, 2026-12-06).
- confirmed: English is the default at `/GuardedSleep/`; the other languages live at `/GuardedSleep/de/`, `/fr/` and `/es/`. A switcher in the top bar keeps the visitor on the same page.
- confirmed: A rendered repository document opened in German shows the English text with one German line saying the document is only available in English.
- confirmed: Non-English pages are AI-translated and say so in the footer ("machine-translated"), like the app locales (ADR-021).
- confirmed (failure): A German page is missing. The visitor sees the English page with the "only available in English" note, not a 404.

### Questions

- [x] Which languages at launch? en, de, fr, es (owner, 2026-12-06).

### Seam

Playwright (`apps/e2e/tests`).

## Rule: The site tells the truth about what is built.

### Examples

- confirmed: A slim alpha bar sits at the top of every page.
- confirmed: The "What exists / What does not" ledger sits far down, just before "Try it today", not near the top (owner, 2026-12-06).
- confirmed: Local Wi-Fi without internet is described as working. Owner assumption (2026-12-06): `add-offline-lan` is built before the site ships.
- confirmed: The site does not say "no video" loudly. Where video comes up, it is framed as audio only, so the parent can stay present. The FAQ "Can I use video?" explains why there is no permanent livestream and what constant moving pictures do socially (owner, 2026-12-06).
- confirmed: The party example describes only what exists: vibration, screen on, level meter, the alarm colours. A lit table mode is not claimed.
- confirmed (failure): The site is about to deploy while `add-offline-lan` is still an active change. The pages workflow on `main` does not fail: it deploys only the dev F-Droid repository, publishes no site file and logs "local Wi-Fi copy needs add-offline-lan archived". The site never claims an unbuilt feature, and testers still get dev builds (owner, 2026-12-07).

### Seam

`scripts/lib/*.test.mjs` (a check that the `add-offline-lan` change directory has moved to the archive whenever the site contains LAN copy marked `data-lan-copy`).

## Rule: Examples on the site show only situations in which the parent can still act.

### Examples

- confirmed: The evening timeline is: cooking, TV in another room, toilet or basement without reception (lost-link warning after about 20 s, vibration and full-screen alert after about a minute), back in reach. There is no car or tunnel (owner, 2026-12-06).
- confirmed: There is an explicit party example: the parent device screen works as a visual signal on a loud dance floor (owner, 2026-12-06).
- confirmed: The copy says "baby device" and "parent device", never "phone".

### Seam

Playwright (`apps/e2e/tests`): a copy check for the forbidden words "phone", "install twice", "tunnel" on site pages (en only). Content review covers the rest.

## Rule: The site works for everyone and on every screen.

### Examples

- confirmed: There is a GitHub icon at the far right of the top navigation, on every page and in the mobile header.
- confirmed: At 390 px and 1440 px no page scrolls horizontally.
- confirmed: With `prefers-reduced-motion: reduce` the connection diagram is static. All content is readable without JavaScript.
- confirmed: axe reports no serious or critical violation on the landing page, docs hub, FAQ and one rendered document.

### Seam

Playwright (`apps/e2e/tests`) with axe.
