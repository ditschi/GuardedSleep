# Design

## Context

The audit (2026-12-02) mapped all 18 requirements of `pairing` with the owner (`example-map.md`, Q1–Q13, divergences P1–P10). Only P2 changes code; everything else writes built behaviour down and adds tests at four seams: core codec and fingerprint tests, core `link_pair`, Android platform JVM tests and web Vitest.

## Goals / Non-Goals

**Goals:**

- Every scenario of `pairing` has exact values and a test with a `spec: pairing/<slug>` marker.
- Every safety requirement has at least one failure scenario.
- Each divergence is decided and the spec or the code follows.

**Non-Goals:**

- Requirements owned by other active changes (markers only, `example-map.md` Q1).
- `parent-alerts`, `audio-monitoring` (Q13).

## Decisions

### P2 Relay mailbox given as an IP literal

"Invite payload v4" forbids public IP addresses, but `is_hostname` accepts an IPv4 literal as a DNS name.

- A: reject IPv4 and IPv6 literals in `r:` as not our code.
  - Pros: matches the payload rule; a relay over `wss://` needs a certificate name anyway.
  - Cons: a self-hosted relay reached only by IP cannot be put into an invite.
  - Recommendation: adopt (owner, Q4).

### Requirement length

"Parent pin" plus the warning limit exceeds the validator's 500 characters, so the limit is its own ADDED requirement and "Parent pin" stays unchanged.

## Discarded alternatives

- P1 B: fail the attempt when any SDP line hides a fingerprint. Rejected: DTLS authenticates the real line, so the hidden value cannot fool the proof.
- P2 B: write down that IPv4 literals pass. Rejected by the owner: contradicts "no public IP address".
- P4 B: reject unknown fields. Rejected: blocks adding optional fields without a version bump.
- P9: removing "One stored pairing per role" here. Rejected: `multi-parent-pairings` owns the replacement and removes it (Q2).

## Risks / Trade-offs

- **Overlapping active changes.** None of them MODIFIES a requirement this change modifies (`add-offline-lan`: "Signaling transport security"; `alpha-connection-model`: "Invite shown", "Invite payload v4", "Invite size limit"; `alpha-field-test-feedback`: "Invite shown"; `multi-parent-pairings`: "One baby unit and one parent unit"). If one of them later adds a block for the same requirement, whichever archives second rebases (task 0.1).
- **P2 invites already shown.** An invite naming a relay by IP stops parsing. The project server and own relays are configured by host name; accepted for alpha.

## Critical review (Critical Reviewer perspective, 2026-12-02)

Scope: P2, the only behaviour change.

1. MINOR: IPv6 literals in brackets must be rejected too, not only IPv4. Answer: the scenario names both.
2. Privacy and security: stricter parsing only; no new data. No finding.
