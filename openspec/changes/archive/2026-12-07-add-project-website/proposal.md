# Proposal

## Why

GuardedSleep has no public face. A visitor today finds only a GitHub README. Testers have to piece the dev APK and the dev F-Droid repository together from issue threads. The owner chose mockup version 5 (2026-12-06) as the project website: a pitch landing page, docs and an FAQ. This change builds that site for real on GitHub Pages, so alpha testers and curious parents have one honest place to start.

This change touches **architecture**: it adds a new module (`apps/site`), and it moves ownership of the GitHub Pages deploy. Today the `android-native` workflow owns the whole Pages site. After this change, one Pages workflow assembles the site and the dev F-Droid repository into a single deploy. The Critical Reviewer role therefore applies (AGENTS.md section 6).

**Tier:** T0 (alpha). Owner assumption (2026-12-06): offline LAN (`add-offline-lan`) is built by the time the site ships. The site therefore describes local Wi-Fi as working, not as planned.

## What Changes

- New static site in `apps/site`, built with **Astro + Starlight** and served at `https://ditschi.github.io/GuardedSleep/`. It has the v5 landing page (hero, connection diagram, how it works, evening and loud-room examples, alarm escalation, comparison, privacy, "What exists / what does not", "Try it today"), plus docs and an FAQ.
- **Try it today:** a direct download button for the dev APK, and an expandable F-Droid section with the repository URL, fingerprint, an `fdroidrepos://` link, a QR code and a short description. The wording says to install on **two devices**.
- **Rendered repository docs:** "Understand the idea" renders `README.md`, `docs/concept/why-guardedsleep.md`, `docs/concept/vision.md` and `docs/concept/personas.md` as site subpages at build time, with the internal STATUS tags hidden. "For the technically curious" keeps its GitHub links.
- **GitHub icon** at the far right of the top navigation on every page.
- **Languages:** English, German, French and Spanish, with a language switcher. Rendered repository docs stay English and say so on non-English pages.
- **No external requests:** no analytics, no cookies, no third-party fonts or CDNs. Fonts and scripts are self-hosted.
- **Download links in one place:** every APK, F-Droid and QR target comes from one data file. Switching to the release channel later (add-android-release task 1.8) is then a one-file change.
- **One Pages deploy owner:** a new `pages` workflow builds the site and adds the dev F-Droid repository from the latest successful `android-native` run. Each deploy therefore carries both. `android-native` stops deploying Pages itself. A site-only push no longer needs the Android pipeline.
- **CI:** the site build and its browser checks (links, axe, no external requests, no horizontal scroll at 390 px) run on pull requests that touch the site or the rendered docs. Each new job gets a row in `docs/ci-gates.md`.

## Capabilities

### New Capabilities

- `project-website`: the public project website. It covers the pages and sections, the download and F-Droid onboarding, rendered repository docs, languages, the privacy rules for the site itself (no external requests), and the GitHub Pages assembly together with the dev F-Droid repository.

### Modified Capabilities

None. The dev F-Droid repository requirements live in the active change `add-dev-fdroid-repo`. This change keeps its URL and contents unchanged and only moves the deploy step.

## Persona impact

- **Persona B (everyday parents)** is the main audience. The evening example (cooking, TV in another room, toilet or basement out of reach) and the two-device install path speak to them.
- **Persona A (event parents)** gets the explicit party example: the parent device screen as a visual signal on a loud dance floor.
- **Persona C (hardware recyclers)** gets the "two devices, an old one is fine" framing and the F-Droid path, which fits de-Googled devices.
- **Trade-off:** none in the app. The cost lands on the maintainer: a fourth deliverable (after Android, web and server) under the 12 h/month tooling budget, plus three translated languages that need to stay in sync.

## Out of scope

- A custom domain (owner, 2026-12-06: stay on `ditschi.github.io/GuardedSleep`).
- Analytics, telemetry, newsletter, comments, a contact form, any third-party embed.
- Hosting the web client on Pages. The site links to it; it does not serve it.
- Release-channel links (Play, release APK, IzzyOnDroid): they follow in add-android-release task 1.8. Until then the site shows the dev build and marks the release channels as coming.
- More than four languages (adding more later is content work, not a policy change), a blog, versioned docs.
- iOS and video: these are not built and not promised. The site frames GuardedSleep as audio only, so the parent stays present; it does not advertise their absence.

## Impact

- **New:** `apps/site/` (Astro + Starlight, pnpm workspace package `@guardedsleep/site`), `.github/workflows/pages.yml`, `just build-site` / `just dev-site`, and site Playwright specs in `apps/e2e/tests`.
- **Changed:** `.github/workflows/android-native.yml` (the `dev-pages` deploy job is removed; `dev-repo` keeps uploading its repository as an ordinary artifact), `docs/ci-gates.md` (the dev-pages row is replaced, new pages rows are added), `.github/path-filters.yml`, `openspec/config.yaml` (site tests added to the test paths), AGENTS.md section 3, section 4 and section 8 (Pages owner).
- **Dependencies:** `astro` and `@astrojs/starlight` (Pagefind ships with Starlight), plus a QR generator used at build time only. These are build-time only; nothing reaches the app or the core.
- **Carried over:** add-android-release task 1.8 (switch the download links at the first release) now points at this site's link data file.
