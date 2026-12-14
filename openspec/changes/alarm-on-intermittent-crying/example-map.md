# Example map

Owner decisions on 2026-12-14 (chat): B + C (see `proposal.md`, "Why"), and C is **only a short vibration** (own message, 2026-12-14). The open owner questions were answered on 2026-12-14 (chat): the false-alarm cost (a smaller default window), the 10.9 s example and the window choices. Examples marked "confirmed" are owner-confirmed; the rest are still the planner's proposal. The questions marked "coordinator decision" (decided by the coordinator, not owner-confirmed) stay as they are: union rule, count restart, raising W, relation line, event window start, held-back sound, claim calm.

Timing convention: the baby takes a level sample every 100 ms; the sample at `t` covers 100 ms; a sample is loud at or above the threshold. "Opens at t" is the time of the sample at which the loud time reaches the needed value (one sample, 100 ms, of tolerance). Numbers were checked by hand against `noise/gate.rs`, `window.rs` and `stretch.rs` on `main`.

Terms (to add to `openspec/glossary/audio-monitoring.md` once confirmed):

- **loud time:** the sum of the time that loud samples cover.
- **window (W):** how far back the loud time is summed; a gate value next to threshold and hold. Default 20 s (owner: smaller default; 20 s is the coordinator's pick), 2 to 60 s, at least twice the hold.
- **event window:** 120 s after the last loud sample of a link's loud gate (the parent's event rule, `NOISE_EVENT_QUIET_MS`); samples that did not open the gate do not extend it.
- **re-report:** a gate opening inside the event window; it is a continuation (same event number) that needs only 1 s of loud time and happens at most once per 10 s per link.

## Rule: The gate turns loud when the old rule or the window rule opens: the loud time within the last W seconds reaches the hold time.

### Examples

- confirmed (owner 2026-12-14): Hold 5 s, W 20 s (the default). A child cries 2 s on, 3 s off from t = 0 (cries at 0 to 2, 5 to 7, 10 to 12). The loud time reaches 5.0 s at t = 10.9 (2 + 2 + 1.0 s into the third cry): the gate turns loud then and the parent gets one noise event. (Today it never alerts. The owner estimated "about 12 s"; the sample arithmetic gives 10.9 s, and the owner confirmed it. All three cries lie inside the 20 s window: 2 + 2 + 1 s = 5 s, the same at W 30 s.)
- proposed: Same pattern, hold 5 s, W 10 s (twice the hold): a 10 s window holds at most 4.0 s of loud time, so it never alerts. A window of twice the hold needs 50 % loud time; the old rule (a stretch without a 2 s pause) does not alert this pattern either.
- proposed: Hold 5 s, W 30 s, a continuous cry from t = 0: the gate turns loud at t = 4.9 (the sample at which 5.0 s is covered), as today. A continuous sound of 4 s does not alert.
- proposed (failure guard): Hold 5 s, W 30 s, a cry of 2 s every 20 s (0 to 2, 20 to 22, 40 to 42): a 30 s window holds at most 4 s of loud time, so it never alerts.
- proposed (failure guard): Hold 5 s, W 30 s, 3 s of cry at 0 to 3 and again at 31 to 34: the first cry has left the window, so it never alerts; the same two cries at 0 to 3 and 25 to 28 alert at t = 26.9.
- proposed (accepted cost, owner 2026-12-14: smaller default window): Hold 5 s, W 20 s (the default), a fan above the threshold for 1 s in every 4 s (25 %, cycles at 0 to 1, 4 to 5, 8 to 9, 12 to 13, 16 to 17): the gate turns loud at t = 16.9, when the loud time reaches 5 s. At W 10 s the same fan never alerts (at most 3 s in 10 s). This is the price of B: the window rule alerts from a duty cycle of hold / W (5 / 20 = 25 %; at the old default of 30 s it was 17 %; the union adds no further alerts). Raising the hold or lowering W to twice the hold (50 %) reduces it.
- proposed (union guard): Hold 5 s, W 30 s, a cry of 2 s on and 1.5 s off from t = 0: it opens at t = 5.0 as today (the old rule opens first; the window rule alone would open at 8.0). No pattern alerts later than today.

### Questions

- [x] Replace or add? Decided (coordinator, 2026-12-14; not owner-confirmed): **union**: the gate turns loud when the existing rule (stretch lasted the hold and loud samples cover half of the last hold) OR the window rule opens, so no pattern ever alerts later than today. "Replace" is under Discarded alternatives in `design.md` (it delays 2 s on / 1.5 s off from 5.0 s to 8.0 s).
- [x] Is the false-alarm cost accepted at the default? Answer (owner 2026-12-14): a smaller default window; 20 s, the coordinator's pick from the offered example (not an exact owner number). At W 20 s and hold 5 s a source that is loud 25 % of the time (5 s in 20 s) alerts, instead of 17 % at 30 s; today it needs 50 % in the last 5 s. The existing "more alerts" hint and the user's two levers (hold up, W down to twice the hold) stay.
- [x] Confirm the 2 s on / 3 s off example at 10.9 s instead of "about 12 s"? Answer: confirmed (owner 2026-12-14).

