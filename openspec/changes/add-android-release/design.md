# Design

## Context

Sources: ADR-020 §10 (T0 releases and signing), §11 (release-APK assertions), ADR-021 §3 (channels, Play account, developer verification, store wording), ADR-005 (naming, store ASO), ADR-018 §1 (identity).

## Decisions

- **Manual tag at alpha, Release Please at T1** (ADR-020 §10).
- **The direct-distribution key never enters CI**: it cannot be rotated for existing installs, so it is generated offline now and a v3 rotation-lineage plan is written down.
- **Play account** (owner, D3): an organisation account if a D-U-N-S number is easy; otherwise the 14-day closed test with at least 15 testers is the beta. Developer verification is registered now (backlog `PLANNED`, owner task).
- **Discarded alternatives:** cocogitto or semantic-release (Release Please fits the monorepo components); storing the direct key in CI (unrecoverable if leaked); F-Droid main now (prebuilt libwebrtc and JNA, `DEFERRED`).

## Risks / Trade-offs

- Losing the offline key locks out direct-APK users from updates; the rotation-lineage plan and an offline backup procedure address it.

## Refinement (2026-12-08)

- **D1 Signing outside Gradle.** The build job produces the unsigned R8 APK and AAB and runs the release-APK inspection without any secret; a separate job in the `release` environment downloads them, signs the APK with `apksigner` and the AAB with `jarsigner` (Play App Signing re-signs for Play, so this key is the Play upload key), and verifies the signature. Same split as the `dev-apk` job. Pros: a build-time dependency never sees the key. Cons: one more artifact hand-over. Recommendation: adopt.
- **D2 Play upload in its own job behind `GS_PLAY_ENABLED`.** The owner has no Play account yet (D3), so the Play job runs only when the repository variable `GS_PLAY_ENABLED` is `true`; otherwise the summary says the upload was not done. The upload uses a SHA-pinned upload action with only the service-account JSON and the signed AAB; it gets no write token. Pros: alpha can ship the GitHub APK now. Cons: a third-party action handles the Play credential (mitigated by SHA pin and job isolation). Recommendation: adopt.
- **D3 Tag check before build.** A script compares the tag with `versionName` and asks the GitHub API for a successful strict gate run with the AC-12 UI journey on the tagged commit (`manual-release-testing.md` named this automation). Recommendation: adopt.
- **D4 Release smoke scope.** The release APK has no audio injection receiver (ADR-016), so the automated release smoke on the emulator covers AC-1 (pairing through the Maestro journey) and an established link; AC-2 audio on the release APK stays a manual item in `manual-release-testing.md` until a test path exists that does not ship a hook. Recommendation: adopt.
- **D5 Store texts** live as plain Markdown in `docs/store/` (fastlane metadata is T1); they are not UI copy, so `locales/` does not hold them.
- **D6 Website links (task 7.1) wait for the first published release**, which needs the owner's keys; the change is archived after that task.
