# Spec Delta

## ADDED Requirements

### Requirement: Log canary

Simulation and emulator-gate runs SHALL pair with a known PSK, and CI SHALL fail if that PSK appears in any log in any encoding.

#### Scenario: PSK logged in base64

- **WHEN** a code path logs the PSK encoded as base64
- **THEN** the log canary fails the run

### Requirement: Fuzzing and size budgets

Two cargo-fuzz targets (signaling envelope decode, invite parse) SHALL run nightly, and size budgets SHALL fail CI when the WASM bundle or the APK grows past its limit.

#### Scenario: Parser panic found nightly

- **WHEN** the nightly fuzz run finds an input that panics the envelope decoder
- **THEN** the nightly job fails and the input becomes a regression test
