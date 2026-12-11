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
- **The test CA** (`scripts/dev-tls-cert.sh`) lives 90 days. Its name constraints permit `localhost`, `127.0.0.0/8`, `10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16` and `::1`. Its key stays in `target/dev-tls/` on the developer's disk.

## Goals / Non-Goals

**Goals:**

- The gate tests the trust chain the published dev APK has: system anchors only.
- CI never builds a debug APK that embeds the test CA.
- A shorter `ci-ok` through parallel Android build and test jobs.

**Non-Goals:**

- Reusing ci.yml's APK in the gate (A2, see "Discarded alternatives"; backlog `IDEA`).
- A shorter gate.
- The GS_SOUND dev build.
- Shortening `android-test` or E2E further.
- Any change to the trust of release or dev APKs.
- Real phones.

## Decisions

### 1. The gate trusts the test CA as a system CA in every mode

`gate.sh` calls `install_system_ca` for every emulator in every mode (default, `ui`, `conn`, `ambient`, `multi`, `talk`, `release`):

- right after the APK install loop and before the mode dispatch, so before the first app start;
- before any logcat stream starts, because `adb root` restarts adbd (the install loop ends with a force-stop only, and the debug gate starts its first stream in `conn()`). This is the ordering release mode already follows.

`ensure_reverse` restores the `adb reverse` rule afterwards. A failed install fails the gate at step `install`. There is no fallback to an embedded CA. When an emulator already trusts the CA (a `KEEP_ENV` reuse), the install skips instead of stacking a second mount.

- **Pros:** one trust path for debug and release gates. The gate proves the shape of the published APK.
- **Cons:** the debug gate depends on the userdebug image and on the APEX bind-mount technique. A zygote restart during a run would drop the mount for apps started afterwards.
- **Recommendation:** adopt. The release smoke has used the same code since `add-android-release`. Nothing in `gate.sh` restarts the zygote, and a dropped mount fails loudly (wss handshake errors on both devices), not silently.

**Layer and privacy:** emulator tooling only. No app code, no APK resource and no network security config changes. The CA exists only on throwaway emulators.

### 2. The gate's APK check: strict in CI, a NOTE locally

`local-gate.sh` currently refuses an APK without `res/raw/gs_test_ca`. It now does the opposite, in a new `scripts/poc/gate-apk-check.sh` that reads the same `${APK}` path the gate installs:

- with `GS_STRICT=1`, it fails before the emulators start when the debug APK contains `res/raw/gs_test_ca`, and names the file;
- without `GS_STRICT`, it prints `NOTE: the APK embeds the test CA; this run does not prove the system-CA path` and continues.

A Node test drives it with fake APKs (like `no-test-ca-check.sh`). It keeps the pipefail-safe listing capture. android-native.yml sets `GS_STRICT=1`, so this check runs on the APK the gate actually tests.

### 3. CI layout: the gate keeps its build; ci.yml splits `android` (D plus the split)

```
android-native.yml:  gate: just build-android (no GS_TEST_CA) → gate-apk-check (strict) → just gate
ci.yml:              changes ─┬─ android-build (just build-android)
                              └─ android-test  (just check-android)
                     ci-ok needs: android-build, android-test
```

- **android-native.yml:** the gate's build step drops `env: GS_TEST_CA: "1"` and its comment. Triggers, concurrency, the dev APK chain and the release smoke stay as they are. The header comment describes the system-CA trust.
- **`justfile`:**
  - `check-android` is a new sub-recipe under the `medium` slot. It runs the host core plus `lintDebug buildLogicTest :core-bindings:testDebugUnitTest :platform:testDebugUnitTest :app:testDebugUnitTest :app:verifyRoborazziDebug :app:testReleaseUnitTest --tests …DevSettingsReleaseTest`.
  - `verify-android` becomes `build-android` plus `check-android`, so its local verdict and `just ci` are unchanged.
- **ci.yml:** `android` splits into `android-build` (`just build-android`, NDK) and `android-test` (`just check-android`, no NDK, the Robolectric cache). Both run when the `android` filter matches. `ci-ok` needs both instead of `android`.
- **Workflow test:** a Node test asserts that no workflow sets `GS_TEST_CA` and that `ci-ok` needs both new jobs. It is a text check; the strict APK check of decision 2 is the guard on the built artifact.

