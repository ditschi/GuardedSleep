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
- [ ] 0.2 Round-1 reviews: Technical Architect, Security Architect and Critical Reviewer. Every `CRITICAL`/`IMPORTANT` finding is answered in design.md "Review history".

## 1. Slice: the gate's APK check

Scenarios: `dev-toolchain/embedded-ca-in-ci`, `dev-toolchain/embedded-ca-in-a-local-gate`.

- [ ] 1.1 Red: add a Node test `scripts/lib/gate-apk-check.test.mjs` over a new `scripts/poc/gate-apk-check.sh <apk>`. Build fake APKs with `zip`, like `release-check.test.mjs`. The cases:
  - with `GS_STRICT=1` and `res/raw/gs_test_ca` present → exit ≠ 0, stderr names `res/raw/gs_test_ca`;
  - without `GS_STRICT` → exit 0 and a NOTE line saying the run does not prove the system CA path;
  - a clean APK → exit 0 in both modes.

  Verify: the planner sees it fail because the script is missing.

- [ ] 1.2 Green: write `gate-apk-check.sh` with the pipefail-safe listing capture of `local-gate.sh`. In `local-gate.sh`, replace the "must embed the CA" check with a call to it, and keep the release mode branch. Verify: 1.1 green; `bash -n`; `just lint-text`.
- [ ] 1.3 Commit with the test green.

## 2. Slice: system CA in every gate mode

Scenarios: `dev-toolchain/android-pr-runs-the-gate-on-the-ci-apk` (local half: CA-free APK, AC-1), `dev-toolchain/system-ca-install-fails`.

- [ ] 2.1 Red:
  - Build the debug APK without `GS_TEST_CA` (`just build-android`), then run `GS_RUN_TIMEOUT=1500 GATE_ONLY=ac1 DOZE_MINUTES=2 just gate`, only when no foreign `gs-gate-*` container runs.
  - Expected failure: the wss connections fail on both emulators, because the debug gate does not install the test CA.
  - Put the markers in `gate.sh` next to the install call (`# spec: dev-toolchain/android-pr-runs-the-gate-on-the-ci-apk`, `# spec: dev-toolchain/system-ca-install-fails`).
  - Verify: the planner reads `target/poc-gate/summary.txt` and the logcat and confirms a TLS trust failure, not something else.
- [ ] 2.2 Green: in `gate.sh`, call `install_system_ca` for every emulator in every mode (including `multi` with three emulators):
  - after boot, before the first app install or launch, and before the logcat streams start (`adb root` restarts adbd);
  - keep `ensure_reverse` afterwards;
  - update the header comment and the `local-gate.sh` comments that say the APK trusts the CA.

  Verify:
  - the 2.1 run is green;
  - a run with the CA file made unreadable fails at step `install` with the scenario's message;
  - `GATE_ONLY=multi GATE_MULTI_STEPS=a DOZE_MINUTES=2` reaches AC-13a, when the slots allow.

- [ ] 2.3 Commit with the gate green.

## 3. Slice: one CI build feeds the gate (A2)

Scenarios: `dev-toolchain/android-pr-builds-once`, `dev-toolchain/gate-only-pr-still-gets-its-apks`, `dev-toolchain/android-pr-runs-the-gate-on-the-ci-apk` (CI half).

- [ ] 3.1 Red: add a Node test `scripts/lib/ci-layout.test.mjs` that parses `.github/workflows/*.yml` and `.github/path-filters.yml`. Use the YAML parser already in the workspace; if none is there, ask before adding one. It asserts:
  - no workflow mentions `GS_TEST_CA`;
  - in `ci.yml` exactly one job runs `just build-android` (`android-build`), and `android-test` does not;
  - the call jobs `gate` and `gate-main` call `./.github/workflows/android-native.yml` and need `android-build`;
  - `android-native.yml` has no `pull_request` or `push` trigger, and its `build` job runs only when the `apk-artifact` input is empty;
  - `android-build` runs when the `gate` filter matches, and the `gate` filter covers `scripts/poc/gate.sh`;
  - `ci-ok` needs `android-build` and `android-test` and not the gate.

  Verify: red on today's workflows.

- [ ] 3.2 Green:
  - **justfile:** a `check-android` sub-recipe (host core plus the Gradle test, lint and Roborazzi tasks of `verify-android`, `medium` slot); `verify-android` = `build-android` + `check-android`.
  - **ci.yml:**
    - split `android` into `android-build` (uploads `gs-ci-apks`: debug APK and unsigned release APK, retention 3 days, `if-no-files-found: error`) and `android-test`;
    - add the call jobs `gate` (pull_request, `contents: read`) and `gate-main` (push to main, `contents: write`);
    - make the concurrency group per commit on main;
    - `ci-ok` needs both new jobs.
  - **path-filters:** the android-native path list becomes the filter `gate` in `.github/path-filters.yml`, with a `changes` output.
  - **android-native.yml:**
    - `on: workflow_call` with input `apk-artifact`;
    - drop `push` and `pull_request`;
    - a `build` job for schedule and dispatch (`just build-android`, no `GS_TEST_CA`, same artifact name);
    - the gate job downloads the artifact into the paths `local-gate.sh` and the release smoke read, runs `scripts/poc/no-test-ca-check.sh` on the debug APK, and drops the setup steps it no longer needs.
  - **pages.yml:** `workflow_run` on `[android-native, CI]`.
  - **affected.mjs:** if `scripts/lib/affected.mjs` maps the old filters, update it (`node scripts/lib/affected.mjs --dry-run`).

  Verify: 3.1 green; `just lint-workflows` (actionlint, zizmor); `just test-affected`.

- [ ] 3.3 Commit with the test green.

## 4. Slice: the local opt-in stays guarded

Scenarios: `dev-toolchain/phone-test-build-against-just-dev`, `dev-toolchain/embedded-ca-reaches-the-publish-job`.

- [ ] 4.1 Guard tests (built behaviour, no red stop):
  - mark the dev APK case in `scripts/lib/release-check.test.mjs` with `spec: dev-toolchain/embedded-ca-reaches-the-publish-job`;
  - mark the `GS_TEST_CA` case of the embedded check with `spec: dev-toolchain/phone-test-build-against-just-dev`.

  Verify: `just spec-check`.

- [ ] 4.2 Docs:
  - `docs/ci-gates.md`: rows for `android-build`, `android-test` and the gate (the gate runs on the CI APK, the test CA is a system CA of the emulators, no `GS_TEST_CA` in CI);
  - `docs/contributing/development.md` and `docker/android-emulator/README.md`: `GS_TEST_CA=1` is for real phones and manual emulator runs only;
  - the header comments of android-native.yml.
- [ ] 4.3 Commit.

## 5. Close

- [ ] 5.1 Run `just spec-check`, `just lint`, `just test` and `just mutants` (no Rust changes are expected, so mutants reports nothing to test), once, in the background.
- [ ] 5.2 Open the implementation PR. The first PR run must show `android-build` → `gate` with `no-test-ca-check` PASS and AC-1 PASS. Verify: the run's job graph and `poc-gate-results`.
- [ ] 5.3 After merge, on the first main push: the gate passes, `dev-apk` publishes, and `pages` deploys from the CI run. Then archive the change.
