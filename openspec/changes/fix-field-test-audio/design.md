## Context

The field test showed bars frozen while the status read "listening". Reading the core: `on_audio_level` sets `last_audio_at` and `audio_seen`, but nothing reads `last_audio_at` as a watchdog. `publish_heartbeat_level` sends `round4(gate.last_rms())` whenever `sound_level_visible()`, so after capture stops the last value is re-sent every 10 s. `mic_silent` is set only by `mic_gone_silent()`, which needs `zero_since`, which is set only by buffers of digital silence; with no buffers it never fires. The parent maps a missing `rms` to 0.0 (`ParentModel.kt` `onHeartbeat`, `parent-model.ts`), so even a correct baby would draw calm bars.

Layer rule (AGENTS.md 5.1): safety logic lives once in the core. The staleness decision is therefore made in the baby core; the parent only renders "no level" and does not time anything beyond the 12 s heartbeat hold it already has.

## Goals / Non-Goals

**Goals:** a silent or stopped capture is never drawn as a quiet room; five small UI defects fixed on Android and web in one change.

**Non-Goals:** level cadence, mute defects, "connected without parent" liveness, talk audibility, menu rework (see the proposal for the owners).

## Decisions

### D1. Thresholds for a stale level

- **A. Both at 30 s.** Pros: one number. Cons: the parent sees frozen bars for up to 30 s.
- **B. Level absent at 3 s, `mic_silent` at 30 s.** Pros: bars go unknown within one heartbeat; 30 s matches the digital-silence rule and `quiet-link-no-rtp`; the status warning does not flap on a short capture hiccup. Cons: two constants.
- **C. Both at 10 s.** Pros: quick warning. Cons: differs from the 30 s of the existing requirement; a mic restart or Doze wake-up would raise a status.

**Recommendation: B.** The heartbeat is every 10 s, so 3 s means the next heartbeat after a stop already carries no level. Evaluation sits in `publish_heartbeat_level` and `mic_housekeeping` (no new timer), from `self.now`.

### D2. Where "unknown" lives for the parent

- **A. A contract field `levelKnown` on the parent state, set in `ParentModel`/`parent-model.ts`; the strip draws its existing no-sound look.** Pros: UI renders contract models only; one new field; reuses the look and the locale key family. Cons: one more field to mirror.
- **B. Reuse `micSilent`.** Pros: no field. Cons: wrong message; `micSilent` is a baby claim after 30 s, unknown must show within 10 s.
- **C. Encode unknown as a negative level.** Cons: hides state in a number.

**Recommendation: A.** Unknown also covers a heartbeat older than 12 s without streaming (it drops to 0 silently today). "All quiet since" is hidden while unknown. The parent's own talk keeps the strip, because the half-duplex spec says the meter stays live while talking.

### D3. After-talk listening on the tile

- **A. Keep the line "Listening for {seconds} s · tap to keep listening" only.** Pros: no change. Cons: this is the line users did not connect with the release.
- **B. The tile also reads "Listening · {seconds} s" with the listening look, still pressable; the line stays.** Pros: the state of the control itself changes at release; matches the report. Cons: one new locale key and a tile state.
- **C. Hide the tile during the listen.** Cons: cannot talk again; breaks the "press during listen starts a talk" example.

**Recommendation: B.** The release path is already correct (the request's verification step: a core guard test that a 12 s hold ends at release). This change adds no timing to the core.

### D4. Settings navigation

- **A. Close the overlay when monitoring goes from true to false in `AppNavigator`; remember the deep-link origin so Back from Open-at-start returns Home.** Pros: smallest change. Cons: origin state in `Navigation`.
- **B. Rebuild navigation as a back stack.** Cons: larger than the bug; the menu rework owns navigation shape.

**Recommendation: A.** The web is route-based; a slice tests monitoring ending on `/settings` and fixes it only if red.

### D5. Gear drawing

A pure geometry function of tooth count (8), ring and hub radius 3 on the 24 grid, so a test asserts the gear differs from the sun. The web already has a real gear path; only a guard test is added.

## Owner decisions (confirmed 2026-12-05)

1. 3 s for a missing level and 30 s for `mic_silent` (D1 B).
2. The unknown look reuses the hatched no-sound strip, and "All quiet since" is hidden while unknown (D2).
3. The strip stays live while the parent talks (D2).
4. Back after the Open-at-start link goes to Home (D4).
5. The tile reads "Listening · {seconds} s" after release (D3 B).
6. Gear: 8 teeth, hub radius 3.
7. The unused Android sun glyph is removed; the web keeps its sun for the baby screens, distinct from the gear (owner, 2026-12-05).

## Discarded alternatives

- **Parent-side staleness timers instead of a core change.** The parent cannot tell a stopped capture from a quiet room; it breaks "safety logic lives once in the core".
- **A platform watchdog on the capture.** Timer-based safety in the platform is a bug by AGENTS.md 5.1, and it would not cover the web baby.
- **Raising the level cadence to hide the freeze.** A separate owner decision (staircase bars); it does not fix a stopped capture.
- **Changing the 30 s of `mic_silent` to match the 3 s.** It would raise false warnings on short hiccups.

## Risks / Trade-offs

- `ParentModel.kt`, `UiContract.kt` and `ParentMonitorScreen.kt` collide with `rework-noise-alerting`; this change touches only `onHeartbeat`, `meter` and one new field, and rebases after it merges.
- Traces and vectors change (heartbeats without `rms`); bless and review by hand.
- `talk-back` is not a main spec until `add-talk-back` archives; the archive order is fixed.

## Migration Plan

None: `rms` and `mic_silent` are already optional in protocol v3, and old parents already treat a missing `rms` as 0.

## Open Questions

None open; the owner confirms the six decisions above through the example map.
