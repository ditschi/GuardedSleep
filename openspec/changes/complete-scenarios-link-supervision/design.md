# Design

## Context

The audit (2026-11-29) mapped all 30 requirements of `link-supervision` with the owner (`example-map.md`, rounds R1–R30, divergences D1–D13). Most rounds only sharpen values and add failure scenarios that existing tests already prove; those need markers, not code. Code changes come from two owner decisions only: D9 (late signaling of a failed attempt) and D12 (onboarding sentence). Everything else is test work at four seams: core (`crates/guardedsleep-core/tests`), simulation (`crates/guardedsleep-sim/scenarios`), the Android acceptance DSL and Robolectric, and the emulator gate.

## Goals / Non-Goals

**Goals:**

- Every scenario of `link-supervision` has exact values and a test with a `spec: link-supervision/<slug>` marker.
- Every safety requirement has at least one failure scenario.
- Each spec/code divergence is decided and the spec or the code follows the decision.

**Non-Goals:**

- Other capabilities (`pairing`, `parent-alerts`, `audio-monitoring` get their own audits).
- New features. The room-activity indicator that came out of R30 is its own change (`add-room-activity`).
- An "own relay outdated" hint (backlog `IDEA`, D10).

## Decisions

The divergences are decided in `example-map.md` ("Divergences"). This section records the options for the ones that change code or a protocol; the others are "spec follows code" with no alternative worth keeping beyond the one named there.

### D9 Late signaling of a failed attempt

The parent replaces an unverified attempt with a late offer that carries the `aid` of the baby's failed attempt, and the baby binds the first answer to its live attempt because answers carry no `re`. Never a wrong pairing (proof and fingerprint binding), but up to one lost attempt (20 s) per late message.

- A: both sides remember the `aid`s of their last 8 closed attempts and drop signaling for them; answers carry `re` set to the offer's `aid`, and the baby drops an answer without a matching `re`.
  - Pros: closes both gaps; bounded memory; `aid` stays a filter, never a trust decision (requirement "Accepted signaling senders").
  - Cons: wire change to the answer; an older parent cannot connect to a newer baby.
  - Recommendation: adopt (owner, Q18/Q19), no fallback for answers without `re` (alpha).

### D12 Onboarding names the single point of failure

- A: one catalogue sentence on the parent setup screen, test id on Android and web.
  - Pros: fulfils the requirement as written; one key.
  - Cons: 20 locales to generate (`machineTranslated`).
  - Recommendation: adopt (owner, Q55). The key is not `critical`: it is no alarm text.

### Scenario identity under MODIFIED

`openspec validate` refuses a MODIFIED block that drops a scenario of the current spec, so renamed scenarios keep their old titles with the confirmed content (list in `example-map.md`, "Notes for the delta spec"). The duplicate in "Supervision lives only in the core Link" is removed from the main spec by an editorial edit in this change.

## Discarded alternatives

- D9 B: write today's behaviour down (one lost attempt per late message). Rejected: a known lost attempt in the recovery path.
- D9 C: parent-side filter only. Rejected: the baby's answer gap stays.
- D10 B: set `update_required` when one relay refuses. Rejected: one relay says nothing about the app version and may advise the wrong update.
- D11 B: a core `retry_now` input. Rejected: `network_available` already resets the backoff.
- D11 A as first decided (remove "Try now" from the spec): superseded by D15, because both clients already show the button.
- D14 B: write the dead-mailbox handling of `signal_target_required` into the spec. Rejected by the owner: the error names one missing target, not a dead relay.
- D15 B: remove the "Try now" button. Rejected by the owner: it works and costs nothing.
- D12 B: drop the sentence from the requirement. Rejected by the owner.
- D13 B: escalate a short noise even after the event ended. Rejected: a single short cry that stops is no reason to escalate; the room-activity indicator covers "awake".
- Removing scenarios through REMOVED and re-ADDED requirements. Rejected: renames every touched requirement only to work around the validator.

