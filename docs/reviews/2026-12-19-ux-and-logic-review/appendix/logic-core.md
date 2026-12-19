# Logic review of the GuardedSleep core (read-only)

Scope: noise gate, noise event and alert chain, pause, soft window, listen, talk-back, link-loss levels, BabyHub claim and missed-events log. Read: `crates/guardedsleep-core/src/{noise,link,hub,talk}`, specs `parent-alerts`, `audio-monitoring`, `link-supervision`, change `parent-adjusts-sensitivity/design.md`.

Method: reading only. No builds, no tests, no sim runs. Confidence "verified" means I followed the full code path. "Plausible" means the pieces are read but I did not trace every caller or run a scenario.

Not verified (honest list):

- hub/grace.rs, hub/places.rs, hub/manage.rs, hub/invite.rs, talk/arbiter.rs, link/state.rs were not read. The parent-manager, pairing and connection-status specs were not compared.
- sim scenarios and the `spec:` test markers were not checked. "No test" below always means "I did not look".
- Android platform code was read only where named (ListenState, Policy, LinkConfigFactory).

## Summary table

| ID    | Sev                                        | One line                                                                                                           |
| ----- | ------------------------------------------ | ------------------------------------------------------------------------------------------------------------------ |
| L1    | IMPORTANT (CRITICAL for affected settings) | `STILL_LOUD_MS` 13 s is tuned for a 5 s heartbeat, but the heartbeat is user-settable to 15 s                      |
| L2    | IMPORTANT                                  | A reaction is sticky for the whole noise event (up to the 120 s quiet rule); a renewed cry within it can be silent |
| L3    | IMPORTANT                                  | Listen auto-acknowledges every new event for up to 60 min, with a platform-side timer                              |
| L4    | IMPORTANT                                  | A pause has six end rules and two kinds of end (soft window or not); the end time is unpredictable                 |
| L5    | IMPORTANT                                  | Delayed channels (sound after 30/60 s) never start if the baby is quiet at that moment                             |
| L6    | IMPORTANT                                  | Ack caps link-loss at level 2 for 5 min: the loudest alarm stage is silenced by one tap                            |
| L7    | IMPORTANT                                  | A denied or failed talk restarts the alert from step 0 with a new start time                                       |
| L8    | IMPORTANT                                  | Claim hides events from other parents with no record on their side (design D8, accepted)                           |
| L9    | MINOR                                      | Restore after restart: pause quiet rule counts from the restart                                                    |
| L10   | MINOR                                      | Config `validate()` does not range-check `noise_hold_ms`; gate-request path does                                   |
| L11   | MINOR                                      | Stale docs: "the hub's single noise gate" while gates are per link                                                 |
| L12   | MINOR                                      | Missed-events log capped at 128 per link, "complete" flag is the only signal of loss                               |
| K1-K6 | KISS                                       | Simplification proposals, see the end                                                                              |

## L1 - STILL_LOUD_MS versus a long heartbeat

Severity: IMPORTANT, becomes CRITICAL for a parent who chose a 10 to 15 s heartbeat.
Confidence: plausible. I read the constants and each consumer, but ran no scenario at a 15 s heartbeat.

Evidence:

- `link/constants.rs:137` `STILL_LOUD_MS = 13_000`, sized for the 5 s default heartbeat.
- `link/config.rs` `validate_timing`: heartbeat accepted 5 to 15 s. `device-setup/spec.md:901` and `LinkConfigFactory.kt:51` make it a user setting in Advanced.
- `link/loud_accumulator.rs:30-36`: a gap between two loud reports above `STILL_LOUD_MS` counts nothing.
- `link/alert_sequence.rs` around 344, 434, 479: `start_due_channels` returns early when `now - last_loud > STILL_LOUD_MS`. `SequenceClock` and re-alerts count only still-loud time.

Scenario: heartbeat 15 s, the baby screams for 10 minutes while the parent has paused for 30 min. Loud reports arrive every 15 s, so every gap is above 13 s. Breakthrough (60 s of loud within 120 s) never accumulates. The quiet rule cannot end the pause either, because loud reports keep arriving. The parent hears nothing until the pause duration ends. With a 10 s heartbeat one late report breaks the accumulation the same way. Expected: the baby's loud state is judged by the report rhythm, not by a fixed 13 s.

