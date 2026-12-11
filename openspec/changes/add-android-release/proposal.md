# Proposal

## Why

The alpha has no way to ship: no release tag, no release signing, no GitHub or Play release, and the release-APK inspection only checks test hooks. ADR-020 §10, §11 and ADR-021 §3 decide the T0 release path. Tier T0.

## What Changes

- A manual `android-v*` tag builds, signs and publishes the release (versionCode from `split-android-modules`).
- Release application id `org.guardedsleep.app` (no `.alpha` id; dev builds keep `org.guardedsleep.app.dev`), Play store name "GuardedSleep" (owner, 2026-12-11).
- Two keys: the app signing (main) key is generated offline, never stored in CI, imported into Play App Signing (PEPK) and also signs the GitHub APK (and the own F-Droid release repository later), with a written v3 rotation-lineage plan; a separate, replaceable upload key lives in the protected `release` environment and only signs the AAB for Play.
- Channels: a Google Play **closed testing** track (testers join through a Google Group opt-in link; a new personal account needs at least 12 testers opted in for 14 continuous days before production access, plan about 15; open testing is not used) and a GitHub Releases APK.
- Release-APK assertions extended: no tracker classes, the expected permission set, backup exclusion, `debuggable=false`.
- Store texts: shortened title where needed, searchable terms, "F-Droid clients via our own F-Droid repository; F-Droid main repository later".
- Out of scope (T1/beta): Release Please, fastlane metadata, SBOM, provenance, cosign, reproducibility check, the own F-Droid release repository.

## Capabilities

### New Capabilities

### Modified Capabilities

- `distribution`: release tags, signing, channels, release-APK assertions, store wording.

## Impact

`.github/workflows` (release workflow, protected environment), `scripts/poc/release-check.sh`, store listing texts, `docs/contributing/release-and-changelog.md`, `docs/ci-gates.md`. Code follow-ups (tasks 8.x, not part of this planning update): the application id in `apps/android/app/build.gradle.kts`, gate and check scripts that name `.alpha`, `docs/store/en.md`, and the website download data.

Owner decision 2026-12-11 (design, "Owner decision"): the phase stays alpha, the closed test is called "test programme" to users, and beta begins only when its four entry conditions hold.