## Risks / Trade-offs

- **Overlapping active changes.** `add-connection-alarm-tone` and `redesign-calm-ui` MODIFY "Escalation feedback per device"; `redesign-calm-ui` also "Link states"; `add-talk-back` "Sans-IO interface contract" and "Noise escalation timer"; `alpha-field-test-feedback` "Noise event lifecycle in the core"; `quiet-link-no-rtp` "Supervision lives only in the core Link", "Loss detection" and "Bidirectional heartbeat"; `multi-parent-pairings` "Never give up while monitoring", "Deliberate stop is not an outage" and "Process death". A MODIFIED block replaces the whole requirement, so whichever change archives second rebases its block on the archived text (task 0.1).
- **Acknowledging a deliberate stop.** Q45 placed it in "Deliberate stop is not an outage"; `alpha-field-test-feedback` already ADDs it as its own requirement "Acknowledging a deliberate stop" with the same behaviour. This change does not duplicate it; the marker for its scenarios is backfilled once that change is archived (task 0.2).
- **Mixed versions after D9.** A newer baby drops the answers of an older parent: the pair never verifies and the parent escalates to level 2 with cause `media_blocked`. Monitoring never stops silently, but the cause is misleading. Accepted for alpha (dev builds update together); not a reason to bump the relay protocol version.
- **Guard tests that pass at once.** Most new tests guard existing behaviour and pass on the first run. They are reported as guards, not counted as red; a guard that fails is a new divergence and goes back to the owner before any code change.

## Critical review (Critical Reviewer perspective, 2026-12-02)

Scope: D9 (protocol change) and D12 (new copy). The other decisions write built behaviour down.

1. IMPORTANT, D9 compatibility: answers without `re` are dropped, so mixed versions never connect. Answer: accepted (see Risks); the alarm still fires; the release notes of the build that ships D9 say both devices must update.
2. IMPORTANT, D9 trust: remembering closed `aid`s must not turn the `aid` into a trust decision. Answer: the list only drops frames; acceptance still needs an authenticated envelope from the peer's current session. The slice adds a test that a stranger's frame with a fresh `aid` is still refused.
3. MINOR, D9 memory: 8 entries per side, oldest evicted; the proptest checks the bound.
4. MINOR, D12: the sentence must not promise more than the app does ("alerts arrive only on this device", no claim about reliability). Answer: wording reviewed with the catalogue entry.
5. Privacy: no new data leaves a device; `re` is an `aid` the peer already knows. No finding.

6. Diff review of 3.2 (2026-12-02): the closed list is consulted only to return early from `on_signal`, before any state changes, so it never admits a frame (finding 2 holds; the stranger test stays green). A dropped frame does not clear the pending resend: a stale frame is no sign that the peer went on. The parent also remembers the baby's offer `aid` of each closed attempt; the baby remembers only its own, because a late parent answer is already bound by `re` and a request id may come back after a resent `request_offer`. The 8-entry bound is observable on the parent only; both sides share the same FIFO code. Vector and trace diffs change only sealed ciphertext; four baby-side vectors were re-sealed with `re`. No open finding.

## ATDD alignment review (`059-design-atdd`)

Run 2026-12-02 on proposal, delta specs and tasks.

- Every scenario of both delta specs is named in a task (scripted check; six names fixed: two "(failure)" suffixes, the four `signaling-relay` scenarios spelled out).
- Every task names scenarios that exist; no divergent task.
- Missing verification for slices 2–9: fixed with one verify line per seam at the top of `tasks.md`.
- Goals map to criteria: values (all scenarios carry numbers or observable events), failure coverage (every safety requirement has a `(failure)` scenario), divergences (D9 → "Answers name their offer", D12 → "Onboarding names the single point of failure", D11/D15 → "Never give up while monitoring" and `signaling-relay`).
- Residual risk, not a finding: slices 2, 4, 5 and 6 are mostly guards; a red guard needs an owner decision before green (stated in each slice).

Outcome: `ready`.
