# Example map

Owner decisions on 2026-12-14 (chat): B + C (see `proposal.md`, "Why"), and C is **only a short vibration** (own message, 2026-12-14). The Critical Review of PR #357 (2026-12-14) was answered in `design.md` ("Review answers"); the examples below carry its changes: a re-report stays short only below the hold and a full alarm rings every parent (C1), 30 s minimum gap (I6), the baby alone decides (I8), an old baby gets no window (I2). The open owner questions were answered on 2026-12-14 (chat): the false-alarm cost (a smaller default window), the 10.9 s example and the window choices. Examples marked "confirmed" are owner-confirmed; the rest are still the planner's proposal. The questions marked "coordinator decision" (decided by the coordinator, not owner-confirmed) stay as they are: union rule, count restart, raising W, relation line, event window start, held-back sound, claim calm for a short re-report.

Timing convention: the baby takes a level sample every 100 ms; the sample at `t` covers 100 ms; a sample is loud at or above the threshold. "Opens at t" is the time of the sample at which the loud time reaches the needed value (one sample, 100 ms, of tolerance). Numbers were checked by hand against `noise/gate.rs`, `window.rs` and `stretch.rs` on `main`.

Terms (to add to `openspec/glossary/audio-monitoring.md` once confirmed):

- **loud time:** the sum of the time that loud samples cover.
- **window (W):** how far back the loud time is summed; a gate value next to threshold and hold. Default 20 s (owner: smaller default; 20 s is the coordinator's pick; also the default of the baby's own stored setting), 2 to 60 s, at least twice the hold.
- **event window:** 120 s after the last loud sample of a loud state that is a full alarm (`NOISE_EVENT_QUIET_MS`); samples that did not open the gate and re-reports do not extend it. Only the baby measures it.
- **re-report:** a gate opening inside the event window while the loud time since the gate turned quiet is below the hold; it is a continuation (same event number, marker `reopen`) that needs only 1 s of loud time and happens at most once per 30 s per link.
- **full alarm:** a normal, unmarked `noise_alert` that rings every parent; also sent inside the event window when the loud time since the gate turned quiet reaches the hold.

## Rule: The gate turns loud when the old rule or the window rule opens: the loud time within the last W seconds reaches the hold time.

### Examples

- confirmed (owner 2026-12-14): Hold 5 s, W 20 s (the default). A child cries 2 s on, 3 s off from t = 0 (cries at 0 to 2, 5 to 7, 10 to 12). The loud time reaches 5.0 s at t = 10.9 (2 + 2 + 1.0 s into the third cry): the gate turns loud then and the parent gets one noise event. (Today it never alerts. The owner estimated "about 12 s"; the sample arithmetic gives 10.9 s, and the owner confirmed it. All three cries lie inside the 20 s window: 2 + 2 + 1 s = 5 s, the same at W 30 s.)
- proposed: Same pattern, hold 5 s, W 10 s (twice the hold): a 10 s window holds at most 4.0 s of loud time, so it never alerts. A window of twice the hold needs 50 % loud time; the old rule (a stretch without a 2 s pause) does not alert this pattern either.
- proposed: Hold 5 s, W 30 s, a continuous cry from t = 0: the gate turns loud at t = 4.9 (the sample at which 5.0 s is covered), 100 ms earlier than today's 5.0 s (the golden traces change). A continuous sound of 4 s does not alert.
- proposed (failure guard): Hold 5 s, W 30 s, a cry of 2 s every 20 s (0 to 2, 20 to 22, 40 to 42): a 30 s window holds at most 4 s of loud time, so it never alerts.
- proposed (failure guard): Hold 5 s, W 30 s, 3 s of cry at 0 to 3 and again at 31 to 34: the first cry has left the window, so it never alerts; the same two cries at 0 to 3 and 25 to 28 alert at t = 26.9.
- proposed (accepted cost, owner 2026-12-14: smaller default window): Hold 5 s, W 20 s (the default), a fan above the threshold for 1 s in every 4 s (25 %, cycles at 0 to 1, 4 to 5, 8 to 9, 12 to 13, 16 to 17): the gate turns loud at t = 16.9, when the loud time reaches 5 s. At W 10 s the same fan never alerts (at most 3 s in 10 s). This is the price of B: the window rule alerts from a duty cycle of hold / W (5 / 20 = 25 %; at the old default of 30 s it was 17 %; the union adds no further alerts). Raising the hold or lowering W to twice the hold (50 %) reduces it.
- proposed (union guard): Hold 5 s, W 30 s, a cry of 2 s on and 1.5 s off from t = 0: it opens at t = 5.0 as today (the old rule opens first; the window rule alone would open at 7.9, loud samples 0.0 to 1.9, 3.5 to 5.4, 7.0 to 7.9). No pattern alerts later than today.