Fix direction: derive `STILL_LOUD` from the configured heartbeat (for example 2 x interval + 3 s), or clamp the heartbeat to 5 to 8 s, or drop the setting (see K4). Add a sim scenario at 15 s.

## L2 - A reaction is sticky for the whole event

Severity: IMPORTANT. Confidence: plausible (spec text read, `alert_housekeeping` filter read, the callers of a continued event not fully traced).

Evidence:

- `reacted() = acked || pause_acked || talk_covered`. `alert_housekeeping` skips `reacted()` events.
- `noise_event.rs:63-88` `on_noise_alert`: a report within the running event only calls `note_loud`. No re-arming of any alert.
- `on_set_listen(false)` drops only the talk cover. It does not clear `acked`.
- Quiet rule: an event ends after 120 s without loud (`NOISE_EVENT_QUIET_MS`).

Scenario: the baby cries, the parent taps Listen, the baby calms, the parent stops Listen after 30 s, the baby cries again 60 s later. This is the same event and it is reacted, so no tone, no vibration, no full-screen alert. The spec's "one short vibration for a continued event" does not appear in this path (I did not find it; check the callers of `on_noise_alert`).

Expected by a tired parent: "I stopped listening, so I am watching again". Actual: silent for up to 120 s of quiet plus any ongoing noise.

Fix direction: end the reaction when its cause ends (Listen off, pause ended, talk over) and treat the next loud report after a quiet gap above a short value (say 20 s) as a new event; or shorten `NOISE_EVENT_QUIET_MS` for reacted events. One rule: "a reaction lasts while you are doing it, plus a short grace".

## L3 - Listen acknowledges every new event, 60 min

Severity: IMPORTANT (a parent falling asleep while listening). Confidence: verified for the core, plausible for the platform timer.

Evidence:

- `noise_event.rs` `start_event`: `acked: listen_intent && !test && !covered`.
- `openspec/specs/audio-monitoring/spec.md` (Listen mode, around 123-159): listen stops after 60 min.
- `platform/.../config/Policy.kt:27` `LISTEN_MAX_MS = 60 min`, `link/ListenState.kt`: the timer lives in the platform. This sits against AGENTS.md section 5.1 ("safety logic once in the core; platform timers are bugs"). Here the 60 min decides whether the alarms are suppressed.

Scenario: the parent starts Listen at the monitor and falls asleep. The baby wakes up crying hard for 20 min. All events are `acked`, so there is no tone, no vibration, no full-screen alert. Only the listen-level audio plays.

Fix direction: Listen must not acknowledge by default. At most it dampens the first alert stage; breakthrough or a loud-level rule should still ring. Move the 60 min limit into the core, or cut it (30 min?) with a clear "listening ends in 5 min" notice.

## L4 - Pause: six end rules, two end kinds

Severity: IMPORTANT (unpredictable). Confidence: verified (`noise_event.rs` `pause_housekeeping`, `end_pause`, `restart_paused_noise_event`; spec "Pause noise alerts").

Ends: (1) duration (default 10 min, max 30), (2) quiet 2 min after the last loud, (3) breakthrough 60 s loud within 120 s, (4) link loss at level 1 or higher, (5) End button, (6) Undo (8 s or 30 s). Only the Quiet end opens the soft window (10 min); Duration and Breakthrough restart as a soft alert without a window. The window then needs 20 s loud within 60 s for sound, but vibration is forced on.

Scenarios:

- A pause set on the monitor with no event running ends after any short noise plus 2 min of quiet, not at the time shown.
- A 20 s Wi-Fi blip ends a deliberate 30-min pause (rule 4) and the parent gets a link alarm they did not expect.
- Pause ended by Quiet gives a gentle window; pause ended by Duration gives a different one. The parent cannot predict which.

Fix direction: see K2. One rule: a pause runs its time and ends; during it only breakthrough rings; the end always opens the same soft state.

## L5 - Delayed channels need still-loud at the due time

