# Spec Delta

## ADDED Requirements

### Requirement: Gate trusts the test CA as a system CA

In every gate mode, the emulator gate SHALL trust the test CA of its wss test servers only as a system CA of the emulators, installed before the app starts. The APK under test SHALL NOT need to embed the test CA. A failed install SHALL fail the gate; the gate SHALL NOT skip the install or fall back to an embedded CA.

#### Scenario: Android PR runs the gate on the CI APK

- **WHEN** a PR touches `apps/android/**`
- **THEN** CI runs `just build-android` exactly once (job `android-build`), the gate downloads that run's debug APK, `no-test-ca-check` passes on `guardedsleep-debug.apk`, the gate installs the test CA as a system CA on both emulators before the app starts, and AC-1 passes over `wss://localhost`

#### Scenario: System CA install fails

- **WHEN** the system CA install fails on emulator `emulator-5556`
- **THEN** the gate fails at step `install` with "could not install the test CA as a system CA on emulator-5556" and runs no scenario

### Requirement: Gate APK without an embedded test CA

Under `GS_STRICT=1`, the emulator gate SHALL refuse a debug APK that embeds the test CA (`res/raw/gs_test_ca`) before any emulator starts. Without `GS_STRICT`, it SHALL run such an APK and print a NOTE that this run does not prove the system CA path.

#### Scenario: Embedded CA in CI

- **WHEN** the gate runs with `GS_STRICT=1` and the debug APK contains `res/raw/gs_test_ca`
- **THEN** the gate fails before any emulator starts, and its message names `res/raw/gs_test_ca`

#### Scenario: Embedded CA in a local gate

- **WHEN** someone runs `just gate` without `GS_STRICT` with an APK built by `GS_TEST_CA=1 just build-android`
- **THEN** the gate runs and prints a NOTE that the APK embeds the test CA and that this run does not prove the system CA path

### Requirement: One CI build feeds the emulator gate

A CI run SHALL build the debug and release APKs once, in the job `android-build`, and the emulator gate SHALL test those APKs instead of building its own. The Android JVM tests, lint and Roborazzi SHALL run in the parallel job `android-test`, which builds only the host core. No workflow SHALL set `GS_TEST_CA`.

#### Scenario: Android PR builds once

- **WHEN** a PR touches `apps/android/**`
- **THEN** exactly one job runs `just build-android` (`android-build`), the JVM tests, lint and Roborazzi run in `android-test` in parallel, and no workflow sets `GS_TEST_CA`

#### Scenario: Gate-only PR still gets its APKs

- **WHEN** a PR touches only `scripts/poc/gate.sh`
- **THEN** `android-build` runs, and the gate tests its APKs

### Requirement: Test CA opt-in for local builds only

Embedding the test CA in a debug APK SHALL stay available as a local opt-in (`GS_TEST_CA=1`), so a real phone can test against `just dev` without a user CA. A published dev APK SHALL NOT embed it, and the publish SHALL fail if it does.

#### Scenario: Phone test build against just dev

- **WHEN** someone runs `GS_TEST_CA=1 just build-android` locally
- **THEN** the debug APK contains `res/raw/gs_test_ca`, so a real phone trusts the `just dev` TLS front without a user CA

#### Scenario: Embedded CA reaches the publish job

- **WHEN** a dev APK that contains `res/raw/gs_test_ca` reaches the `dev-apk` job
- **THEN** `no-test-ca-check` fails the publish
