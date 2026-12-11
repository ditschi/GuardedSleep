# Design

## Context

- **ci.yml `android` job** (`just verify-android`, about 7.5 min on 2026-12-11) builds:
  - the ABI libraries;
  - the debug APK and the unsigned R8 release APK, without the test CA;
  - and runs lint, the JVM tests and Roborazzi.
- **android-native.yml `gate` job**, on PRs and main pushes with its own path filter, nightly and on dispatch:
  - builds the same APKs a second time with `GS_TEST_CA=1` (about 4.5 min plus about 1 min of setup);
  - runs `just gate`;
  - on a `ui_journey` dispatch, also runs the release smoke AC-R1 on the release APK of the same build.
- **On main pushes**, `dev-apk-build` (GS_SOUND=1), `dev-apk` and `dev-repo` follow the gate. `pages.yml` deploys the `dev-fdroid-repo` artifact through `workflow_run` on `android-native`.
- **`install_system_ca` (`gate.sh`)** already makes the test CA a system CA for the release smoke:
  - a tmpfs copy of the system store;
  - a bind mount over the conscrypt APEX path in init's and every zygote's mount namespace;
  - it needs `adb root` on the userdebug emulator image.
- **Root on the debug gate:** the debug gate uses `adb root` already (TURN blocking, host-ICE blocking).
- **Debug network security config:** without `GS_TEST_CA`, the debug config equals the main one (system anchors only, no user CAs), so a system CA is enough.
- **JVM tests and Roborazzi** need only the host core (`just test-android` runs `scripts/core-build.sh host`), not the NDK ABIs.

## Goals / Non-Goals

**Goals:**

- One `just build-android` per CI run that feeds the gate.
- The gate tests the trust chain the published dev APK has: system anchors only.
- No wall-clock penalty for the gate, and a shorter `ci-ok`.

**Non-Goals:**

- The GS_SOUND dev build.
- Shortening `android-test` or E2E further.
- Any change to the trust of release or dev APKs.
- Real phones.

## Decisions

### 1. The gate trusts the test CA as a system CA in every mode

`gate.sh` calls `install_system_ca` for every emulator in every mode (default, `ui`, `conn`, `ambient`, `multi`, `talk`, `release`):

- after the emulators boot;
- before the first app start;
- before the logcat streams start, because `adb root` restarts adbd. This is the ordering release mode already follows.

`ensure_reverse` restores the `adb reverse` rule afterwards. A failed install fails the gate at step `install`. There is no fallback to an embedded CA.

- **Pros:** one trust path for debug and release gates. The gate proves the shape of the published APK. No APK difference between CI and publishing.
- **Cons:** the debug gate depends on the userdebug image and on the APEX bind-mount technique. A zygote restart during a run would drop the mount for apps started afterwards.
- **Recommendation:** adopt. The release smoke has used the same code since `add-android-release`. A dropped mount fails loudly (wss handshake errors on both devices), not silently.

**Layer and privacy:** emulator tooling only. No app code, no APK resource and no network security config changes. The test CA is name-constrained to `localhost`, lives at most 90 days and exists only on throwaway emulators.

### 2. The gate's APK check: strict in CI, a NOTE locally

`local-gate.sh` currently refuses an APK without `res/raw/gs_test_ca`. It now does the opposite:

- with `GS_STRICT=1`, it fails before the emulators start when the debug APK contains `res/raw/gs_test_ca`, and names the file;
- without `GS_STRICT`, it prints `NOTE: the APK embeds the test CA; this run does not prove the system-CA path` and continues.

The check moves into a small script that the Node test can drive with a fake listing (like `no-test-ca-check.sh`). It keeps the pipefail-safe listing capture.

### 3. CI layout (A2): split the `android` job, the gate hangs off the build

```
changes ─┬─ android-build (just build-android) ──► artifact gs-ci-apks ──► gate (uses: android-native.yml)
         └─ android-test  (just check-android)
ci-ok needs: android-build, android-test   (the gate is not in ci-ok)
```

- **`justfile`:**
  - `check-android` is a new sub-recipe. It runs the host core plus `lintDebug buildLogicTest :core-bindings:testDebugUnitTest :platform:testDebugUnitTest :app:testDebugUnitTest :app:verifyRoborazziDebug :app:testReleaseUnitTest --tests …DevSettingsReleaseTest`, under the `medium` slot.
  - `verify-android` becomes `build-android` plus `check-android`, so its local verdict is unchanged.
  - `build-android` drops the call to `test-ca-embedded-check.sh`.
- **ci.yml:**
  - `android-build` runs when the `android` or the new `gate` path filter matches. It uploads `guardedsleep-debug.apk` and `guardedsleep-release-unsigned.apk` as the artifact `gs-ci-apks` (retention 3 days).
  - `android-test` runs when `android` matches.
  - The android-native.yml PR and push path list moves into `.github/path-filters.yml` as the filter `gate`, which `just test-affected` shares.
- **Calling the gate:** ci.yml calls android-native.yml with `apk-artifact: gs-ci-apks` after `android-build` when `gate` matches. Two call jobs keep least privilege:
  - `gate` on `pull_request` with `contents: read`;
  - `gate-main` on `push` to main with `contents: write`, the ceiling the dev-apk publish needs. The inner jobs keep their own narrower `permissions`.