Severity: IMPORTANT. Confidence: verified in `alert_sequence.rs` (`start_due_channels`), plausible on the user impact.

Scenario: "vibrate first, sound after 60 s". The baby cries 40 s, then is quiet 15 s, then cries again. At the due time (60 s) the last loud report is more than 13 s old, so sound never starts for this event; only vibration happened. The next cry is part of the same event (L2) and continues without a sound. Soft alerts force vibration on even if the parent turned it off, and have 20 s of silence at the start.

Fix direction: a delayed channel starts at the next loud report after its due time, or the accumulated loud time (not "is loud right now") decides. State the rule in one UI sentence.

## L6 - Ack caps link loss at level 2

Severity: IMPORTANT. Confidence: verified (`escalation.rs`: ack gives `natural.min(2)` for `ACK_MS` 5 min).

Scenario: the link has been down 3 min, level 3 (loudest) is due, the parent taps acknowledge once. Level 3 is not reached for 5 min, though the parent only said "I saw it". If the parent then falls asleep, the one tap has silenced the last escalation stage, and the link may still be down. After 5 min the level jumps back to the natural level, which is a sudden loud alarm with no warning.

Fix direction: ack should reset the clock of the stage (snooze), not cap. Or ack applies only to level 1 and 2 and level 3 always rings. Decide once and put it in the spec as one sentence.

## L7 - Denied talk restarts the alert

Severity: IMPORTANT. Confidence: plausible (`talk_flow.rs` `press_talk`, `end_parent_talk`, `after_talk`, `drop_talk_cover`, `noise_event.rs` `drop_talk_cover`).

Evidence: `press_talk` sets `talk_covered` and `talked` on the running event before the baby has granted. If the baby denies (budget, trust, rate) the path goes through `drop_talk_cover`, which restarts the alert from step 0 with `started = now`.

Scenario: the baby is crying, the parent presses talk, the request is denied as `budget`. The alert starts over from step 0: the delays (sound after 60 s) restart, volume steps restart, the parent who just reacted gets a fresh alert with no explanation. Also: for the time between press and denial (up to 3 s `TALK_ANSWER_TIMEOUT_MS`) the event is covered, so no alert would ring.

Fix direction: set the cover on the grant, not on the press; on denial keep the event as it was (do not restart from step 0).

## L8 - Claim hides events from the other parent (D8)

Severity: IMPORTANT by design, accepted in the change (D8: "the calm parent is protected only by its own setting").
Confidence: verified (`hub/claim.rs`, `hub/mod.rs:778`).

Mechanics: `mute_under_claim` stops the alert of a link whose gate opens while another parent's claim lives (up to `CLAIM_TTL_MS` 180 s, as long as the sound span lasts). Nothing is sent and nothing is logged for that link. The muted parent never learns the event happened (the comment says so: "nothing is sent and nothing is logged"), and the missed-events log for that link does not contain it either, because `alerts.note` runs after `mute_under_claim` and only for a `Loud` change, which was removed.

Scenario: parent A claims ("I am going"), then is delayed or falls asleep on the way. Parent B's gate opens at 90 s: no alert, no log. If A never reaches the baby, B finds out nothing from the app. The claim ends with `NoiseClaimEnded` only for links that were "told", and a muted link is not in `told` in every case (`tell_claim` only tells links whose gate is open and not muted: `open_event` excludes muted).

Fix direction: a muted link should still get a non-ringing notice ("A is going"), and the claim should end when A has not reached the baby (no listen or talk from A within N s). At minimum log the muted event in B's missed log.

## L9 - Restore after restart

Severity: MINOR. Confidence: plausible. `on_restore_pause` clamps the stored end to now + 30 min and `last_loud` is not stored, so the 2 min quiet rule starts counting at the restart. A pause restored at the restart ends after at most 2 min of silence even when the baby cried just before. Low impact, but the pause the parent sees (time left) is not what the quiet rule will do. Falls away if L4 is simplified.

## L10 - Hold not validated in config

Severity: MINOR. Confidence: verified. `link/config.rs` `validate()` range-checks the threshold but not `noise_hold_ms`; `validate_gate_params` in `noise/` and the gate-request path check both (hold 1 to 15 s). A bad stored config can produce a gate with an out-of-range hold on first start. Fix: one validator for both.

