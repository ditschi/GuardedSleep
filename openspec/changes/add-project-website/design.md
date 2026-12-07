# Design

## Context

See proposal.md (Why) for the motivation and specs/project-website for the requirements.

- **Pages today:** `android-native.yml` owns the whole GitHub Pages site. Its `dev-repo` job runs `scripts/dev-fdroid-repo.sh`, which writes a site root with the repository at `site/fdroid/dev/repo`, and uploads that root with `actions/upload-pages-artifact`. The `dev-pages` job then deploys it with `actions/deploy-pages` (environment `github-pages`, concurrency group `pages`), on `main` only and after the emulator gate. Every deploy replaces the whole site.
- **Live-index dependency:** `dev-fdroid-repo.sh` fetches the previous index and the two older APKs from the live Pages URL and verifies them against the pinned fingerprint. The live site must therefore keep serving `/fdroid/dev/repo`, whatever else is deployed.
- **Mockup:** version 5 (owner's choice, 2026-12-06) is plain HTML/CSS with self-hosted fonts (C059, Fira), an animated connection diagram with a static reduced-motion fallback, an inline QR code, and a Python script that renders four repository documents. It lives outside the repository (`GuardedSleep-site-mockups/v5-best-of/`, with `RECIPE.md` listing every decision). It is the visual and content reference, not code to copy unchanged.
- **Tooling:** pnpm 11 workspace (`apps/*`, `packages/*`) with Node from mise, a Playwright setup in `apps/e2e`, and a 12 h/month maintenance ceiling. Every CI job needs a `docs/ci-gates.md` row.

## Goals / Non-Goals

**Goals:**

- Build the v5 site as a maintainable static site, with docs search and four languages.
- Make a site-only change deploy in minutes, without the Android pipeline.
- Never ship a Pages deploy without the dev F-Droid repository.
- Prove the confirmed site rules with Playwright and unit tests, using the same `spec:` markers as the rest of the repository.

**Non-Goals:**

- Pixel parity between the mockup's docs/FAQ pages and the Starlight pages. The landing page follows the mockup closely; the docs pages take the brand tokens on Starlight's layout.
- Any server-side behaviour. GitHub Pages serves static files only.
- Sharing UI components with `apps/web`. The two have different jobs and release cycles.

## Decisions

### D1. Static site generator

- **Astro + Starlight** (`apps/site`)
  - Pros: Starlight brings docs navigation, Pagefind search (static and local, with no third-party request), i18n routing with fallback to English, and accessible defaults. Astro pages hold the custom v5 landing page, and an Astro content loader can read the repository documents in place. The output is static HTML with no client framework, and the toolchain stays Node/pnpm, which the repository already runs.
  - Cons: two new build-time dependencies with a fast release cadence (Renovate handles them). The Starlight layout constrains the docs pages.
  - Recommendation: **yes**.
- **Zola** (one Rust binary via mise)
  - Pros: no npm dependencies, fast, built-in i18n and search index.
  - Cons: no docs theme as complete as Starlight; search, the docs sidebar and the language fallback would all be hand-built. Its Tera templates are a third template language in the repository. Rendering the repository files in place needs symlinks or a copy step.
  - Recommendation: no.

### D2. Who deploys GitHub Pages

- **A: Assemble the site inside `android-native` (`dev-repo` builds the site too)**
  - Pros: no new workflow; the single-owner rule stays as it is.
  - Cons: a site-only change redeploys only when the Android pipeline runs on `main` (path filters, roughly 20–40 min including the gate). A site build failure would block the dev APK pipeline. It mixes two unrelated concerns in one job that holds the repository signing key.
  - Recommendation: no.
- **B: A separate site workflow that mirrors the live `/fdroid/dev/repo` into each site deploy**
  - Pros: site deploys are fast and independent.
  - Cons: two workflows deploy Pages, and each must rebuild the other's part. When `android-native` deploys, the site must also be rebuilt there, so A's coupling comes back. Mirroring the live index on every site deploy duplicates the verification logic of `dev-fdroid-repo.sh`.
  - Recommendation: no.
- **C: One `pages` workflow owns the deploy; `android-native` only uploads the repository as an artifact**
  - The `dev-repo` job uploads `site/fdroid` as an ordinary artifact named `dev-fdroid-repo` instead of a Pages artifact. The `dev-pages` job is removed.
  - `pages.yml` runs on three triggers: a push to `main` touching the site inputs (`apps/site/**`, the four rendered documents, the workflow itself); `workflow_run` of `android-native` completed successfully on `main` from a `push` or `workflow_dispatch` event; and `workflow_dispatch`.
  - It builds the site, downloads the newest unexpired `dev-fdroid-repo` artifact from a `main` run (REST `actions/artifacts?name=dev-fdroid-repo`, `actions: read`), and merges the two trees with `scripts/lib/pages-assemble.mjs`. That script refuses an output without `fdroid/dev/repo/index-v1.jar`, and refuses when the site would overwrite a path under `fdroid/`. It then uploads and deploys (concurrency group `pages`, no cancel-in-progress).
  - Pros: one deploy owner again, so the rule "every deploy carries both" lives in one place and one script that can be tested. Site changes deploy in minutes. `android-native` loses its Pages permissions.
  - Cons: the deploy depends on artifact retention (90 days by default). A month with no `main` run of `android-native` would block site deploys until someone re-runs it. A `workflow_run` trigger runs with default-branch privileges, so it must only take artifacts from `main` push or dispatch runs of this repository, never from fork pull requests.
  - Recommendation: **yes**. The retention risk has a one-line runbook (dispatch `android-native`). The artifact filter (head branch `main`, event `push`/`workflow_dispatch`, same repository) is checked in the script and tested.

### D3. Rendering repository documents

An Astro content loader reads `README.md`, `docs/concept/why-guardedsleep.md`, `docs/concept/vision.md` and `docs/concept/personas.md` directly from the repository root at build time and feeds them into the Starlight docs collection under `idea/`. If a listed file is missing, the build fails with its path. Two remark plugins live in `apps/site/src/remark/` with Vitest tests:

- **strip-status:** removes a blockquote whose first line starts with `STATUS:`, and turns inline `` `STATUS: **X**` `` into the plain lower-case word. This ports the regex behaviour of the mockup's `render-docs.py` to the Markdown tree, so it can't eat neighbouring blockquotes.
- **rewrite-links:** points relative links between the four documents to their subpages, points other relative links to `https://github.com/ditschi/GuardedSleep/blob/main/…` (or `tree/` for directories), and marks outbound links as external.

The first heading becomes the page title and is removed from the body, as in the mockup.

- Discarded: copying the documents into `apps/site` with a sync script. Copies drift, and the owner asked for the content to be rendered automatically.

### D4. Languages and where site copy lives

The landing page, docs hub and FAQ exist as `en`, `de`, `fr` and `es` content in `apps/site/src/content/` and `apps/site/src/i18n/`. English sits at the root, the others under `/de/`, `/fr/` and `/es/` (Starlight's locale routing). The rendered repository documents exist only in English, and Starlight's fallback serves them on the other locales with a translated "only in English" note.

The site's copy does **not** go into `locales/*.json`. ADR-021's single-catalogue rule exists so that app UI strings, and especially critical alarm keys, cannot drift or mix languages. Website prose is long-form marketing and docs text with its own review cycle. Putting it into the app catalogue would grow the generated Android resources and mix the two lifecycles. `apps/site` is therefore outside the UI-literal lint, and AGENTS.md section 5.2a says so in one line.

- Discarded: site strings in `locales/*.json`. This would add hundreds of prose keys to the app catalogue that no app screen uses, and it would gain nothing for safety.
- Discarded: English-only at launch. The owner asked for en, de, fr and es (2026-12-06).

### D5. Download and F-Droid data in one file

`apps/site/src/data/downloads.ts` holds the APK URL, the repository URL, the fingerprint and the derived `fdroidrepos://` link. Every component reads from it. The QR code is generated at build time from that link as inline SVG, using a small QR library (a build-time dependency only). The generated SVG is not committed (AGENTS.md section 5.2). A Playwright test decodes the rendered QR and compares it with the link, which replaces the mockup's one-time manual scan. add-android-release task 1.8 then edits this one file.

- Discarded: committing a `qrencode` SVG. It is a generated artifact and could silently diverge from the link.

### D6. No third-party requests, and the host

Fonts (C059 and Fira from the mockup, whose licences are checked in the tasks), scripts, search index and images are served from the site's own origin. Astro's image and font pipelines are configured to fetch nothing remote. A Playwright test records every request on the main pages and fails on any other origin or any cookie.

GitHub, as the Pages host, sees visitor IP addresses. That is outside the project's control, and the site's privacy section says so plainly with a link to GitHub's privacy statement. It does not claim "nobody sees anything".

### D7. The LAN copy assumption

The owner set the premise on 2026-12-06: offline LAN is built when the site ships. The copy therefore describes the same-Wi-Fi mode as working. The mockup marked those spots with `data-lan-copy`, and the site keeps the marker. A check in `pages-assemble.mjs` (unit-tested) makes the `main` deploy carry the dev F-Droid repository alone (no site file, a warning in the log; owner, 2026-12-07) while `openspec/changes/add-offline-lan/` still exists and a built page carries `data-lan-copy`. Pull request builds only warn, so site work can proceed before LAN lands.

### D8. Tests and CI

- Unit tests: Vitest for the remark plugins (`apps/site/src/**/*.test.ts`, added to the test paths in `openspec/config.yaml`), and `node --test` for `scripts/lib/pages-assemble.test.mjs`.
- Browser tests: a `site` project in `apps/e2e` Playwright runs against `astro preview` with base `/GuardedSleep/`. It covers downloads, the F-Droid section and QR, no third-party requests, the languages, layout at 390 and 1440 px, reduced motion, axe, and the copy rules.
- `just build-site`, `just dev-site`; the site tests are part of `just test` (Vitest) and `just e2e` (Playwright). `.github/path-filters.yml` gets a `site` area.
- CI: `pages.yml` job `site` (pull requests and `main`: build, unit tests, Playwright site project) and job `deploy` (`main`, `workflow_run`, dispatch; `pages: write`, `id-token: write`, `actions: read` on that job only). Two `docs/ci-gates.md` rows; the `android-native / dev-pages` row is removed, and the `dev-repo` row now says "uploads the `dev-fdroid-repo` artifact".

### D9. Layer and guardrail effect

`apps/site` sits outside the app layer stack. It imports nothing from the core, the bindings or `apps/web`, and nothing imports it. Privacy guardrails (AGENTS.md section 7): the media and alert path is untouched. The site adds no telemetry, sets no cookies and makes no third-party requests. Guardrail 9 (supply chain) applies: the new npm dependencies go through the pnpm build allow-list, `minimumReleaseAge` and `pnpm audit`, and the new workflow uses SHA-pinned actions with `permissions: {}` at the top.

## Discarded alternatives

- **D1:** Zola (reasons above). VitePress: docs-first, but its i18n fallback and custom landing page are weaker than Astro's, and it pulls in Vue only for this site. Plain HTML from the mockup plus `render-docs.py`: no search, four hand-synced language copies, and a Python step in a Node pipeline.
- **D2:** A (site inside `android-native`), B (two deploying workflows). A third variant, a site workflow that mirrors the live repository on each deploy, is B under another name.
- **D3:** a copy-and-sync step for the repository documents.
- **D4:** site copy in `locales/*.json`; English-only launch.
- **D5:** a committed QR SVG.
- **D7:** failing the `main` deploy while the LAN copy is unbuilt. It also blocked the dev F-Droid repository updates for testers (owner, 2026-12-07).
- **Custom domain:** declined by the owner (2026-12-06). It would also move the F-Droid repository URL that testers have already added.

## Risks / Trade-offs

- [Artifact retention expires and site deploys fail] → The deploy fails before uploading, the live site stays, and the ci-gates runbook says: dispatch `android-native` on `main`.
- [`workflow_run` takes a tampered artifact] → Only artifacts from runs on `main` of this repository, from `push`/`workflow_dispatch` events, are accepted. This is tested in `pages-assemble.test.mjs`.
- [A site path collides with `/fdroid/`] → The assembly refuses any site file under `fdroid/`.
- [Translations go stale against English] → A copy change updates all four languages in the same PR (AI-translated, marked as such). There is no extra tooling; a stale translation is wrong copy, not a safety issue.
- [Two new fast-moving dependencies] → Renovate's weekly group with a 3-day minimum age; the site is static output, so a broken update fails the `site` job before it deploys.
- [Maintenance budget] → Two CI jobs, no server. The main recurring cost is translation upkeep on copy changes.

## Migration Plan

1. One pull request adds `apps/site`, `pages.yml`, the assembly script and the tests, and changes `android-native.yml` (`dev-repo` uploads `dev-fdroid-repo`, `dev-pages` removed). The ci-gates rows change in the same PR.
2. After the merge, the `android-native` run on `main` (the workflow file changed, so it runs) uploads the first `dev-fdroid-repo` artifact. Its `workflow_run` triggers `pages`, which deploys the site plus the repository. If that run was skipped, dispatch `android-native` once.
3. Check: `/GuardedSleep/` serves the site, and `/GuardedSleep/fdroid/dev/repo/index-v1.jar` verifies with the pinned fingerprint. A tester's Neo Store refresh shows no change.
4. Rollback: revert the PR. `dev-pages` returns, and the next `android-native` run redeploys the repository-only site.