Timings (2026-12-11 runs): the Android part of `ci-ok` should drop from about 7.5 to about 5.5 min; `android-test` without the ABI libraries is untried, so the first run confirms it. The gate's duration does not change. Runner time grows by one Gradle setup and one Kotlin compile.

- **Pros:** the security goal in full, a faster `ci-ok`, no reusable workflow and no change to triggers, concurrency, publish order or Pages.
- **Cons:** the gate still builds the APKs a second time, which costs runner minutes only (free on a public repository).
- **Recommendation:** D plus the split (owner, 2026-12-11, after the round-1 reviews).

### 4. `GS_TEST_CA` stays a local opt-in

`scripts/gradle.sh` and `app/build.gradle.kts` keep the opt-in for a real phone against `just dev`. A phone cannot get a system CA without root, and the app ignores user CAs (§7.8).

- No workflow sets it. The Node workflow test asserts that.
- `test-ca-embedded-check.sh` stays: it proves that the opt-in embeds the CA. Its header loses the reference to the emulator gate.
- `no-test-ca-check.sh` keeps failing a published dev APK that carries the CA.
- `TestCaTrustTest` keeps guarding release resources.
- `docker/android-emulator/README.md` and `docs/contributing/development.md` describe the opt-in as "real phones and manual emulator runs only", with its risk: a phone with such a build trusts a CA whose key sits on the developer's disk for up to 90 days. Android may ignore the name constraints of a trust anchor, so the build can trust leaves for any host. Uninstall such builds after the test.

### Privacy and layers

- No guardrail of AGENTS.md §7 changes:
  - published and release APKs trust exactly what they trust today;
  - the CI gate APK loses `debug-overrides` and the embedded CA, so CI trust narrows;
  - §7.8 "no user-installed CAs" is untouched;
  - the system-CA install acts only on CI or local emulators.
- The log canary and `canary-scan.sh` run unchanged; the log streams start after the install.
- All parts are tooling (workflows, scripts, justfile). No layer of §5.1 is touched.

## Discarded alternatives

- **(A2) ci.yml calls android-native.yml as a reusable workflow, and the gate reuses ci.yml's APKs.** The owner chose it first. The round-1 reviews showed its cost:
  - a PR call job with `contents: read` fails at load time, because GitHub checks the callee's nested `dev-apk` job (`contents: write`) before any `if`; one call job with `contents: write` is needed;
  - a skipped `build` job skips `dev-apk-build`, `dev-apk` and `dev-repo` under the implicit `success()`, so main pushes would stop publishing;
  - the callee's workflow-level concurrency applies to called runs too, so per-commit gates on main would queue and cancel each other;
  - parallel main gates could publish an older dev APK over a newer one and need a forward-only rule;
  - the gate job still needs Rust for the log canary;
  - `pages.yml` on `CI` would redeploy after every green main run.

  All are fixable, but A2 does not shorten the gate (it waits about 6 min for `android-build` instead of building for 4.5 min) and saves only about 3–4 runner minutes. Parked as a backlog `IDEA` with these findings as design input.

- **(A) The gate waits for the whole `android` job.** One build, but the gate starts about 2 min later than today.
- **(B) Move the gate and the dev chain into ci.yml.** About 300 lines move, `tag-check.sh` and `pages.yml` must be rewritten, and nightly would run the whole of ci.
- **(C) Trigger the gate with `workflow_run` on ci.yml.** It does not show as a PR check, waits for E2E too, and acts on artifacts of untrusted PR runs.
- **D without the split.** The smallest change, but `ci-ok` stays at about 7.5 min.
- **Remove `GS_TEST_CA` entirely (Q2 b).** Phone tests against `just dev` would need a certificate from a public CA (an own domain) or the project server.
- **Remove `test-ca-embedded-check.sh` (first Q2 detail).** It would leave the phone opt-in without a check.
- **Refuse an embedded-CA APK in local gates too.** It would force a rebuild after a phone test build. A NOTE is enough locally because CI is strict.