## L11 - Stale doc comments

Severity: MINOR. `link/hub_gate.rs` `apply_hub_gate` and the head comment say "the hub's single noise gate"; `hub/gate.rs` and `hub/mod.rs` `run_gate` implement one `LinkGate` per link (change `parent-adjusts-sensitivity`). Misleading for the next reader of a safety path. Fix: update the comments (and check whether the spec text in `audio-monitoring` still says "the hub's gate").

## L12 - Missed-events log cap

Severity: MINOR. Confidence: verified. `ALERT_LOG_CAP = 128` per link and in the hub log; a dropped entry sets `complete=false`. A long outage with a noisy baby reports a count capped at 128 with `complete: false`. The UI must say "at least 128"; I did not check the UI.

## What I checked and found sound (no finding)

- Gate: loud only after the full hold and half the hold covered by loud samples; release 2 s after the last loud sample; `set_params` keeps the loud state, so a threshold change during an alert does not drop or restart the event (verified in `noise/gate.rs`).
- Audio tail: open = last loud + max(tail, 2 s), cap 180 s after quiet. The link drop during a hold does not leave the gate stuck loud (the gate restarts on the link restart; plausible, not traced with a test).
- Alert while reconnecting: the noise event keeps running on the parent side, the missed-events report covers the outage. Plausible.
- Pause plus link loss: link loss at level 1 ends the pause (by design, see L4); the alarm itself is not suppressed. Verified.
- Ack by parent A while parent B is paused: links are independent except the claim, so B's pause does not hide anything from A and A's ack does not end B's pause. The claim only mutes B if B's gate opens after the claim (L8). Verified by reading `hub/claim.rs`; I did not run a scenario.
- Gate request rate limits and the pending, applied, failed states look consistent (read `gate_request.rs`; not tested).

## KISS proposals

K1. One reaction rule (fixes L2, L3, L7): a reaction (Pause, Listen, talk, claim) silences the alert while it lasts and for a short grace (about 20 s). After that the next loud report after a quiet gap is a new alert. Drop the sticky `acked` flag and the talk cover special case.

K2. One pause rule (fixes L4, L9): a pause has a time. During it only breakthrough rings. When the time ends or breakthrough happens, the same soft state starts. Remove "ends on quiet" (or make it the only rule and drop the fixed duration) and remove "ends on link loss at level 1" (keep the link alarm separate; it is a different safety question and should ring regardless). Two end kinds with different soft window behaviour should become one.

K3. Soft window: one concept, "after a pause: 10 min of gentle alerts". Decide whether it is worth a separate 20 s of loud within 60 s rule; it is the third loudness accumulator after breakthrough and `LEVEL1`.

K4. Heartbeat setting 5 to 15 s: remove from Advanced (fix at 5 s, or two choices) and set `STILL_LOUD` from it. Removes L1 entirely and one special case in every timing test.

K5. Move the Listen 60 min limit into the core clock (consistent with section 5.1) or drop the limit and show the active state clearly.

K6. Timers in play on one night: `STILL_LOUD` 13 s, `RELEASE` 2 s, `LEVEL1` 20 s, `LEVEL3` 180 s, `alarm_after` 60 s, `ACK` 300 s, pause 10/30 min, undo 8/30 s, breakthrough 60/120 s, soft 20/60 s and 10 min, quiet 120 s, claim 180 s, volume step 20 s, listen 60 min, talk 30 s/90 s per 10 min. That is about 20 timers for a feature a tired person must predict. Merge into three user-visible ideas: "alert escalates in steps", "I reacted, quiet for a while", "pause".

## Suggested order of work

1. L1 (derive STILL_LOUD or fix the heartbeat) with a sim scenario: smallest change, removes a silent-failure class.
2. L3 and L6: both are "one tap silences a safety stage"; decide the policy, then spec and test.
3. L2 and L7 via K1.
4. L4 via K2 together with the UX redesign of pause.
5. L8: a notice for the muted parent.
6. L10 and L11: trivial cleanups.
