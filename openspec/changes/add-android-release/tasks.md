# Tasks

Refined 2026-12-08 into vertical slices (red test first, then green). The derived versionCode from `split-android-modules` exists (`apps/android/build-logic/.../AndroidVersion.kt`, requirement "Derived Android version code"). Owner-only items are marked **(owner)** and are not ticked by agents.

## 1. Release-APK inspection

- [x] 1.1 Red then green: `scripts/lib/release-check.test.mjs` cases for a tracker class (list in `scripts/poc/release-trackers.txt` with sources), `debuggable=true`, backup allowed without exclusion, and a `DUMP` protection attribute that is not a requested permission; `release-check.sh` reads `<uses-permission>` elements from the merged manifest (aapt2 `dump xmltree` or equivalent) and the new rules. Remove `DUMP` and `BIND_QUICK_SETTINGS_TILE` from `release-permissions.txt` if they are only protection attributes. Verify: the self-test, `just build-android` (release-check passes on the real APK).

## 2. Tag check

- [x] 2.1 Red then green: `scripts/release/tag-check.sh` (with a node self-test) fails on a tag that does not match `versionName` and on a tag that is not `android-v<semver>`, and passes on a match. Verify: the self-test.
- [x] 2.2 Red then green: the same script asks the GitHub API for a successful strict gate run with the AC-12 UI journey on the tagged commit (marked so the API can tell it apart, e.g. a `run-name` on dispatched `android-native` runs with `ui_journey`); fails with the dispatch command otherwise. Verify: self-test against recorded API responses. Update `docs/contributing/manual-release-testing.md` (the item becomes automatic).

## 3. Release workflow and GitHub channel

- [x] 3.1 `.github/workflows/android-release.yml` on `android-v*` tags: `tag-check` job → `build` job (pinned build image, unsigned R8 APK + AAB, release-check, size check, no secrets, `permissions: {}`) → `sign` job (environment `release`, `apksigner`/`jarsigner`, verify, key file removed in an `always()` step) → `github-release` job (`contents: write`, pre-release for alpha, APK + SHA-256, notes from `## [Unreleased]`). SHA-pinned actions. Verify: `just lint-workflows` (actionlint, zizmor if configured); a dry run with `workflow_dispatch` and `dry_run: true` that skips signing and publishing.
- [x] 3.2 `docs/contributing/release-and-changelog.md`: how to cut an alpha release, the `release` environment secrets, the offline direct-distribution key, offline backup and the v3 rotation-lineage plan. Verify: `just lint-text`.
- [x] 3.3 **(owner)** Create the `release` environment (required reviewer: owner, tag rule `android-v*`) with `GS_RELEASE_KEYSTORE_B64`, `GS_RELEASE_KEYSTORE_PASSWORD`, `GS_RELEASE_KEY_ALIAS`; the key in CI is the Play **upload key** only (design D8, 2026-12-11; it was first called the offline direct key, which was wrong: the main key never enters CI). Done 2026-12-09: release environment (required reviewer ditschi, tag rule android-v*) with the three secrets; key generated offline, two offline copies; certificate SHA-256 FD:6F:E8:64:43:74:95:43:B0:BA:36:80:B4:8C:C0:8F:57:DE:35:56:1F:BB:2A:C3:97:2D:DD:B6:23:45:D7:17.
- [ ] 3.4 **(owner)** Generate the app signing (main) key offline (never in CI), keep two offline copies, export it for Play with the PEPK tool, and sign the GitHub APK of the first release with it outside CI until a signing path is decided (8.2). Record its SHA-256 in `docs/contributing/release-and-changelog.md` (with the v3 rotation-lineage plan from 3.2).
  - Done 2026-12-11: key generated offline, two offline copies, certificate SHA-256 recorded in `docs/contributing/release-and-changelog.md`.
  - Open: import into Play App Signing with PEPK (4.2) and the first offline-signed GitHub APK; tick 3.4 when both are done.

## 4. Play channel

- [x] 4.1 `play` job behind `vars.GS_PLAY_ENABLED == 'true'`: SHA-pinned upload of the signed AAB to the **closed testing** track of `org.guardedsleep.app` (D9; the internal track is only a smoke test and does not count for the tester rule), only the service-account secret, no write token; otherwise a summary line that Play was not uploaded. Verify: actionlint; dry run.
- [ ] 4.2 **(owner)** Play account and first release setup (design D7 to D9):
  - Personal developer account, 25 USD fee, identity and device verification (Play Console app on an Android phone), developer e-mail; declare EU trader status and check which contact data the Console shows publicly.
  - App entry `org.guardedsleep.app`, name "GuardedSleep", free; import the main key from 3.4 into Play App Signing (PEPK); register the upload key from 3.3; service account JSON as `GS_PLAY_SERVICE_ACCOUNT_JSON` in `release`.
  - App content: privacy policy URL (public, SSL, from 8.4), data safety form (audio is end-to-end encrypted to the paired device, sealed signaling envelopes, no IP logging; the optional MQTT and webhook alert outputs go to destinations the parent enters), content rating questionnaire, target audience adults (not children, no ads).
  - Foreground service declarations for `microphone` (baby device) and `connectedDevice` (parent device; Play row "Continuous Data Transfer to an External Device", which names a baby monitor) with a demo video: pair the two devices inside the app, start monitoring, show the notification, alert on the parent device (`mediaPlayback` dropped, owner 2026-12-31); full-screen intent declaration (alarm on a locked screen); justification for `REQUEST_IGNORE_BATTERY_OPTIMIZATIONS`; no health or SIDS claims in the listing.
  - Closed testing track with a Google Group as tester list and its opt-in link; at least 12, planned about 15, testers opted in for 14 continuous days; a private feedback channel named in the opt-in text; then apply for production access.
  - Register developer verification for every id and key shipped outside Play (`org.guardedsleep.app` and `.dev`); then `GS_PLAY_ENABLED=true`.