### Questions

- [x] Replace or add? Decided (coordinator, 2026-12-14; owner-confirmed 2026-12-14): **union**: the gate turns loud when the existing rule (stretch lasted the hold and loud samples cover half of the last hold) OR the window rule opens, so no pattern ever alerts later than today. "Replace" is under Discarded alternatives in `design.md` (it delays 2 s on / 1.5 s off from 5.0 s to 7.9 s).
- [x] Is the false-alarm cost accepted at the default? Answer (owner 2026-12-14): a smaller default window; 20 s, the coordinator's pick from the offered example (not an exact owner number). At W 20 s and hold 5 s a source that is loud 25 % of the time (5 s in 20 s) alerts, instead of 17 % at 30 s; today it needs 50 % in the last 5 s. The existing "more alerts" hint and the user's two levers (hold up, W down to twice the hold) stay.
- [x] Confirm the 2 s on / 3 s off example at 10.9 s instead of "about 12 s"? Answer: confirmed (owner 2026-12-14).

### Seam

Rust unit tests of `NoiseGate` with a 100 ms sample sequence, and a host simulation scenario (`gs-scenario`) with a cry pattern generator (red first). Not caught: real microphone levels; the emulator gate is not needed.

## Rule: Loud time that led to an opening is not counted again, and everything else about turning quiet stays as it is.

### Examples

- proposed: Hold 5 s, W 30 s, a cry from 0 to 6: the gate turns loud at 4.9 and quiet at 7.9 (2 s after the last loud sample at 5.9). A cry of 2 s at 130 s (the event window ends at 125.9) does not alert, because the 6 s of loud time before the quiet was dropped when the gate turned quiet.
- proposed: Same gate: the audio tail, the heartbeat `loud` flag and the claim span end exactly when they did before (2 s after the last loud sample).
- proposed (failure guard): Changing W from 30 s to 10 s, or the hold from 5 s to 1 s, in a quiet room fires no alert (the next loud sample may open the gate, as for the hold today).
- proposed: A talk-back pause restarts the count (the loud time is cleared), as the hold does today.
- proposed (review I4): The stretch expiry no longer clears the loud time: with hold 5 s and W 30 s, a cry of 2 s on and 3 s off opens at 10.9 although the stretch expires in every pause (scenario "Stretch expiry keeps the loud time").
- proposed (review I4): The old rule keeps its coverage over the last hold time only: hold 5 s, W 30 s, 0.5 s loud in every 2.0 s from 0 s opens at 18.4 s, not at 8.4 s (scenario "Old rule coverage stays within the last hold time").

### Questions

- [x] Count restart. Decided (coordinator, 2026-12-14; owner-confirmed 2026-12-14): the window count restarts when the gate turns quiet (loud time during the loud state is not needed).

### Seam

Rust unit tests (gate), sim for the tail and the claim span guard.

## Rule: W is a third gate value, 2 to 60 s, at least twice the hold, default 20 s.

### Examples

- proposed: A new baby shows W 20 s; the hold choices stay 1, 2, 3, 5, 10 and 15 s.
- proposed: Hold 5 s with W 10 000 ms is accepted; W 9 000 ms is rejected (whole message). Hold 15 s with W 30 000 ms is accepted; 29 000 ms is rejected.
- proposed: W 60 000 ms is accepted, 60 001 ms is rejected.
- proposed: Stored W 20 s, the parent changes only the hold to 15 s: the core raises W to 30 s (twice the hold) and the status shows 30 s. It never lowers W by itself.
- proposed: Parent A has W 30 s, parent B has W 10 s, hold 5 s for both, the 2 s on / 3 s off pattern: A alerts at 10.9 s, B never (one microphone, two decisions).
- proposed (failure guard): NaN, a string, 1e400, -0.0, a subnormal and 60 001 in `window_ms` are rejected like the other fields; the link stays up (scenario "Odd window values rejected").
- proposed (review M7): W at least twice the hold stays: it is the documented lever that restores the old coverage.
- proposed: A 60 s window with 100 ms samples and with 50 ms samples gives the same result (scenario "Window beyond the sample buffer").

### Questions

- [x] Hold-only change that breaks W >= 2 x hold. Decided (coordinator, 2026-12-14; owner-confirmed 2026-12-14): raise the stored W to twice the hold and show it in the status; an explicit pair that breaks the rule is rejected as a whole message.
- [x] Which window choices does the UI offer? Answer: confirmed (owner 2026-12-14): 10, 20 (default), 30, 45 and 60 s, showing only the values at least twice the hold, with the exact stored value kept (as for the hold).
- [x] Relation line. Decided (coordinator, 2026-12-14; owner-confirmed 2026-12-14): it does not include W (it stays threshold and hold; W is shown in the details).

