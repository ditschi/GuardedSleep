# Proposal

## Why

CI builds two debug APKs for every Android PR. The ci.yml `android` job builds one without the test CA, and the emulator gate job in android-native.yml builds a second one with `GS_TEST_CA=1`. That second APK embeds the test CA (`res/raw/gs_test_ca`, trusted through `debug-overrides`), so the emulators trust the gate's local wss test servers. So the gate tests a trust chain that the published dev APK does not have, and CI produces a debug APK shape that must never be published. The release smoke AC-R1 already shows the alternative: it installs the test CA as a system CA of the emulators and leaves the APK untouched.

This change modifies the **debug trust chain** of the CI gate, so the Critical Reviewer is mandatory (AGENTS.md §6). The security model of shipped builds does not change. No published or user-installed build trusts anything new, and user CAs stay ignored (§7.8).

Owner request, 2026-12-11: an owner exception to the tooling pause (AGENTS.md §5.2). It takes the WIP slot that `baby-hub-five-parents` freed when it was archived on 2026-12-11.

## What Changes

- **Gate trust:** In every gate mode, `scripts/poc/gate.sh` installs the test CA as a system CA on each emulator before the app starts. This is the `install_system_ca` that release mode already uses. The debug APK the gate tests embeds no CA.
- **Gate APK check:** `scripts/poc/local-gate.sh` stops requiring the embedded CA.
  - Under `GS_STRICT=1` (CI) it refuses an APK that embeds the CA, before any emulator starts.
  - Locally it runs such an APK with a NOTE.
- **One APK shape in CI (option D plus the split):**
  - The gate job keeps its own `just build-android`, without `GS_TEST_CA`. Triggers, the dev APK chain, `pages.yml` and `scripts/release/tag-check.sh` stay unchanged.
  - ci.yml's `android` job splits into two parallel jobs: `android-build` (`just build-android`) and `android-test` (host core, lint, JVM tests, Roborazzi; a new `just check-android`). This shortens `ci-ok`.
  - The reusable-workflow layout (A2), where the gate reuses ci.yml's APK, goes to the backlog as an `IDEA`: the round-1 reviews found two CRITICAL problems in it, and it would not shorten the gate.
- **Local opt-in stays:** `GS_TEST_CA=1 just build-android` still embeds the CA for a real phone against `just dev`. CI never sets it.
  - `no-test-ca-check.sh` still guards the published dev APK.
  - `TestCaTrustTest` still guards release resources.
  - `test-ca-embedded-check.sh` stays as the check that the opt-in really embeds the CA.
  - The opt-in's risk is documented next to it: the CA's key sits on the developer's disk for up to 90 days, and its name constraints cover `localhost`, loopback and all RFC 1918 ranges.

**Tier:** T0 (alpha tooling).

**Out of scope:**

- the main-only `dev-apk-build` (GS_SOUND=1, YAMNet; the gate deliberately tests the model-free APK);
- reusing ci.yml's APK in the gate (A2, backlog `IDEA`);
- shortening `android-test` or E2E beyond this split (backlog IDEA, ditschi/GuardedSleep#282);
- any change to release or dev APK trust;
- a system CA on real phones.

**Persona impact:** None directly. This is contributor tooling. Contributors get a faster PR check (the Android part of `ci-ok` should drop from about 7.5 to about 5.5 min; the first run confirms it) and a gate that tests the published trust chain. The gate's own duration does not change.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dev-toolchain`: new requirements for how the emulator gate trusts the test CA, for the parallel Android build and test jobs, and for the local-only CA opt-in.

## Impact

- `scripts/poc/gate.sh`, `scripts/poc/local-gate.sh`, `scripts/poc/test-ca-embedded-check.sh` (header only), a new `scripts/poc/gate-apk-check.sh`, `justfile` (`verify-android`, a new `check-android`).
- `.github/workflows/ci.yml`, `.github/workflows/android-native.yml` (the gate's build step and comments).
- `docs/backlog.md` (A2 as an `IDEA`).
- `docs/ci-gates.md`, `docs/contributing/development.md`, `docker/android-emulator/README.md`, `scripts/lib/release-check.test.mjs`, new Node tests in `scripts/lib/`.
- Backlog item: none. This is an owner request, not a picked backlog item.
