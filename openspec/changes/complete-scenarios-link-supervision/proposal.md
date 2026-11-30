# Proposal

## Why

The `link-supervision` spec is P0, but an audit (2026-11-29) found that only 1 of its 51 scenarios carries a `spec:` marker, 13 safety requirements have no failure scenario, several scenarios lack concrete values, one scenario title is duplicated (R1 and R3, "Parent process restarts while the baby is verified"), and some scenarios contradict the built behaviour (for example "Wrong code at first pairing": two different PSKs never reach a proof mismatch). This change completes the scenarios from owner-confirmed examples, decides each spec/code divergence, and backfills markers so `just spec-check` enforces the capability (owner decisions Q31/Q32 of `add-spec-by-example-workflow`).

It may change a core concept where the owner decides a divergence in favour of new behaviour; those rounds get the Critical Reviewer (AGENTS.md §6).

## What Changes

- Every requirement of `link-supervision` gets confirmed scenarios with exact values; safety requirements get at least one failure scenario.
- Contradictions between spec and code are decided one by one (example map, "Divergences"); by default the spec is rewritten to match the code, code changes only where the owner decides so.
- The duplicate scenario is removed from "Supervision lives only in the core Link" and kept once, rewritten, under "A verified attempt is closed only by its own failure".
- Existing tests that already prove a scenario get `spec: link-supervision/<slug>` markers; missing tests are written at the core, simulation or DSL seam. The change sets `x-spec-check: enforce`.

Tier: T0 (alpha). Out of scope: other capabilities (`pairing`, `parent-alerts`, `audio-monitoring` get their own `complete-scenarios-*` change), new features, the web client beyond markers on existing tests.

Persona impact: serves every persona (a monitor that never stops silently); no trade-off.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `link-supervision`: scenarios added, made concrete or rewritten to the decided behaviour; the duplicate removed.

## Impact

Tests in `crates/guardedsleep-core/tests`, `crates/guardedsleep-sim/scenarios`, `apps/android/app/src/test` (acceptance DSL). Core code only where a divergence is decided in favour of new behaviour.
