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

## When to release

A merge to `main` is not a reason to release. Release when parents notice the difference or are at risk without the
update; without such a reason there is no release.

| Reason                                                                                             | When                                                       |
| -------------------------------------------------------------------------------------------------- | ---------------------------------------------------------- |
| An alarm fails, a lost connection goes unnoticed, a crash, or a security hole that affects the app | At once, with only that fix                                |
| A change that old and new versions cannot run together                                             | Avoid it; otherwise plan it and announce it in the notes   |
| New features or several fixes that users notice                                                    | Bundled, at most every two weeks; later about once a month |
| Google Play requirements (target API level, policies)                                              | In time before the deadline                                |
| Refactoring, tests, docs, website, server                                                          | No app release                                             |

During the 14-day closed test: one start version, at most one bundled update after about a week, otherwise only fixes
from the first row. Dev builds of `main` still reach developers through the dev F-Droid repository.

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
   of the `release` environment; signs the AAB with the upload key), `github-release` (a **draft** pre-release
   `android-v...` with the aligned unsigned APK, which you sign offline and publish, see
   [Signing the GitHub APK](#signing-the-github-apk)), `play` (only when the repository variable `GS_PLAY_ENABLED` is `true`; otherwise the run summary says
   the Play upload was not done).
5. Rehearse without publishing: dispatch `android-release` with `dry_run` (the default) and the tag name to check. A
   missing gate run is then a warning instead of a failure; signing and publishing are skipped.
6. After the release, work through [manual-release-testing.md](manual-release-testing.md) on the published APK (the
   AC-2 audio check on the release APK stays manual).

### The `release` environment

Create it in the repository settings (owner setting): it needs a **required reviewer** (the owner) and a **deployment
rule that allows only `android-v*` tags**, so no branch or other tag can reach the signing key.
Secrets: `GS_RELEASE_KEYSTORE_B64` (the PKCS#12 keystore of the Play **upload key**, base64), `GS_RELEASE_KEYSTORE_PASSWORD` (store and key
password), `GS_RELEASE_KEY_ALIAS`, and for Play `GS_PLAY_SERVICE_ACCOUNT_JSON`. Only the `sign` and `play` jobs use the
environment; the build job has no secret and no write token.

### The two keys and the GitHub APK

Two keys with different jobs (design D8 of `add-android-release`):

| Key                        | Lives                                           | Signs                                                     | Loss or leak                                                      |
| -------------------------- | ----------------------------------------------- | --------------------------------------------------------- | ----------------------------------------------------------------- |
| **Upload key**             | `release` environment (`GS_RELEASE_KEYSTORE_*`) | The AAB that CI uploads to Play                           | Replaceable: reset it in the Play Console                         |
| **App signing (main) key** | Offline only, two encrypted copies; never in CI | What users get: Play re-signs with it, and the GitHub APK | Not replaceable for installed apps; only a rotation lineage helps |

- The main key is generated **offline**: for example
  `keytool -genkeypair -keystore guardedsleep-main.p12 -storetype PKCS12 -alias guardedsleep -keyalg RSA -keysize 4096 -validity 10000`
  ([keytool](https://docs.oracle.com/en/java/javase/21/docs/specs/man/keytool.html)). It is imported into Play App
  Signing with the [PEPK tool](https://developer.android.com/studio/publish/app-signing#enroll-existing) **before the
  first upload**; later the choice can change only through Play's key upgrade.
- Every channel ships the same application id `org.guardedsleep.app` with the main key's certificate, so a GitHub APK
  and a Play build update each other with the pairing intact. The certificate in the `release` environment is the
  upload key only (SHA-256 `FD:6F:E8:64:43:74:95:43:B0:BA:36:80:B4:8C:C0:8F:57:DE:35:56:1F:BB:2A:C3:97:2D:DD:B6:23:45:D7:17`).
- **Main key certificate (public, generated offline 2026-12-11):** subject and issuer
  `CN=GuardedSleep, OU=GuardedSleep, O=GuardedSleep, C=DE`, RSA 4096, `SHA384withRSA`, valid 2026-12-11 to 2126-11-17,
  SHA-256 `75:7C:FA:17:18:35:8E:85:73:9C:70:8B:F0:3B:78:48:F1:3F:F3:4A:59:97:93:5C:C1:6D:31:24:B8:76:84:53`. Verify a
  GitHub APK or F-Droid release repository APK with `apksigner verify --print-certs app.apk`: the signer's SHA-256 digest must match.
  Put the same value in the release notes and the website once it exists.
- Keep two encrypted offline copies of each keystore in different places plus the passwords in a password manager.
  Nobody commits `*.p12`, `*.jks` or a password (AGENTS.md section 7, rule 7).
- **Rotation plan (v3 lineage):** if the main key must change, create a new key offline and build a proof-of-rotation
  lineage with `apksigner rotate` (old key signs the new certificate), then sign updates with both through
  `apksigner sign --lineage`. Android 9 and later follow the lineage; see
  [APK key rotation](https://developer.android.com/identity/apksigning/key-rotation). Rehearse it on a throwaway key
  before the first real rotation. A lost or leaked **upload** key is a reset in the Play Console, not a rotation.

### Signing the GitHub APK

CI never holds the main key, so the `github-release` job creates a **draft** pre-release with the aligned, unsigned
`guardedsleep-release-unsigned.apk` (design D10: a restricted signing step in CI was rejected because it would put the
main key into CI). The owner finishes it on a trusted machine:

1. Download the asset from the draft release and sign it:
   `apksigner sign --ks guardedsleep-main.p12 --ks-key-alias guardedsleep --out guardedsleep-release.apk guardedsleep-release-unsigned.apk`
   ([apksigner](https://developer.android.com/tools/apksigner)); check with `apksigner verify --print-certs`.
2. Create `guardedsleep-release.apk.sha256` (`sha256sum guardedsleep-release.apk > guardedsleep-release.apk.sha256`),
   delete the unsigned asset, upload both files and add the digest and the certificate SHA-256 to the notes.
3. Publish the draft.
