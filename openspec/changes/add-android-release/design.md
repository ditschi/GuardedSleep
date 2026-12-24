# Design

## Context

Sources: ADR-020 §10 (T0 releases and signing), §11 (release-APK assertions), ADR-021 §3 (channels, Play account, developer verification, store wording), ADR-005 (naming, store ASO), ADR-018 §1 (identity).

## Decisions

- **Manual tag at alpha, Release Please at T1** (ADR-020 §10).
- **The app signing (main) key never enters CI**: it cannot be rotated for existing installs, so it is generated offline and a v3 rotation-lineage plan is written down (see D8).
- **Play account** (owner decision 2026-12-11, supersedes the earlier D3): a personal account; the first release goes to a closed testing track (D9). Developer verification is registered now (backlog `PLANNED`, owner task).
- **Discarded alternatives:** cocogitto or semantic-release (Release Please fits the monorepo components); storing the main key in CI (unrecoverable if leaked); F-Droid main now (prebuilt libwebrtc and JNA, `DEFERRED`); an organisation account with a D-U-N-S number (replaced by the personal account and the closed test, 2026-12-11).

## Risks / Trade-offs

- Losing the offline key locks out direct-APK users from updates; the rotation-lineage plan and an offline backup procedure address it.

## Refinement (2026-12-08)

- **D1 Signing outside Gradle.** The build job produces the unsigned R8 APK and AAB and runs the release-APK inspection without any secret; a separate job in the `release` environment downloads them, signs the APK with `apksigner` and the AAB with `jarsigner` (Play App Signing re-signs for Play, so the key in CI is the Play upload key only, see D8), and verifies the signature. Same split as the `dev-apk` job. Pros: a build-time dependency never sees the key. Cons: one more artifact hand-over. Recommendation: adopt.
- **D2 Play upload in its own job behind `GS_PLAY_ENABLED`.** The owner has no Play account yet (D3), so the Play job runs only when the repository variable `GS_PLAY_ENABLED` is `true`; otherwise the summary says the upload was not done. The upload uses a SHA-pinned upload action with only the service-account JSON and the signed AAB; it gets no write token. Pros: alpha can ship the GitHub APK now. Cons: a third-party action handles the Play credential (mitigated by SHA pin and job isolation). Recommendation: adopt.
- **D3 Tag check before build.** A script compares the tag with `versionName` and asks the GitHub API for a successful strict gate run with the AC-12 UI journey on the tagged commit (`manual-release-testing.md` named this automation). Recommendation: adopt.
- **D4 Release smoke scope.** The release APK has no audio injection receiver (ADR-016), so the automated release smoke on the emulator covers AC-1 (pairing through the Maestro journey) and an established link; AC-2 audio on the release APK stays a manual item in `manual-release-testing.md` until a test path exists that does not ship a hook. Recommendation: adopt.
- **D5 Store texts** live as plain Markdown in `docs/store/` (fastlane metadata is T1); they are not UI copy, so `locales/` does not hold them.
- **D6 Website links (task 7.1) wait for the first published release**, which needs the owner's keys; the change is archived after that task.

## Owner decisions (2026-12-11)

Source: the Play release analysis of 2026-12-11 (Google Play Console help pages, retrieved that day; facts it marks as "check" are re-verified in the Console during the owner tasks).