### Seam

Rust unit tests for validation and defaults, golden and negative vectors through core, `ffi` and `wasm`, the simulation for two parents.

## Rule: Old devices keep working: no field means no window setting and the old rule only, and a request may omit it.

### Examples

- proposed (review I2): A baby without `noise_window_ms` in its status is an old baby: the parent shows no window row and sends no `window_ms`; the old baby keeps the old rule only.
- proposed (review I3): A status with `noise_window_ms` 70 000 or a string is read as an old baby; the rest of the status is used and the link stays up.
- proposed: A new baby gets a `set_noise_gate` with only `threshold`: W is unchanged.
- proposed (review I3): A window below twice the **stored** hold in a request without a hold is rejected by the resolver (scenario "Window below twice the stored hold time is rejected"). Dropped: the old-baby request that fails after 11 s (the parent sends none).
- proposed: A stored baby setting from before this change has no W: the baby uses 20 s and writes it with the next change (scenario "Setting stored before this change").

### Questions

None open.

### Seam

Rust unit tests (message and status), sim scenario with a baby of the old status, Kotlin DSL for the parent state.

## Rule: After an alert, 1 s of loud sound within 120 s is re-reported as a continuation, and a sound that lasts the hold is a full alarm.

### Examples

- proposed: Hold 5 s, a cry from 0 to 8 opens the gate at 4.9 with event E1 and the gate turns quiet at 9.9. At t = 50 a sound of 1.2 s starts: the gate opens at 50.9 (1.0 s of loud time since it turned quiet), the parent gets `noise_alert` with event E1 and a re-report marker. The loud time of the first cry does not count.
- proposed: The same alert, a sound of 1.2 s at 12.0: the first re-report is not delayed and opens at 12.9 (scenario "First re-report after the alert is not delayed").
- proposed: The event window is measured by the baby from the last loud sample of the full alarm (here 7.9) to the opening sample. A sound whose loud time reaches 1 s at 127.8 (119.9 s later) is a re-report. One that reaches 1 s at 127.9 or later (120.0 s or more) is not: it reports nothing unless it lasts the hold, and then it opens a new event with a new number.
- proposed: A re-report does not extend the event window: a re-report at 120.0 s whose sound lasts until 121.1 s leaves the window ending at 127.9 s; a sound at 130 s is not a re-report.
- proposed (failure guard, review C1): A cry of 6 s starts at 50 after that alert: re-report at 50.9, and a normal unmarked `noise_alert` at 54.9 when the loud time since the gate turned quiet reaches 5.0 s. A cry of 4.5 s gives only the re-report.
- proposed (review N1): A dense sound of 2 s on / 1.5 s off from t0 after an alert: re-report at t0+0.9, and the full alarm at t0+5.0 (the old rule holds; the loud time alone would reach the hold at t0+7.9). The upgrade is the union, like every opening.
- proposed (failure guard, review C1): A cry of 3 minutes at 60 after a re-report at 50.9 (quiet at 53.1) is not held back by the 30 s limit: the full alarm comes at 64.9.
- proposed (failure guard): A cough of 0.8 s inside the window reports nothing and keeps the gate quiet.
- proposed (failure guard): No alert happened before: a sound of 1 s reports nothing (the hold still applies).
- proposed: 0.9 s of loud time at a quiet gate after an alert reports nothing; 1.0 s reports.
- proposed (review I5): During an outage a re-report counts as a missed sound in the missed-events report; a loud gate from a re-report at link-up is announced as a normal noise event.

### Questions

- [x] Does C only vibrate briefly? Decided (owner 2026-12-14): yes, only a short vibration on the parent (no audio on the speaker, no tone, no new full-screen alert).
- [x] Event window start. Decided (coordinator, 2026-12-14; owner-confirmed 2026-12-14): the last loud sample of that link's full alarm; a re-report does not extend it (review I6).
- [x] Does a re-report stay short for a long cry? Decided (coordinator, review C1; owner-confirmed 2026-12-14): only below the hold; at the hold a normal unmarked full alarm rings every parent.
- [x] Who decides what is a re-report? Decided (coordinator, review I8): only the baby; the parent runs no event window of its own.

### Seam

Rust unit tests of the gate (continuation, boundaries 119.9 s and 120.0 s, the upgrade at the hold), the host simulation with one baby and one parent for the event number, the marker and the missed-events report.

## Rule: A re-report happens at most once per 30 s per link, and a held-back sound is still counted.

### Examples