### Seam

Rust unit tests of `NoiseGate` with a 100 ms sample sequence, and a host simulation scenario (`gs-scenario`) with a cry pattern generator (red first). Not caught: real microphone levels; the emulator gate is not needed.

## Rule: Loud time that led to an opening is not counted again, and everything else about turning quiet stays as it is.

### Examples

- proposed: Hold 5 s, W 30 s, a cry from 0 to 6: the gate turns loud at 4.9 and quiet at 7.9 (2 s after the last loud sample at 5.9). A cry of 2 s at 120 s (after the event window) does not alert, because the 6 s of loud time before the quiet was dropped when the gate turned quiet.
- proposed: Same gate: the audio tail, the heartbeat `loud` flag and the claim span end exactly when they did before (2 s after the last loud sample).
- proposed (failure guard): Changing W from 30 s to 10 s, or the hold from 5 s to 1 s, in a quiet room fires no alert (the next loud sample may open the gate, as for the hold today).
- proposed: A talk-back pause restarts the count (the loud time is cleared), as the hold does today.

### Questions

- [x] Count restart. Decided (coordinator, 2026-12-14; not owner-confirmed): the window count restarts when the gate turns quiet (loud time during the loud state is not needed).

### Seam

Rust unit tests (gate), sim for the tail and the claim span guard.

## Rule: W is a third gate value, 2 to 60 s, at least twice the hold, default 20 s.

### Examples

- proposed: A new baby shows W 20 s; the hold choices stay 1, 2, 3, 5, 10 and 15 s.
- proposed: Hold 5 s with W 10 000 ms is accepted; W 9 000 ms is rejected (whole message). Hold 15 s with W 30 000 ms is accepted; 29 000 ms is rejected.
- proposed: W 60 000 ms is accepted, 60 001 ms is rejected.
- proposed: Stored W 20 s, the parent changes only the hold to 15 s: the core raises W to 30 s (twice the hold) and the status shows 30 s. It never lowers W by itself.
- proposed: Parent A has W 30 s, parent B has W 10 s, hold 5 s for both, the 2 s on / 3 s off pattern: A alerts at 10.9 s, B never (one microphone, two decisions).
- proposed (failure guard): NaN, a string, 1e400, -0.0 and a subnormal in `window_ms` are rejected like the other fields; the link stays up.

### Questions

- [x] Hold-only change that breaks W >= 2 x hold. Decided (coordinator, 2026-12-14; not owner-confirmed): raise the stored W to twice the hold and show it in the status; an explicit pair that breaks the rule is rejected as a whole message.
- [x] Which window choices does the UI offer? Answer: confirmed (owner 2026-12-14): 10, 20 (default), 30, 45 and 60 s, showing only the values at least twice the hold, with the exact stored value kept (as for the hold).
- [x] Relation line. Decided (coordinator, 2026-12-14; not owner-confirmed): it does not include W (it stays threshold and hold; W is shown in the details).

### Seam

Rust unit tests for validation and defaults, golden and negative vectors through core, `ffi` and `wasm`, the simulation for two parents.

## Rule: Old devices keep working: no field means the default 20 s, and a request may omit it.

### Examples

- proposed: A baby without `noise_window_ms` in its status is read as "window unknown" by the parent; the parent shows no window and sends no window.
- proposed: A new baby gets a `set_noise_gate` with only `threshold`: W is unchanged.
- proposed: A parent with a window request to an old baby: the status never carries the window, so the request shows failed after 11 s; no retry (same as the hold on an old baby).
- proposed: A stored baby setting from before this change has no W: the baby uses 20 s and writes it with the next change.

### Questions

None open.

### Seam

Rust unit tests (message and status), sim scenario with a baby of the old status, Kotlin DSL for the parent state.

## Rule: After an alert, 1 s of loud sound within 120 s is re-reported as a continuation.

### Examples

- proposed: Hold 5 s, a cry from 0 to 8 opens the gate at 4.9 with event E1 and the gate turns quiet at 9.9. At t = 50 a sound of 1.2 s starts: the gate opens at 50.9 (1.0 s of loud time since it turned quiet), the parent gets `noise_alert` with event E1 and a re-report marker. The loud time of the first cry does not count.
- proposed: The event window is measured from the last loud sample of the loud gate (here 7.9) to the opening sample. A sound of 1.2 s that opens the gate at 127.8 (119.9 s later) is a re-report. One whose loud time reaches 1 s at 127.9 or later (120.0 s or more) is not: it reports nothing, because the normal rule applies (the hold), and a cry that lasts the hold opens a new event with a new number.
- proposed (failure guard): A cough of 0.8 s inside the window reports nothing and keeps the gate quiet.
- proposed (failure guard): No alert happened before: a sound of 1 s reports nothing (the hold still applies).
- proposed: A sound of 1 s after an alert at a quiet gate that ends exactly at the threshold boundary (0.9 s of loud time) reports nothing; 1.0 s reports.

