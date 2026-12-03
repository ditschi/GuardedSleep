# Proposal

## Why

The `pairing` spec is P0. An audit (2026-12-02) found 18 requirements with 25 scenarios, no `spec:` marker and no failure-labelled scenario. Ten places where code and spec differ (P1–P10) were decided by the owner; values that the code enforces (20 s unreachable, 5-minute warning limit, 3 untagged attempts, expiry boundary) are not in the spec. This change writes the confirmed examples down, makes the code follow where the owner decided so (P2), and backfills markers so `just spec-check` enforces the capability.

## What Changes

- "Invite rejection" also rejects a relay mailbox given as an IP literal (P2, **code change** in the core codec), invites over 300 bytes (P3) and loopback LAN mailboxes outside debug builds (P8).
- "Fingerprint source": a fingerprint inside another SDP line is ignored, not fatal (P1, spec follows code); only a hidden fingerprint fails with `fingerprint_invalid`.
- "One invite codec in the core": unknown fields are ignored (P4); expiry and empty-paste boundaries.
- "Pairing persisted only after verification": "baby unit unreachable" at 20 000 ms (P5).
- New requirement "Security warnings are rate limited": one warning per 300 000 ms (P6).
- "Parent secret persistence": `baby_unrecognised` after 3 untagged baby envelopes, the baby shows `pair_again` (P7).
- "Encrypted storage of pairing material": a transient Keystore failure keeps the record, a lost key deletes it (P10).
- Markers on existing tests for every other scenario, including the six requirements owned by other changes (no delta for those). "One stored pairing per role" is removed by `multi-parent-pairings`, not here (P9).

Tier: T0 (alpha). Out of scope: `parent-alerts` and `audio-monitoring` (audited after `redesign-calm-ui`, `alpha-field-test-feedback` and `add-talk-back` are archived), new features.

Persona impact: none beyond stricter rejection of malformed invites; no trade-off.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `pairing`: scenarios added with exact values, divergences decided, requirement "Security warnings are rate limited" added.

## Impact

Core: invite codec (`crates/guardedsleep-core/src/invite/address.rs`, IP literal check) with tests and vectors; tests in `crates/guardedsleep-core` (codec, fingerprint, `link_pair`), Android platform JVM tests (`PairingStore`, `RunListener`, `PairingPayload`), web Vitest (`pairing-keeper`). No UI or copy change.
