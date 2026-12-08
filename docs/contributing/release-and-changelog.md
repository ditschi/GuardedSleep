# Releases and changelog

Short version for the alpha. The decision history (Release Please, Changesets, versioning posture) is
in [ADR-006](../../openspec/changes/archive/2026-05-13-adr-006-release-and-changelog-automation/design.md)
and ADR-020 §10 in the [decision archive](../../openspec/changes/archive/README.md).

- **Changelog:** [CHANGELOG.md](../../CHANGELOG.md) follows [Keep a Changelog](https://keepachangelog.com/).
  Add user-visible changes as bullets under `## [Unreleased]`; never edit released sections.
- **PR titles:** Conventional Commits (`<type>(<scope>): <subject>`), checked in CI. Commits that reach
  `main` by rebase carry Conventional subjects too (AGENTS.md §8).
- **Breaking changes:** `<type>!:` in the title **and** a `BREAKING CHANGE: <description>` footer in the PR
  description (for a rebase merge, in the commit that breaks).
- **Alpha releases:** manual. Push an `android-v*` tag; `versionCode` is derived from `versionName` in
  `version.properties` and never edited by hand (AGENTS.md §8). The steps are in
  [Cutting an alpha release](#cutting-an-alpha-release).
- **Release Please** is T1 (beta). Its workflow sits disabled in
  [`.github/workflows-disabled/`](../../.github/workflows-disabled/) until then; `just release-preview`
  shows what it would do (maintainer, needs a GitHub token).

## Cutting an alpha release

The workflow is [`android-release.yml`](../../.github/workflows/android-release.yml) (spec `distribution`).

1. Set `versionName` in `apps/android/version.properties` (for example `0.1.0-alpha.2`), merge it to `main` and move
   the finished entries of `## [Unreleased]` in `CHANGELOG.md` as your release process requires. The release notes
   quote the text under `## [Unreleased]`.
2. Run the strict emulator gate with the UI journey on that exact commit:
   `gh workflow run android-native.yml --ref main -f ui_journey=true -f doze_minutes=2`. A dispatched run with
   `ui_journey` is titled `android-native [ui_journey]: <ref>`; the tag check accepts only such a run (event `workflow_dispatch`,
   successful, same commit). Runs from pushes, pull requests and the nightly schedule do not count.
3. Push the tag: `git tag android-v0.1.0-alpha.2 <commit> && git push origin android-v0.1.0-alpha.2`. The tag is
   `android-v` plus `versionName`.
4. The jobs run in order: `tag-check` (fails before building, naming both versions or the gate command), `build`
   (unsigned R8 APK and AAB, release-APK inspection, no secret), `sign` (needs the approval of the required reviewer
   of the `release` environment), `github-release` (pre-release `android-v...` with `guardedsleep-release.apk` and its
   `.sha256`), `play` (only when the repository variable `GS_PLAY_ENABLED` is `true`; otherwise the run summary says
   the Play upload was not done).
5. Rehearse without publishing: dispatch `android-release` with `dry_run` (the default) and the tag name to check. A
   missing gate run is then a warning instead of a failure; signing and publishing are skipped.
6. After the release, work through [manual-release-testing.md](manual-release-testing.md) on the published APK (the
   AC-2 audio check on the release APK stays manual).

### The `release` environment

Create it in the repository settings (owner setting): it needs a **required reviewer** (the owner) and a **deployment
rule that allows only `android-v*` tags**, so no branch or other tag can reach the signing key.
Secrets: `GS_RELEASE_KEYSTORE_B64` (the PKCS#12 keystore, base64), `GS_RELEASE_KEYSTORE_PASSWORD` (store and key
password), `GS_RELEASE_KEY_ALIAS`, and for Play `GS_PLAY_SERVICE_ACCOUNT_JSON`. Only the `sign` and `play` jobs use the
environment; the build job has no secret and no write token.

### The signing key and its backup

- The key for directly distributed APKs is generated **offline**, never in CI: for example
  `keytool -genkeypair -keystore guardedsleep-release.p12 -storetype PKCS12 -alias guardedsleep -keyalg RSA -keysize 4096 -validity 10000`
  ([keytool](https://docs.oracle.com/en/java/javase/21/docs/specs/man/keytool.html)). Android cannot change the
  signing key of an installed app without a rotation lineage, so losing the key locks direct-APK users out of updates.
- Keep two encrypted offline copies of the keystore in different places plus the password in a password manager; the
  certificate SHA-256 goes into the release notes and the website so testers can compare it. Nobody commits
  `*.p12`, `*.jks` or the password (AGENTS.md section 7, rule 7).
- The same key is the **Play upload key**; Play App Signing re-signs what users get from Play.
- **Rotation plan (v3 lineage):** if the key must change, create a new key offline and build a proof-of-rotation
  lineage with `apksigner rotate` (old key signs the new certificate), then sign updates with both through
  `apksigner sign --lineage`. Android 9 and later follow the lineage; see
  [APK key rotation](https://developer.android.com/identity/apksigning/key-rotation). Rehearse it on the dev key
  before the first real rotation. Play-side rotation is a separate upload key reset in the Play Console.