- proposed: A re-report at 50.9 (event E1), W 30 s. The sound that caused it ended at 51.2, so the gate turns quiet at 53.1. A sound of 2 s at 60.0 to 62.0 is not reported (9.1 s after the last re-report); the gate stays quiet and the loud time stays in the window. A knock of 0.1 s at 80.8 (29.9 s after the re-report) reports nothing; at 80.9 (30.0 s) it opens the gate and the parent gets a second short vibration for E1.
- proposed: The limit is `>=` 30 000 ms; a full alarm is never held back by it.
- proposed (failure guard): A baby that makes a sound of 1.2 s every 20 s for the 120 s of an event window gives at most 4 re-reports, never one per sound.
- proposed: The rate limit is per link: two parents each get their own timing.

### Questions

- [x] Held-back sound. Decided (coordinator, 2026-12-14; owner-confirmed 2026-12-14): it keeps counting and is reported at the first loud sample after the limit.
- [x] How often? Decided (coordinator, review I6; owner-confirmed 2026-12-14): 30 s per link (10 s would buzz about every 10 s all night); a back-off and a cap are under Discarded alternatives.

### Seam

Rust unit tests (limit boundary 29.9 s and 30.0 s with a fake clock), simulation.

## Rule: A short re-report keeps the claim calm; a full alarm rings.

### Examples

- proposed: Parents A and B, both gates opened for E_A and E_B. A acknowledges at 8 s; B's tone and vibration stop (the claim lives 180 s). At 50.9 a short sound returns: both gates re-report with their own event numbers. B feels nothing; A gets one short vibration.
- proposed (review C1): A cry of 6 s starts at 50: the re-report at 50.9 leaves B calm, the full alarm at 54.9 rings B; A, whose event is still running under the 120 s rule, gets a continuation as today.
- proposed: A re-report does not create a new event number, does not start a new missed-events entry and does not restart the parent's alert escalation.
- proposed (failure guard): A re-report on a link whose parent is paused: no alert and no vibration, and the pause-breakthrough counter does not advance (review M6).

### Questions

- [x] Claim calm. Decided (coordinator, review C1; owner-confirmed 2026-12-14): only for the short re-report; the hub's sound span is not stretched, and "a new sound after silence rings" stays as it is (the first draft stretched the span over the event window, so a cry of minutes stayed silent for the safety-net parent; discarded).

### Seam

Hub simulation with two pinned parents and unit tests of the claim span (core).

## Rule: On the parent a re-report is one short vibration and nothing else.

### Examples

- confirmed (owner 2026-12-14): A re-report arrives while an event runs: one short vibration. No tone, no audio on the speaker, no new full-screen alert, no change of the escalation step.
- proposed: The parent can still tap Listen to hear the room; the baby's microphone path follows its gate (open for the tail) as for any opening.
- proposed (review I8): The parent trusts the marker and the baby's event number and runs no event window of its own. Dropped: the parent-side "more than 120 s" example.
- proposed (failure guard): A re-report marker on a `noise_alert` for an event number that is not that of the latest full alarm this parent received: the parent treats it as a normal alert (fails safe, rings).
- proposed (review M5): no vibration while this parent talks (push-to-talk) or listens live.
- proposed (review I7): a web parent shows a visible cue (copy key `webScreens.monitor.rereportCue`, added to the catalogue in task 7.1) and vibrates where the browser has the Vibration API.
- proposed (review M8): an old parent (without the marker) treats the message as a continuation; in a household with a new parent only the old one plays it as a full alarm.
- proposed: Vibration off in the active alert setting: nothing at all (the display shows the event as running).

### Questions

None open.

### Seam

Sim with a parent and a baby core (the parent's effects: one short vibration, no audio or tone effect); a thin Kotlin DSL test that the platform plays one short vibration; Vitest for the web cue.

## Rule: The window is an advanced setting on the baby and in the parent's Sensitivity control, without a warning chip.

### Examples

- proposed (review M8): The copy asks "within how many seconds" and shows neither "window" nor "hold" (key names unchanged); the "More" row has its own key.
- proposed: An old baby shows no window row on the parent.
- proposed: The baby's Settings show "Window" under Advanced with the choices 10, 20, 30, 45, 60 s (default 20 s); the choices below twice the hold are not offered.
- proposed: The parent's Sensitivity control shows "Window" under a "More" row; Undo returns threshold, hold and window together.
- proposed: Window 60 s with hold 1 s shows no "risky" chip (it only adds alerts); the existing "more alerts" hint for hold 1 s stays.
- proposed: "Reset all parents" returns every link's window to the baby's default; a parent with its own window shows the "Own setting" chip.
- proposed: A web baby stores nothing, also not the window.

### Questions

None open (the choices are in the window-value rule).

### Seam

Kotlin DSL over `TestPhones`; Vitest and the web storage tests.