- **D7 Release application id `org.guardedsleep.app`.** The package name is fixed at the first upload; `.alpha` existed only so the alpha could sit next to the removed Capacitor app, and `org.guardedsleep.app` was never in a store (owner confirms). Release and Play use `org.guardedsleep.app`, store name "GuardedSleep"; dev builds stay `org.guardedsleep.app.dev`. Pros: one id for test and production, so installs, ratings and listing carry over; no later id change. Cons: a test build and a later production build cannot be installed side by side (testers in the closed track receive the test version anyway). Recommendation: adopt. **Discarded alternative:** `org.guardedsleep.app.alpha` on Play (a later production app would be a different app; listing, installs and ratings would not move).
- **D8 Key model.** The app signing (main) key is generated offline and imported into Play App Signing with the PEPK tool before the first upload. A separate upload key lives in the `release` environment (task 3.3), signs only the AAB and can be reset through Google. The same main key signs the GitHub APK (and the own F-Droid release repository later), so Play, GitHub and the repository carry one certificate and update each other. This resolves the earlier contradiction: task 3.3 stored a key in CI that it called the offline direct key. That key (SHA-256 FD:6F:E8:64:43:74:95:43:B0:BA:36:80:B4:8C:C0:8F:57:DE:35:56:1F:BB:2A:C3:97:2D:DD:B6:23:45:D7:17, no installs yet) becomes the upload key only, and the GitHub APK is signed with the main key outside CI until a signing path is decided (tasks 3.4 and 8.2). Pros: one certificate across channels; the main key is never in CI; a leaked upload key is replaceable. Cons: Google holds a copy of the main key; the choice is made once before the first Play upload (later only through Play key upgrade); the import costs effort. Recommendation: adopt. **Discarded alternative:** Google-generated signing key with a separate key for GitHub APKs (channels cannot update each other; users must reinstall and lose pairing; F-Droid repository users would have to switch).
- **D9 First Play release: closed testing, not open testing.** Testers join through a Google Group opt-in link; the listing stays non-public. A new personal account needs at least 12 testers opted in for 14 continuous days before it can apply for production access (review usually up to 7 days); the plan is about 15 testers, because opt-outs reset a tester's days. Pros: install only after joining; the same 14 days unlock production. Cons: testers cannot post public ratings, so a private feedback channel is named in the opt-in text. Recommendation: adopt. **Discarded alternative:** open testing (the app would be listed in the store as early access, which is not wanted).
- **D10 GitHub APK signing path (task 8.2, 2026-12-11).** CI signs only the AAB with the upload key; the `github-release` job creates a **draft** pre-release with the aligned, unsigned APK, and the owner signs it with the offline main key, adds the SHA-256 and publishes (documented in `docs/contributing/release-and-changelog.md`). Pros: D8 and the spec scenario "CI compromise" hold: no APK that updates installed apps can come out of CI; no extra process. Cons: one manual step per release (about five minutes). Recommendation: adopt. **Discarded alternative:** a restricted signing step in CI with the main key (the key would be in CI, which D8 forbids) and signing the APK with the upload key (the GitHub APK and the Play build would carry different certificates and could not update each other).
- **Account facts for the owner tasks** (4.2): account type personal (no D-U-N-S); EU trader status declared at registration (free, ad-free and open source suggests non-trader, but Google may check, so look at what the Console shows publicly first); identity and device verification (Play Console app on an Android phone); Android developer verification covers every app id and key shipped outside Play, including `.dev`.

## Owner decision: phase naming and beta entry (2026-12-11)

Resolved: the phase stays **alpha**. The Play closed test is called the "Testprogramm" / "test programme" in the store listing and on the website, and the version stays `android-v0.1.0-alpha.1`. The closed test is not the beta; this supersedes the ADR-021 channel table (archived, not edited) wherever it ties a channel to a phase name.

**Beta begins** when all four hold:

1. the remaining alpha exit items are done (security review, threat model and `SECURITY.md`: done in `security-review-alpha`; hardware test rounds: open, tracked under "Manual tests" in `docs/backlog.md`);
2. a 14-day Play closed test has run without a security incident;
3. release builds are signed with the offline main key (D8);
4. release builds signed with the main key are published as GitHub release APKs and in an own F-Droid release repository on GitHub Pages (beside the dev repository). IzzyOnDroid was dropped on 2026-12-11: its inclusion policy rejects apps written fully or in part with generative AI.

- **Option A: keep alpha for the closed test, beta by the four conditions (chosen).** Pros: the name matches the maturity (security review and hardware rounds are still open); the 14 days Google requires double as the soak test; store, site and version string need no rename. Cons: users see "test programme" instead of a phase name; beta needs four checks to tell apart from alpha. Recommendation: adopt.
- **Discarded alternative: call the closed test the beta.** Pros: one fewer name, and the Play 14 days read as the beta period. Cons: beta would start before the security review, threat model and hardware rounds, so the label would promise more than is verified; the version string, tag, changelog and the tier of Release Please, the release repository and SBOM/provenance (T1) would be renamed or rescheduled.