### Questions

- [x] Does C only vibrate briefly? Decided (owner 2026-12-14): yes, only a short vibration on the parent (no audio on the speaker, no tone, no new full-screen alert).
- [x] Event window start. Decided (coordinator, 2026-12-14; not owner-confirmed): the last loud sample of that link's loud gate (the moment the parent's 120 s rule counts from); a re-report extends it by its own loud samples.

### Seam

Rust unit tests of the gate (continuation, boundaries 119.9 s and 120.0 s), the host simulation with one baby and one parent for the event number and the marker.

## Rule: A re-report happens at most once per 10 s per link, and a held-back sound is still counted.

### Examples

- proposed: A re-report at 50.9 (event E1). The sound that caused it ended at 51.2, so the gate turns quiet at 53.1. A sound of 2 s at 56.0 to 58.0 is not reported (5.1 s after the last re-report); the gate stays quiet and the loud time stays in the window. At 61.0, 10.1 s after the re-report, the next loud sample opens the gate (2 s is already counted) and the parent gets a second short vibration for event E1.
- proposed: A sound whose 1 s of loud time is reached exactly 10.0 s after the last re-report is reported (limit `>=` 10 000 ms); at 9.9 s it is not.
- proposed (failure guard): A baby crying 2 s on, 3 s off for 2 minutes after an alert gives at most one vibration per 10 s (about 12 vibrations), never one per cry.
- proposed: The rate limit is per link: two parents each get their own timing.

### Questions

- [x] Held-back sound. Decided (coordinator, 2026-12-14; not owner-confirmed): it keeps counting and is reported at the first loud sample after the limit.

### Seam

Rust unit tests (limit boundary 10 000 ms with a fake clock), simulation.

## Rule: A re-report keeps the event number and the claim calm.

### Examples

- proposed: Parents A and B, both gates opened for E_A and E_B. A acknowledges at 8 s; B's tone and vibration stop (the claim lives 180 s). At 50.9 the sound returns: both gates re-report with their own event numbers E_A and E_B. B feels nothing; A gets one short vibration.
- proposed: The same, but 130 s after the last loud sample: the sound is a new event for both links (new numbers); B is within the claim (it lives 180 s) and stays silent only under the existing claim rule for the same sound; a sound after every gate was quiet rings (existing scenario "a new sound after silence rings").
- proposed: A re-report does not create a new event number, does not start a new missed-events entry and does not restart the parent's alert escalation.
- proposed (failure guard): A re-report on a link whose parent is paused: the pause rules apply as for any noise report (no alert).

### Questions

- [x] Claim calm. Decided (coordinator, 2026-12-14; not owner-confirmed): the hub sound span lasts until the event windows of all links have run out, so a sound inside 120 s no longer rings the silenced parent as "a new sound".

### Seam

Hub simulation with two pinned parents and unit tests of the claim span (core).

## Rule: On the parent a re-report is one short vibration and nothing else.

### Examples

- confirmed (owner 2026-12-14): A re-report arrives while an event runs: one short vibration. No tone, no audio on the speaker, no new full-screen alert, no change of the escalation step.
- proposed: The parent can still tap Listen to hear the room; the baby's microphone path follows its gate (open for the tail) as for any opening.
- proposed: A re-report for an event the parent has already ended (more than 120 s) is not sent as a re-report; it is a new event with the full alert.
- proposed (failure guard): A re-report marker on a `noise_alert` for an unknown event number: the parent treats it as a normal alert (fails safe, rings).
- proposed: Vibration off in the active alert setting: nothing at all (the display shows the event as running).

### Questions

None open.

### Seam

Sim with a parent and a baby core (the parent's effects: one short vibration, no audio or tone effect); a thin Kotlin DSL test that the platform plays one short vibration.

## Rule: The window is an advanced setting on the baby and in the parent's Sensitivity control, without a warning chip.

### Examples

- proposed: The baby's Settings show "Window" under Advanced with the choices 10, 20, 30, 45, 60 s (default 20 s); the choices below twice the hold are not offered.
- proposed: The parent's Sensitivity control shows "Window" under a "More" row; Undo returns threshold, hold and window together.
- proposed: Window 60 s with hold 1 s shows no "risky" chip (it only adds alerts); the existing "more alerts" hint for hold 1 s stays.
- proposed: "Reset all parents" returns every link's window to the baby's default; a parent with its own window shows the "Own setting" chip.
- proposed: A web baby stores nothing, also not the window.

### Questions

None open (the choices are in the window-value rule).

### Seam

Kotlin DSL over `TestPhones`; Vitest and the web storage tests.
