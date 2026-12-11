# Tasks

These are briefs for the `implementer` sub-agent.

- **Slice workflow:**
  - Every slice starts with a red acceptance test at the seam named in the example map.
  - The test carries the marker `spec: dev-toolchain/<scenario-slug>`.
  - The implementer stops after the red test. The planner checks that it fails for the right reason (AGENTS.md §10).
  - A slice ends with a commit with the test green. After each slice run `just test-affected` and `just code-health --changed`.
- **Rules:**
  - Tooling only; no app code and no network security config change.
  - Every version-specific workflow setting carries a doc link (§5.2).
  - Actions stay SHA-pinned, with `permissions: {}` at the top and per-job permissions.
  - Every CI job keeps a row in `docs/ci-gates.md`.
  - Never run the full gate while another session holds `gs-gate-*` containers (`docker ps --filter name=gs-gate-`), and never touch those containers.

## 0. Prerequisites (planner)

- [x] 0.1 The branches that touch the same files are merged: `fix/gate-ac13-parents-ring` (#277), the CI-speed PRs (#274, #276) and `GATE_MULTI_STEPS` (#279). The implementation branches off `origin/main`. Before it starts, run the overlap check of AGENTS.md §10.3 again (`gh pr list`, remote branches, ListAgents).
- [x] 0.2 Round-1 reviews: Technical Architect, Security Architect and Critical Reviewer. Every `CRITICAL`/`IMPORTANT` finding is answered in design.md "Review history".

## 1. Slice: the gate's APK check

Scenarios: `dev-toolchain/embedded-ca-in-ci`, `dev-toolchain/embedded-ca-in-a-local-gate`.

- [x] 1.1 Red: add a Node test `scripts/lib/gate-apk-check.test.mjs` over a new `scripts/poc/gate-apk-check.sh <apk>`. Build fake APKs with `zip`, like `release-check.test.mjs`. The cases:
  - with `GS_STRICT=1` and `res/raw/gs_test_ca` present → exit ≠ 0, stderr names `res/raw/gs_test_ca`;
  - without `GS_STRICT` → exit 0 and a NOTE line saying the run does not prove the system CA path;
  - a clean APK → exit 0 in both modes.

  Verify: the planner sees it fail because the script is missing.

- [x] 1.2 Green: write `gate-apk-check.sh` with the pipefail-safe listing capture of `local-gate.sh`. In `local-gate.sh`, replace the "must embed the CA" check with a call to it on the same `${APK}` the gate installs, and keep the release mode branch. Verify: 1.1 green; `bash -n`; `just lint-text`.
- [x] 1.3 Commit with the test green.

## 2. Slice: system CA in every gate mode

Scenarios: `dev-toolchain/android-pr-runs-the-gate-on-a-ca-free-apk` (local half: CA-free APK, AC-1), `dev-toolchain/system-ca-install-fails`.

- [x] 2.1 Red:
  - Build the debug APK without `GS_TEST_CA` (`just build-android`), then run `GS_RUN_TIMEOUT=1500 GATE_ONLY=ac1 DOZE_MINUTES=2 just gate`, only when no foreign `gs-gate-*` container runs.
  - Expected failure: the wss connections fail on both emulators, because the debug gate does not install the test CA.
  - Put the markers in `gate.sh` next to the install call (`# spec: dev-toolchain/android-pr-runs-the-gate-on-a-ca-free-apk`, `# spec: dev-toolchain/system-ca-install-fails`).
  - Verify: the planner reads `target/poc-gate/summary.txt` and the logcat and confirms a TLS trust failure, not something else.
- [x] 2.2 Green: in `gate.sh`, call `install_system_ca` for every emulator in every mode (including `multi` with three emulators):
  - right after the APK install loop, before the mode dispatch and before any logcat stream starts (`adb root` restarts adbd);
  - skip it on an emulator that already trusts the CA (a `KEEP_ENV` reuse), so mounts do not stack;
  - keep `ensure_reverse` afterwards;
  - update the stale comments: `gate.sh` header and "Release mode only" above `install_system_ca`, and the `local-gate.sh` comments that say the APK trusts the CA.

  Verify:
  - the 2.1 run is green;
  - a run with the CA file made unreadable fails at step `install` with the scenario's message;
  - `GATE_ONLY=multi GATE_MULTI_STEPS=start DOZE_MINUTES=2` reaches AC-13a, when the slots allow.

- [x] 2.3 Commit with the gate green.

## 3. Slice: CA-free gate build and parallel Android jobs (D plus the split)

Scenarios: `dev-toolchain/android-pr-runs-build-and-tests-in-parallel`, `dev-toolchain/a-workflow-sets-gs-test-ca`, `dev-toolchain/android-pr-runs-the-gate-on-a-ca-free-apk` (CI half).

- [x] 3.1 Red: add a Node test `scripts/lib/ci-layout.test.mjs` that reads `.github/workflows/*.yml` as text (no YAML parser). It asserts:
  - no workflow sets `GS_TEST_CA` (the failure names the file);
  - in `ci.yml` the job `android-build` runs `just build-android`, the job `android-test` runs `just check-android`, and no other job runs either;
  - `ci-ok` needs `android-build` and `android-test`, and no longer `android`.

  Verify: red on today's workflows (android-native.yml sets `GS_TEST_CA`; there is no `android-build`).

- [x] 3.2 Green:
  - **justfile:** a `check-android` recipe (`medium` slot; host core plus the Gradle test, lint and Roborazzi tasks of `verify-android`); `verify-android` = `build-android` + `check-android`.
  - **ci.yml:** split `android` into `android-build` (NDK, `just build-android`) and `android-test` (no NDK, the Robolectric cache, `just check-android`), both on the `android` filter; `ci-ok` needs both; update the comment above `GS_SKIP_ANDROID_TESTS` and the `_build` comment in the justfile if they name the old job.
  - **android-native.yml:** drop `env: GS_TEST_CA: "1"` and its comment from the build step; rewrite the header lines about the build (`android` job, why the gate builds its own APK) and the trust of the test CA.

  Verify: 3.1 green; `just lint-workflows` (actionlint, zizmor); `just test-affected`.

- [x] 3.3 Commit with the test green.

## 4. Slice: the local opt-in stays guarded

Scenarios: `dev-toolchain/phone-test-build-against-just-dev`, `dev-toolchain/embedded-ca-reaches-the-publish-job`.

- [x] 4.1 Guard tests (built behaviour, no red stop):
  - mark the dev APK case in `scripts/lib/release-check.test.mjs` with `spec: dev-toolchain/embedded-ca-reaches-the-publish-job`;
  - mark the `GS_TEST_CA` case of the embedded check with `spec: dev-toolchain/phone-test-build-against-just-dev`, and reword its comment (it no longer serves the gate);
  - reword the header of `scripts/poc/test-ca-embedded-check.sh` (it proves the phone opt-in, not the gate's APK) and of `scripts/poc/no-test-ca-check.sh` if it names the gate build.

  Verify: `just spec-check`.

- [x] 4.2 Docs:
  - `docs/ci-gates.md`: rows for `android-build` and `android-test` instead of `android`, and the gate row (the test CA is a system CA of the emulators, no `GS_TEST_CA` in CI);
  - `docs/contributing/development.md` and `docker/android-emulator/README.md`: `GS_TEST_CA=1` is for real phones and manual emulator runs only, with its risk (design decision 4: the key on disk for up to 90 days, possibly trusted for any host; uninstall after the test);
  - `docs/backlog.md`: an `IDEA` for A2 (the gate reuses ci.yml's APK through a reusable workflow) that links the Discarded alternatives of this design.
- [x] 4.3 Commit.

## 5. Close

- [x] 5.1 Run `just spec-check`, `just lint`, `just test` and `just mutants` (no Rust changes are expected, so mutants reports nothing to test), once, in the background.
- [x] 5.2 Open the implementation PR. The first PR run must show `android-build` and `android-test` in parallel and green, and the gate with the strict APK check PASS and AC-1 PASS. Verify: the run's job graph, the `android-test` duration and `poc-gate-results`.
- [x] 5.3 After merge, on the first main push: the gate passes and `dev-apk` publishes as before. Then archive the change.
