# Tasks

Briefs for the `implementer` sub-agent. Layer rule for every slice: `apps/site` imports nothing from `crates/`, `packages/core-wasm` or `apps/web`, and nothing imports it (design D9). Visual and content reference: mockup v5 (`../GuardedSleep-site-mockups/v5-best-of/`, decisions in its `RECIPE.md`). Scenario markers are `spec: project-website/<slug>`, where the slug is the scenario title in kebab-case. Precondition (owner, 2026-12-06): `add-offline-lan` is built before the site deploys (design D7). Status 2026-12-06: it is not built yet (draft PR #176), so the deploy guard in slice 8 stays active until it is archived.

## 1. Setup

- [x] 1.1 Scaffold `apps/site` as the pnpm workspace package `@guardedsleep/site`, using Astro + Starlight added with `pnpm add` (no invented versions), with `site: https://ditschi.github.io` and `base: /GuardedSleep`, and the brand tokens from `docs/brand/palette.md`. Justify both dependencies in the PR description. Add any install script they need to `allowBuilds` in `pnpm-workspace.yaml`, with a doc-link comment. Verify: `pnpm --filter @guardedsleep/site build` writes `apps/site/dist/index.html`
- [x] 1.2 Add `just build-site` and `just dev-site` (through `scripts/lib/slot.sh medium` like the other build recipes), add a `site` area to `.github/path-filters.yml`, and add `apps/site/src/**/*.test.ts` to the test paths in `openspec/config.yaml`. Verify: `just build-site` succeeds, `node scripts/lib/affected.mjs --dry-run` maps an `apps/site` path to the site area, and `openspec validate --all --strict` passes
- [x] 1.3 Add a Playwright project `site` in `apps/e2e` that starts `astro preview` with a trap-free webServer entry (Playwright stops it). Verify: `just e2e` lists the `site` project and stops the preview server afterwards (`just reap` shows nothing)

## 2. Slice: Site address, alpha notice, GitHub icon

- [x] 2.1 Red: `apps/e2e/tests/site-shell.spec.ts` with the markers `visitor-opens-the-project-address`, `visitor-lands-on-a-rendered-document` and `visitor-on-a-narrow-screen`. It covers: `/GuardedSleep/` is the English landing page; the alpha notice is at the top of the landing page, the docs hub and the FAQ; at 1440 and 390 px the last top-navigation item links to `https://github.com/ditschi/GuardedSleep`. Run it and confirm it fails only because the pages and elements are missing
- [x] 2.2 Green: build the shared shell. A custom Astro landing layout and a Starlight override for the header (the GitHub icon in the social slot, last item, with an accessible name) and for the top banner (the alpha notice) on every page; empty landing, docs hub and FAQ pages. Verify: 2.1 passes
- [x] 2.3 Commit with the test green

## 3. Slice: Try it today (download, F-Droid, two devices, one data file)

- [x] 3.1 Red: `apps/e2e/tests/site-try-it.spec.ts` with the markers `tester-downloads-from-the-hero`, `tester-reads-the-download-caption`, `tester-opens-the-f-droid-section`, `qr-code-matches-the-repository-link`, `visitor-reads-the-install-steps`, `download-url-changed-in-one-place` and `first-release-published`. It covers: both download buttons point at the dev APK URL, and the caption says unreviewed test build from `main`, arm64 only, own app id; the collapsed F-Droid section, once opened, shows the URL, the fingerprint and the `fdroidrepos://` link, and its QR decodes to exactly that link (decode with a QR decoder added as an e2e dev dependency, justified in the PR); landing page, docs install page and FAQ say "two devices" and no page says "install twice"; a build with `GS_SITE_APK_URL=https://example.invalid/release.apk` uses that URL for every download target, and `releases/download/android-dev` appears only inside the element marked as the tester option. Confirm red
- [x] 3.2 Green: `apps/site/src/data/downloads.ts` (APK URL with the `GS_SITE_APK_URL` override, repository URL, fingerprint, derived link). Build the "Try it today" section and the hero button from it, with a build-time QR SVG rendered by a small QR library (`pnpm add`, justified). Add the two-device install steps on the landing page, the docs install page and the FAQ, with copy taken from v5. Verify: 3.1 passes
- [x] 3.3 Commit with the test green

## 4. Slice: Rendered repository documents

- [x] 4.1 Red: Vitest tests `apps/site/src/remark/strip-status.test.ts` (marker `status-blockquote-and-inline-tag`: the blockquote `> STATUS: DECIDED -- …` and its lines are gone, and `` `STATUS: **IDEA**` `` becomes "idea"; a neighbouring ordinary blockquote stays) and `rewrite-links.test.ts` (marker `link-between-rendered-documents`: links between the four documents go to `idea/<slug>/`, and other relative links go to `github.com/ditschi/GuardedSleep/blob/main/…` or `tree/`), plus `apps/site/src/content/repo-docs.test.ts` (marker `rendered-document-missing`: the loader throws an error naming a missing path). Add `apps/e2e/tests/site-docs.spec.ts` with the markers `vision-edited-in-the-repository` (the vision page shows a sentence read from `docs/concept/vision.md` at test time) and `developer-follows-a-technical-link` (links in "For the technically curious" go to GitHub and carry the external icon plus a screen-reader hint). Confirm red
- [x] 4.2 Green: a content loader reads `README.md`, `docs/concept/why-guardedsleep.md`, `docs/concept/vision.md` and `docs/concept/personas.md` from the repository root into the docs collection under `idea/`. It fails the build with the path of a missing file. Add the two remark plugins, the first-heading-as-title handling, and the docs hub sections "Understand the idea" (rendered subpages) and "For the technically curious" (GitHub links). Verify: 4.1 passes, and `just test` runs the Vitest files
- [x] 4.3 Commit with the test green

## 5. Slice: No third-party requests

- [x] 5.1 Red: `apps/e2e/tests/site-privacy.spec.ts` with the markers `visitor-loads-the-landing-page` (records every request while loading the landing page, docs hub, FAQ, one rendered document and the search page; fails on any origin other than the preview server or a non-empty `document.cookie`) and `third-party-embed-added` (the same request checker, run on a fixture page with an `img.shields.io` image, fails and names page and URL). Add `apps/e2e/tests/site-a11y.spec.ts` with the markers `narrow-and-wide-screens` (no horizontal scroll at 390 and 1440 px on every built page), `reduced-motion-requested` (the diagram does not animate), `javascript-disabled` (landing page, docs hub and FAQ text, including the F-Droid section, readable with JavaScript off) and `automated-accessibility-check` (axe, no serious or critical violation on the landing page, docs hub, FAQ and one rendered document). Confirm red where behaviour is missing
- [x] 5.2 Green: self-host the C059 and Fira woff2 files and record their licences (URW base35 and SIL OFL) in `NOTICE` or `apps/site/LICENSES.md`. Configure Astro to fetch no remote images or fonts, keep Pagefind local, and write the privacy section, which includes the plain line that GitHub hosts the site and sees IP addresses, with a link to GitHub's privacy statement. Verify: 5.1 passes
- [x] 5.3 Commit with the test green

## 6. Slice: Landing page content

- [x] 6.1 Red: `apps/e2e/tests/site-landing.spec.ts` with the markers:
  - `visitor-scrolls-the-landing-page`: the ledger is the section directly before "Try it today", after the pitch, examples, comparison and privacy sections.
  - `visitor-without-internet-at-home`: the connection copy names internet and the same Wi-Fi without internet as working; the elements carry `data-lan-copy`.
  - `visitor-asks-about-video`: the FAQ entry `#q-video` exists, and no ledger or feature list item says "no video".
  - `evening-example`: cooking, TV, toilet or basement, about 20 s, about a minute, back in reach; no "car" or "tunnel".
  - `parent-on-the-dance-floor`: vibration, screen, level meter and alarm colours are named; no lit table mode is claimed.
  - `visitor-reads-the-steps`: no English page uses "phone" for a device.

  Confirm red

- [x] 6.2 Green: build the remaining v5 landing sections in their v5 order with the owner-feedback copy from the mockup: hero, connection diagram (static fallback), how it works, problem, evening, loud room, alarm escalation, comparison, privacy, ledger, Try it today, "We are not there yet", closing links. Use the LAN copy in its "works" form. Also build the FAQ entries, including "Can I use video?". The connection diagram takes alarm colours from the safety palette only. Verify: 6.1 passes and the 5.1 layout checks still pass
- [x] 6.3 Commit with the test green

## 7. Slice: German, French and Spanish

- [x] 7.1 Red: `apps/e2e/tests/site-i18n.spec.ts` with the markers `german-visitor` (for `de`, `fr` and `es`, the landing page, docs hub and FAQ have that `lang`, the same section ids and translated headings), `visitor-switches-language` (`/GuardedSleep/faq/` → German → `/GuardedSleep/de/faq/`), `rendered-document-in-german` (English text plus the German "only in English" line), `translated-page-footer` (machine-translated note on de, fr and es pages) and `translation-missing` (a page without a German translation shows the English page with the note, status 200). Confirm red
- [x] 7.2 Green: configure the Starlight locales `en` (root), `de`, `fr` and `es`. Add AI-translated landing, docs hub and FAQ content and the UI strings, with a footer note saying the text is machine-translated, plus the "only in English" note for the rendered documents. Add one line to AGENTS.md section 5.2a: site copy lives in `apps/site`, not in `locales/*.json`, and the UI-literal lint does not scan `apps/site` (design D4). Verify: 7.1 passes, and `scripts/lint-ui-literals.sh` does not scan `apps/site`
- [x] 7.3 Commit with the test green

## 8. Slice: One Pages deploy with the dev F-Droid repository

- [x] 8.1 Red: `scripts/lib/pages-assemble.test.mjs` (node --test) with the markers:
  - `site-deploy-keeps-the-dev-repository`: merging a site tree with a `dev-fdroid-repo` tree keeps `fdroid/dev/repo/index-v1.jar` and the APKs byte-identical.
  - `new-dev-build-deploys-with-the-current-site`: merging a newer repository artifact keeps every site file.
  - `no-dev-repository-artifact-available`: artifact selection with an empty or expired list fails with a message naming `dev-fdroid-repo`, and no output tree is written.
  - `site-only-change-deploys-without-the-android-pipeline`: parses `.github/workflows/pages.yml` and checks that a push on `apps/site/**` triggers `deploy`, that `deploy` needs no Android job, and that it takes the artifact from the latest successful `android-native` run on `main`.
  - `deploy-before-offline-lan-is-built`: in deploy mode, pages with `data-lan-copy` while `openspec/changes/add-offline-lan/` exists fail with "local Wi-Fi copy needs add-offline-lan archived"; pull request mode only warns.

  Also checked (unmarked): the script refuses a site file under `fdroid/`, and an artifact whose run is not from `main` of this repository or whose event is not `push`/`workflow_dispatch`. Confirm red

- [x] 8.2 Green: `scripts/lib/pages-assemble.mjs`, plus `.github/workflows/pages.yml` with job `site` (pull requests and `main`: install, `just build-site`, Vitest, Playwright `site` project) and job `deploy` (main push on the site inputs, `workflow_run` of `android-native`, dispatch). The deploy job downloads the newest unexpired `dev-fdroid-repo` artifact from `main`, assembles, then runs `upload-pages-artifact` and `deploy-pages`, using the SHA pins from `android-native.yml`. Use `permissions: {}` at the top; `pages: write`, `id-token: write` and `actions: read` only on `deploy`; concurrency group `pages` without cancel. In `android-native.yml`, `dev-repo` uploads `site/fdroid` as the artifact `dev-fdroid-repo`, and `dev-pages` is removed. Verify: 8.1 passes, `just lint-workflows` passes, and an `actionlint` run is clean
- [x] 8.3 Update `docs/ci-gates.md`: remove the `android-native / dev-pages` row, change the `dev-repo` row to say it uploads the artifact, and add rows for `pages / site` and `pages / deploy` with runbooks ("no dev-fdroid-repo artifact": dispatch `android-native` on `main`; Pages disabled: the existing runbook text). Update AGENTS.md section 3 (`apps/site`), section 4 (`just build-site`, `just dev-site`) and section 8 (the `pages` workflow owns GitHub Pages and assembles the dev F-Droid repository into every deploy). Verify: `just lint-text` passes
- [x] 8.4 Commit with the test green

## 9. Hand-over

- [x] 9.1 Update add-android-release task 1.8 so it names `apps/site/src/data/downloads.ts` as the one place to switch the links, and the `first-release-published` test as the check. Add a link to the site at the top of `README.md`. Verify: `openspec validate --all --strict` passes
- [x] 9.2 Run the `refactor-scout` in diff mode against `origin/main`, hand the accepted findings to the `implementer` and re-run the affected checks. Verify: the scout report and the follow-up commits are listed in the PR description
- [x] 9.3 Closing checks: `just spec-check` (every `project-website` scenario has a marked test), `just mutants` (no Rust is expected to change; record "no Rust changed" if it reports nothing), `just lint`, `just test`, and `just e2e` for the `site` project. Report any SKIPPED task as not passed Done 2026-12-07: the change's code is on `main` with a green `ci-ok`, and `just spec-check` and `openspec validate --all --strict` pass on `origin/main`; `just mutants` diffs against `origin/main`, so it has nothing to check after the merge and was not rerun.

## Workflow follow-up

- After the merge: confirm that the `android-native` run on `main` uploaded `dev-fdroid-repo` and that `pages` deployed. Check that `/GuardedSleep/` serves the site, that `/GuardedSleep/fdroid/dev/repo/index-v1.jar` verifies against fingerprint `B923BF7A…20AE`, and that a Neo Store refresh on a tester device shows no change (design, Migration Plan).
- Scan the live QR code once with a real device.
- Archive the change after review; the archive creates `openspec/specs/project-website/spec.md`.
