# Example map

Session: owner, 2026-12-11 (one grilling round in chat; Q4 revised once on the owner's prompt to run the JVM tests and Roborazzi in parallel). The owner accepted every recommendation: Q1 yes, Q2 (a), Q3 yes, Q4 (A2), Q5 yes, Q6 all four examples. After the round-1 reviews the owner revised two answers the same day: Q4 becomes D plus the split (A2 cost two CRITICAL findings and does not shorten the gate), and the Q2 detail keeps `test-ca-embedded-check.sh` (design.md, Review history).

Terms used below:

- **test CA**: the throwaway CA of the wss test servers (`scripts/dev-tls-cert.sh`, `target/dev-tls/ca.crt`, at most 90 days). Its name constraints permit `localhost`, `127.0.0.0/8`, the RFC 1918 ranges and `::1`; its key stays on the developer's disk.
- **system-CA install**: `gate.sh` `install_system_ca`: the test CA is copied into a tmpfs copy of the emulator's system store and bind-mounted over the conscrypt APEX path in init's and every zygote's mount namespace, so apps started afterwards trust it as a system CA. Emulator only (userdebug image, `adb root`); nothing changes in the APK.
- **embedded CA**: `res/raw/gs_test_ca` plus its `debug-overrides` entry, built in only with `GS_TEST_CA` (`scripts/gradle.sh`, `apps/android/app/build.gradle.kts`).

## Rule: The emulator gate trusts the test CA only as a system CA of the emulators, in every gate mode

### Examples

- confirmed: a PR touching `apps/android/**` → the gate job builds the debug APK without `GS_TEST_CA`, the gate's strict APK check passes on `guardedsleep-debug.apk`, `gate.sh` installs the test CA as a system CA on both emulators before the app starts, and AC-1 passes over `wss://localhost`.
- confirmed (failure): the system-CA install fails on one emulator → the gate fails at step `install` with "could not install the test CA as a system CA on emulator-5556"; it neither skips nor falls back to an embedded CA.

### Questions

- [x] Does the debug gate use the same system-CA install as the release smoke AC-R1, in every mode (default, `ui`, `conn`, `ambient`, `multi`, `talk`)? Yes (owner, 2026-12-11, Q1).

### Seam

Emulator gate (`scripts/poc/gate.sh`, marker in the script). It does not catch a phone where the system store cannot be changed: that is what the local opt-in of the third rule is for.

## Rule: In CI the gate runs only an APK without the embedded CA; locally it runs one with a NOTE

### Examples

- confirmed (failure): in CI (`GS_STRICT=1`) the gate gets a debug APK that contains `res/raw/gs_test_ca` → the gate fails before any emulator starts and names `res/raw/gs_test_ca`.
- confirmed: locally (no `GS_STRICT`) someone runs `just gate` with an APK built by `GS_TEST_CA=1 just build-android` → the gate runs and prints a NOTE that the APK embeds the test CA, so this run does not prove the system-CA path.

### Questions

- [x] Strict in CI and a NOTE locally, or refuse everywhere? Strict in CI, NOTE locally (owner, 2026-12-11, Q3).

### Seam

`scripts/lib/*.test.mjs` (Node test over the gate's APK check with a fake APK listing, like `release-check.test.mjs`). It does not start emulators.

## Rule: CI runs the Android build and the Android tests in parallel, and no workflow embeds the test CA

### Examples

- confirmed: a PR touching `apps/android/**` → `android-build` (`just build-android`) and `android-test` (host core, lint, JVM tests, Roborazzi; no ABI libraries) start in parallel after `changes`; `ci-ok` needs both.
- confirmed (failure): a workflow sets `GS_TEST_CA` → the workflow layout test fails and names the file.

### Questions

- [x] Where does the gate get its APK in CI? First answer (A2): from ci.yml's `android-build` through a reusable workflow (owner, 2026-12-11, Q4 revised). Revised after the round-1 reviews: D plus the split. The gate keeps its own build, without `GS_TEST_CA`; ci.yml splits `android` into `android-build` and `android-test`; A2 goes to the backlog as an `IDEA` (owner, 2026-12-11).
- [x] Is the main-only `dev-apk-build` (GS_SOUND=1, YAMNet) folded in? No, out of scope: the gate deliberately tests the model-free APK (owner, 2026-12-11, Q5).

### Seam

`scripts/lib/*.test.mjs` (Node test that reads the workflow files, like `pages-assemble.test.mjs` and `tag-check.test.mjs`). It does not prove the run on GitHub; the first PR run after the change does.

## Rule: Embedding the test CA stays a local opt-in for real phones and never reaches a published APK

### Examples

- confirmed: locally `GS_TEST_CA=1 just build-android` embeds `res/raw/gs_test_ca`, so a real phone can test against `just dev` without a user CA.
- confirmed (failure): a dev APK that carries `res/raw/gs_test_ca` reaches the `dev-apk` job → `no-test-ca-check` fails the publish.

### Questions

- [x] Keep `GS_TEST_CA=1` as a local opt-in or remove it? Keep it, local only; CI never sets it (owner, 2026-12-11, Q2).
- [x] Does `test-ca-embedded-check.sh` go with the CI use? No: it is the only check of the first example, so it stays with a reworded header (owner, 2026-12-11, revising the Q2 detail).

### Seam

Existing guards: `apps/android/app/src/test/.../manifest/TestCaTrustTest.kt` (JVM) and `scripts/lib/release-check.test.mjs` (the embedded check and the dev APK check). Neither runs on a real phone.