## 5. Release smoke

- [x] 5.1 Gate mode for the R8 release APK (signed with a throwaway key inside the gate): AC-1 pairing through the Maestro journey and an established link (D4); the release workflow requires it in the tag check like 2.2 or runs it. AC-2 on the release APK stays a manual item. Verify: `just gate`. Result: `GATE_ONLY=release just gate` green locally (AC-R1 and AC-12b PASS, canary 0 leaks; rootless Docker, relay 10.0.2.100).
      Status 2026-12-09: mode built (`GATE_ONLY=release`, throwaway-key signer, tag check covers it); the first gate runs found and fixed an R8 defect (missing `org.jni_zero` keep rule: the release app aborted in `System.loadLibrary`). The latest run passes onboarding, own relay and TURN, code and paste, then fails at `assert-verified-baby`: the two release phones join the relay but the link never reaches verified (host-candidate UDP refused, TURN relay pairs expected). The same path with the debug APK and no relay_only fails identically (pc_state failed after ~15 s), and the release logs show no R8 or JNI symptoms, so the cause is the emulator network path, not R8. Open; not ticked until the gate passes.

## 6. Store texts and CI rows

- [x] 6.1 Store texts in `docs/store/` (short title where needed, searchable terms, "F-Droid clients via our own F-Droid repository; F-Droid main repository later"). Verify: `just lint-text`.
- [x] 6.2 `docs/ci-gates.md`: one row per new job of `android-release.yml` with runbook and last-catch date. Verify: `just lint-text`.
- [ ] 6.3 **(owner)** First real release: after 3.4, 4.2 (account, import, closed track created) and 8.1, push `android-v0.1.0-alpha.1` after a green dispatched gate run.

## 7. After the first release

- [ ] 7.1 Project website download links (after the first published release): while Play is only a closed test, the Play link is the Google Group opt-in link with a note that the listing is not public; the public Play store link follows production access. Switch the "Try it" download, the F-Droid steps and their QR code, and every docs link that names the dev build (`android-dev` pre-release, `/fdroid/dev/repo`) to the release channel by changing `apps/site/src/data/downloads.ts` only; keep the dev build as a marked tester option. Verify: the `project-website` test `first-release-published` passes against the release URL.

## 8. Code and document follow-ups of the 2026-12-11 decisions

Planning only here; an agent does these after the change is applied, each as a slice with its own test.

- [x] 8.1 Application id: change the release `applicationId` from `org.guardedsleep.app.alpha` to `org.guardedsleep.app` and the comment in `apps/android/app/build.gradle.kts` (the Capacitor coexistence reason is gone); keep `.dev` for debug. Update every place that names `.alpha`: `scripts/poc/release-check.sh`, `scripts/poc/release-permissions.txt`, `scripts/lib/release-check.test.mjs`, `scripts/poc/gate.sh`, the package names in `.github/workflows/android-native.yml` and `android-release.yml`, the debug receivers and manifest under `apps/android/app/src/debug`, `docs/contributing/development.md`, `docs/ci-gates.md`. Verify: red test (release-check expects `org.guardedsleep.app`), `GATE_ONLY=release just gate`, `just test-android app`.
- [x] 8.2 Key model in the workflows and docs: document upload key versus main key in `docs/contributing/release-and-changelog.md` and the release workflow summary; decide how the GitHub APK is signed with the main key (offline by the owner, or a restricted signing step) and record it as a design decision before building it. Verify: `just lint-text`, `just lint-workflows`.
- [x] 8.3 Store texts `docs/store/en.md`: store name "GuardedSleep", id `org.guardedsleep.app`, wording "test programme" for the closed track (no phase name that presumes alpha or beta), no health claims. Verify: `just lint-text`.
- [x] 8.4 Website: privacy policy page under `apps/site` (public URL for the Play form) and a download entry for the closed-test opt-in link in `apps/site/src/data/downloads.ts` (the link itself comes from 4.2). Verify: `just build-site`, `project-website` tests.
- [x] 8.5 Re-check `docs/backlog.md` and `AGENTS.md` mentions of the Play account and ids after apply (updated in the planning PR).
