# Proposal

## Why

The backlog item "Security audit before alpha" (owner, 2026-10-21) names a scope but no performer and no gate. The 2026-11 full review flagged this (D5), and the threat model lives in several places (AGENTS.md §7, `failure-model.md`, ADRs) with no single document and no `SECURITY.md` for people who find a vulnerability.

Owner decision, 2026-12-11: the security review is **beta entry condition 1** (with the hardware rounds; see `add-android-release` design "Owner decision: phase naming and beta entry"). It is done by three independent agent reviewers, not by a human audit.

Owner exception, 2026-12-11, to the WIP limit of three (AGENTS.md §6): this change runs in addition to the three in progress. It is documents plus small fixes, so it adds little load.

## What Changes

- **Three independent reviews.** Three agent reviewers work in separate contexts over the same scope list. None sees another's findings until all three have finished.
- **Consolidation.** The coordinator merges the findings. A finding reported by several reviewers weighs more.
- **Adversarial verification.** Every `CRITICAL` and `IMPORTANT` finding is checked against the code by a further agent that tries to refute it. Each gets an answer: fixed (with the PR), accepted risk (with the reason) or not a finding.
- **Fixes.** Small fixes go on the light track as PRs with a test (AGENTS.md §6). A fix that touches core safety logic (§5.1), the security model or the architecture is its own OpenSpec change with the Critical Reviewer.
- **Deliverables:** `docs/reviews/security-review-alpha.md` (final report), `docs/concept/threat-model.md` (the one place for the threat model) and `SECURITY.md` in the repository root (how to report a vulnerability, supported versions, scope).

**Scope** (moved here from the backlog section "Security audit before alpha", which this change replaces): pairing proof and PSK-derived room ids; fingerprint parsing and the DTLS cross-check; relay admission; signaling validation and the parsers; key storage (Keystore/StrongBox, web memory-only); LAN listener rules; the log canary; the release APK surface; the project server's TURN credential issuer; `ice` parsing and host binding in the core; the coturn profile (denied peers, quotas); the `docker/public-server/` stack. Added by the owner: alert outputs (MQTT, webhook), the loopback bridge and the monitor over the lock screen.

**Tier:** T0 (alpha exit). **Tooling pause:** this change adds no CI job, gate, skill or process rule (AGENTS.md §5.2); the review prompts are briefs in the change, not skills.

**No spec change:** `skip_specs: true`. The deliverables are documents and no behaviour changes by this change itself; a fix that changes behaviour carries its own spec delta in its own PR or change. No `example-map.md` is written: the schema's example map exists to agree on scenarios for specs, and there are none here.

**Out of scope:** an independent human audit (kept as an `IDEA` in the backlog under `distribution`); penetration testing of the live project server by a third party; the libwebrtc CVE decision (separate backlog item).

## Impact

- New: `docs/reviews/security-review-alpha.md`, `docs/concept/threat-model.md`, `SECURITY.md`.
- Edited at the end: `docs/backlog.md`, `docs/reviews/README.md`, README link to `SECURITY.md`.
- The Critical Review Gate applies to any fix that changes the security model.