## Risks / Trade-offs

- **The APEX bind mount breaks on a future emulator image** → the debug and release gates fail together at `install`. Fix it once in `install_system_ca`.
- **`lintDebug` or Roborazzi need the ABI libraries after all** → `android-test` fails on the first run. Then `android-test` gets the NDK step back; the split still runs in parallel.
- **Cold Gradle caches** for the two new job ids on the first main run → one slower run.

## Migration Plan

One implementation PR:

- the gate, the justfile and the workflow changes;
- the Node tests;
- docs (`docs/ci-gates.md` rows for `android-build`, `android-test` and the gate, plus the development guide and the emulator README);
- the backlog `IDEA` for A2.

The first PR run proves the layout. A failed run reverts the PR, with nothing else to roll back.

## Review history

Round 1, 2026-12-11: Technical Architect (TA), Security Architect (SA), then the Critical Reviewer (CR). Verdicts: TA approved with concerns (2 CRITICAL), SA approved with concerns (no CRITICAL), CR changes requested. The CR recommended D plus the split over A2; the owner agreed the same day and kept `test-ca-embedded-check.sh`.

| Finding                                                           | Answer                                                                                                                                                                                                                                                                  |
| ----------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| TA C1: a `contents: read` PR call job fails at load time          | Moot: A2 is discarded. Recorded under A2 for the backlog `IDEA`.                                                                                                                                                                                                        |
| TA C2 / SA I-2: a skipped `build` skips the dev chain             | Moot: the gate keeps its build and the dev chain is unchanged. Recorded under A2.                                                                                                                                                                                       |
| TA I1: callee concurrency applies to called runs                  | Moot: no reusable workflow. Recorded under A2.                                                                                                                                                                                                                          |
| TA I2 / SA I-1: parallel main gates publish out of order          | Moot: concurrency on main stays as it is, so publishes keep their order. Recorded under A2.                                                                                                                                                                             |
| TA I3: the gate job still needs Rust                              | Moot: the gate job keeps its setup.                                                                                                                                                                                                                                     |
| TA I4: pages redeploys after every CI run                         | Moot: `pages.yml` is unchanged.                                                                                                                                                                                                                                         |
| SA I-3: the guard checks workflow text, not the APK               | Accepted: decision 2's strict check reads the `${APK}` the gate installs, and decision 3 states that the workflow test is only a text check. A failing `GS_STRICT` build guard is not needed: the only CI APK that is published passes `no-test-ca-check` in `dev-apk`. |
| SA I-4: the CA is not limited to `localhost`                      | Accepted: Context, decision 4 and the example map state the real constraints, the key on disk, and the opt-in's risk in the docs.                                                                                                                                       |
| CR: the saving was oversold                                       | Accepted: the proposal and decision 3 state that the gate's duration does not change; the gain is the faster `ci-ok`.                                                                                                                                                   |
| CR: keep `test-ca-embedded-check.sh`                              | Accepted (owner): decision 4, the example map and tasks 4.1.                                                                                                                                                                                                            |
| CR: line references in the reviews are stale                      | Noted: the table above quotes findings by content, not by line.                                                                                                                                                                                                         |
| TA M8: `KEEP_ENV` stacks mounts                                   | Accepted: decision 1 skips the install when the CA is already trusted.                                                                                                                                                                                                  |
| TA M6: `check-android` without ABI libraries is untried           | Accepted: a risk above; the first run confirms it.                                                                                                                                                                                                                      |
| SA M-4: `no-test-ca-check` matches only the file name             | Not adopted: `debug-overrides` without `res/raw/gs_test_ca` cannot build, so the file name is enough.                                                                                                                                                                   |
| SA M-5: stale comments                                            | Accepted: tasks 2.2 and 4.2 name them.                                                                                                                                                                                                                                  |
| SA M-1, M-2, M-3; TA M1–M5, M7; CR MINOR on A2-specific scenarios | Moot with A2, or covered by the rewritten spec (a scenario for a workflow that sets `GS_TEST_CA`).                                                                                                                                                                      |