- **android-native.yml:**
  - It gains `on: workflow_call` (input `apk-artifact`) and drops its `push` and `pull_request` triggers. `schedule` and `workflow_dispatch` stay.
  - A `build` job runs only when `apk-artifact` is empty (schedule, dispatch). It runs `just build-android` without `GS_TEST_CA` and uploads the same artifact name.
  - The gate job `needs: build`, proceeds when `build` succeeded or was skipped, downloads the artifact into the paths `local-gate.sh` and the release smoke already read, and runs `no-test-ca-check.sh` on the debug APK first.
  - The job no longer needs setup-rust, the NDK or Gradle (to be confirmed by the implementer against `local-gate.sh`; `openssl` and Docker are on the runner).
- **Concurrency:** today ci.yml queues main runs in one group. A pending run is replaced by a newer one, which costs main commits their `ci-ok` once a gate of up to 70 min hangs off the run.
  - ci.yml's group becomes per commit on main: `ci-${{ github.ref == 'refs/heads/main' && github.sha || github.ref }}`. PRs keep cancel-in-progress per ref.
  - `dev-apk` keeps its own job-level `dev-apk` group without cancellation, so publishes stay ordered.
  - The workflow-level concurrency of android-native.yml stays for its own schedule and dispatch runs.
- **pages.yml:** `workflow_run` listens to `[android-native, CI]`. The existing filter (main, push or dispatch, success) stays. A CI run without a gate uploads no `dev-fdroid-repo`, so the newest artifact from an earlier run is used, as today.
- **Release smoke:** unchanged in android-native.yml. It reads the unsigned release APK from the same artifact. `tag-check.sh` still finds the `[ui_journey]` dispatch run of android-native.yml.

Timings (2026-12-11 runs): the gate starts after about 5.5 min plus about 0.5 min of download. Today it starts at about 1 min and then builds for 4.5 min, so the gate's wall clock stays the same. The Android part of `ci-ok` drops from about 7.5 to about 5.5 min. Runner time for build, tests and the gate's build drops from about 13 to about 10–11 min.

**Pros / Cons / Recommendation of A2 against the alternatives below:**

- **Pros:** one build. The gate tests exactly the APK CI built. No wall-clock penalty. A faster `ci-ok`.
- **Cons:** one more CI job, and Gradle setup plus the Kotlin compile run in both new jobs. Reusable-workflow rules apply: caller permissions cap the callee, and `github.event` is the caller's, so `DOZE_MINUTES` keeps its PR or main defaults.
- **Recommendation:** A2 (owner, 2026-12-11).

### 4. `GS_TEST_CA` stays a local opt-in

`scripts/gradle.sh` and `app/build.gradle.kts` keep the opt-in for a real phone against `just dev`. A phone cannot get a system CA without root, and the app ignores user CAs (§7.8).

- No workflow sets it. The Node workflow test asserts that.
- `no-test-ca-check.sh` keeps failing a published dev APK that carries the CA.
- `TestCaTrustTest` keeps guarding release resources.
- `test-ca-embedded-check.sh` and its test case go.
- `docker/android-emulator/README.md` and `docs/contributing/development.md` describe the opt-in as "real phones and manual emulator runs only".

### Privacy and layers

- No guardrail of AGENTS.md §7 changes:
  - published and release APKs trust exactly what they trust today;
  - §7.8 "no user-installed CAs" is untouched;
  - the system-CA install acts only on CI or local emulators.
- The log canary and `canary-scan.sh` run unchanged.
- All parts are tooling (workflows, scripts, justfile). No layer of §5.1 is touched.

## Discarded alternatives

- **(A) The gate waits for the whole `android` job.** One build, but the gate starts about 2 min later than today because the tests and Roborazzi come first. Superseded by A2 on the owner's prompt.
- **(B) Move the gate and the dev chain into ci.yml.** One workflow, but about 300 lines move, `tag-check.sh` and `pages.yml` must be rewritten, and nightly would run the whole of ci.
- **(C) Trigger the gate with `workflow_run` on ci.yml.** It does not show as a PR check, waits for E2E too, and acts on artifacts of untrusted PR runs.
- **(D) Keep the gate's own build and only drop `GS_TEST_CA=1`.** It removes the CA-embedded APK but saves no time. This is the fallback if the reusable workflow turns out unworkable.
- **`android-test` waits for `android-build` and reuses its Gradle outputs.** Sharing Gradle outputs between jobs is fragile, and it would make the tests serial again.
- **Remove `GS_TEST_CA` entirely (Q2 b).** Phone tests against `just dev` would need a certificate from a public CA (an own domain) or the project server.
- **Refuse an embedded-CA APK in local gates too.** It would force a rebuild after a phone test build. A NOTE is enough locally because CI is strict.
- **A single `gate` call job with `contents: write` for all events.** It is simpler, but PR runs from same-repo branches would carry a write ceiling they never need.

## Risks / Trade-offs

- **The APEX bind mount breaks on a future emulator image** → the debug and release gates fail together at `install`. Fix it once in `install_system_ca`.
- **Reusable-workflow limits** (nesting, permissions, environment secrets) → the `dev-apk` environment is referenced in the callee, which GitHub supports. If it fails in practice, fall back to D for main pushes.
- **Per-commit concurrency on main** runs several gates at once after quick merges → more runner minutes. These are free for a public repository and need no correctness ordering.
- **Artifact retention of 3 days** → a rerun of only the gate job after 3 days fails. Rerun the whole workflow instead.

## Migration Plan

One implementation PR:

- the gate and workflow changes;
- the Node tests;
- docs (`docs/ci-gates.md` rows for `android-build`, `android-test` and the gate, plus the development guide).

The first PR run proves the layout. A failed run reverts the PR, with nothing else to roll back.

## Review history

Round 1, 2026-12-11: Technical Architect, Security Architect, then the Critical Reviewer. Findings and answers are listed below.
