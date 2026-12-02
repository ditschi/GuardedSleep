# Proposal

## Why

The `link-supervision` spec is P0, but an audit (2026-11-29) found that only 1 of its 51 scenarios carries a `spec:` marker, 13 safety requirements have no failure scenario, several scenarios lack concrete values, one scenario title is duplicated (R1 and R3, "Parent process restarts while the baby is verified"), and some scenarios contradict the built behaviour (for example "Wrong code at first pairing": two different PSKs never reach a proof mismatch). This change completes the scenarios from owner-confirmed examples, decides each spec/code divergence, and backfills markers so `just spec-check` enforces the capability (owner decisions Q31/Q32 of `add-spec-by-example-workflow`).

It may change a core concept where the owner decides a divergence in favour of new behaviour; those rounds get the Critical Reviewer (AGENTS.md §6).

## What Changes

- Every requirement of `link-supervision` gets confirmed scenarios with exact values; safety requirements get at least one failure scenario.
- Contradictions between spec and code are decided one by one (example map, "Divergences"); by default the spec is rewritten to match the code, code changes only where the owner decides so.
- The duplicate scenario is removed from "Supervision lives only in the core Link" and kept once, rewritten, under "A verified attempt is closed only by its own failure".
- New requirement "Answers name their offer" (D9): answers carry `re` with the offer's `aid`, and both sides drop signaling for their last 8 closed attempts. **Protocol change**: an older parent cannot connect to a newer baby (accepted for alpha, see design).
- The parent setup screen names the single point of failure in one catalogue sentence (D12), on Android and web.
- "Try now" stays on both clients and is written into "Never give up while monitoring": it sends `network_available`, which resets the backoff (D15, superseding D11). The scenario "No direct path between the networks" of `signaling-relay` names "Try now" and the same-Wi-Fi advice the clients show. An "own relay outdated" hint becomes a backlog `IDEA` (D10).
- A relay's `signal_target_required` keeps the mailbox open and changes no state (D14); today the core treats it as a dead mailbox.
- Existing tests that already prove a scenario get `spec: link-supervision/<slug>` markers; missing tests are written at the core, simulation or DSL seam. The change sets `x-spec-check: enforce`.

Tier: T0 (alpha). Out of scope: other capabilities (`pairing`, `parent-alerts`, `audio-monitoring` get their own `complete-scenarios-*` change), new features, the web client beyond markers on existing tests.

Persona impact: serves every persona (a monitor that never stops silently); no trade-off.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `link-supervision`: scenarios added, made concrete or rewritten to the decided behaviour; the duplicate removed; requirement "Answers name their offer" added.
- `signaling-relay`: "Client ICE configuration" no longer promises a "Try again" action.

## Impact

Tests in `crates/guardedsleep-core/tests`, `crates/guardedsleep-sim/scenarios`, `apps/android/app/src/test` (acceptance DSL). Core protocol (`re` on answers, vectors, traces) and attempt bookkeeping for D9; `locales/*.json` plus Android and web setup screens for D12; `docs/backlog.md`. Other core code only where a divergence is decided in favour of new behaviour.
