## Context

Split out of `fix-field-test-audio` on 2026-12-06 so that change can land before `rework-noise-alerting`. The baby core part (no `rms` after 3 s without capture buffers, `mic_silent` after 30 s) ships there; this change makes the parent show that missing level as unknown instead of 0. It edits `ParentModel.kt`, `UiContract.kt` and `parent-model.ts`, which `rework-noise-alerting` rewrites, so it starts after that change merges.

## Goals / Non-Goals

Goal: a parent never sees calm bars for a level the baby did not send. Non-goal: the level cadence (staircase bars), mute defects.

## Decisions

### D1. Where "unknown" lives for the parent

- **A. A contract field `levelKnown` on the parent state, set in `ParentModel`/`parent-model.ts`; the strip draws its existing no-sound look.** Pros: UI renders contract models only; one new field; reuses the look and the locale key family. Cons: one more field to mirror.
- **B. Reuse `micSilent`.** Pros: no field. Cons: wrong message; `micSilent` is a baby claim after 30 s, unknown must show within 10 s.
- **C. Encode unknown as a negative level.** Cons: hides state in a number.

**Recommendation: A.** Unknown also covers a heartbeat older than 12 s without streaming (it drops to 0 silently today). "All quiet since" is hidden while unknown. The parent's own talk keeps the strip, because the half-duplex spec says the meter stays live while talking.

## Owner decisions (confirmed 2026-12-05)

1. The unknown look reuses the hatched no-sound strip, and "All quiet since" is hidden while unknown (D1 A).
2. The strip stays live while the parent talks (D1).

## Discarded alternatives

Options B and C of D1 (kept above with their cons).

## Risks / Trade-offs

Until this change lands, a heartbeat without `rms` is drawn as 0 on the parent, as before `fix-field-test-audio`: no regression, the gap stays as today.
