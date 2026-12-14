# Design

## Context

The noise gate (`crates/guardedsleep-core/src/noise/`) opens on a loud sample when the noisy **stretch** has lasted the hold and the loud samples cover half of the last hold time (`gate.rs` `has_held`). A stretch ends after `RELEASE_MS` (2 000 ms) without a loud sample; on that expiry the gate also clears its window. So a pause of 2 s or more resets everything, and the sound that follows needs the full hold again. The same 2 s ends the loud state. The parent's event lasts until 120 s without a loud report (`NOISE_EVENT_QUIET_MS`) and treats a second `noise_alert` inside it as a continuation. Measurements: `alarm-timing-verified.md` (probe tests) and the analysis `analyse-alarm-timing.md` (session notes; the numbers are restated in the example map).

`parent-adjusts-sensitivity` (active, slice 11 of 13) gives each parent link its own gate values (threshold, hold, later tail), a request message `set_noise_gate`, a `DeviceStatus` carrying them, per-link event numbers and the claim replay. This change builds on it.

## Goals / Non-Goals

**Goals:**

- Intermittent crying (2 s on, 3 s off) alerts at the default hold, in the core, once, for both platforms.
- A short cry after an alert reaches the parent as a quiet continuation.
- One new number for the user (W) and two new fixed numbers: the 1 s loud time of a re-report and the 30 s minimum gap between re-reports (120 s and 2 s exist).

**Non-Goals:**

- Release time, audio tail, parent event length, claim lifetime, room-activity line, pause breakthrough rule; presets; including W in the "relation" line; a risky chip for W.

## Decisions

### D1: The window rule is added to the existing rule (union)

Coordinator decision, 2026-12-14 (not owner-confirmed). The gate turns loud on a loud sample when the existing rule opens (`has_held`: the noisy stretch lasted the hold and the loud samples cover half of the last hold time) OR when the loud time in the last W seconds reaches the hold. `window.rs` keeps entries for W instead of the hold. The stretch stays for turning quiet and for the old rule. No pattern alerts later than today.

- Pros: no case gets slower (2 s on / 1.5 s off stays at 5.0 s); intermittent crying alerts (2 s on / 3 s off at 10.9 s). A continuous cry opens 100 ms **earlier** than today (4.9 s, because the window rule counts the sample at which 5.0 s is covered; today `lasted >= hold` is true at 5.0 s), so "no case changes" is false for it and the golden traces change.
- Cons: two rules to state, test and mutate; background that is loud 25 % of the time (hold / W = 5 / 20 at the defaults) now alerts at the defaults (fan, TV), more false alarms; the scenarios "Occasional knocks", "Talking with natural pauses" and "Crying after a long noisy background" get new values or stay as guards.
- Recommendation: this one (owner decision B as amended by the coordinator). The false-alarm cost stays an owner question.

### D2: W is a third gate value, per link, like the hold

`GateParams` gains `window`, `LinkConfig` gains `window_ms`, per-parent gates and the baby default carry it, `set_noise_gate` gets an optional `window_ms`, `DeviceStatus` an optional `noise_window_ms`. "Applied" compares only the fields the request carried. The baby persists it per pairing (the Android store gets a field; an old stored setting without it uses 20 000 ms; the web baby stores nothing).

Validation has two layers, because the stored-value rules need link state that the parser does not have:

- `validate_gate_params` stays pure (threshold, hold, and now the window): it checks the ranges (window 2 000 to 60 000 ms, constants `MIN_NOISE_WINDOW_MS` and `MAX_NOISE_WINDOW_MS` next to the hold constants) and, when a request carries both hold and window, the pair rule (window at least twice the hold). The parser uses it.
- One `resolve_gate_change(stored, request)` in the link config applies the stored-value rules for a local change and for a remote request alike: a window below twice the **stored** hold is rejected, and a hold-only change that breaks the rule raises the stored window (D3). No second range check exists anywhere else.
- `device_status.rs` parses `noise_window_ms` within 2 000 to 60 000 ms. A value that is out of range or of the wrong type is **ignored** (the field counts as missing, so the parent treats the baby as an old baby and shows no window setting); the status as a whole is never rejected (cf. the `MIN_NOISE_THRESHOLD` comment). A window below twice the status's own hold is accepted and shown as reported.

- Pros: reuses everything the owner already decided for the hold; per parent different windows work without new code paths; the stored rules have a place that has the state.
- Cons: the status and the message grow; a third value in "Reset all parents", the "Own setting" chip and Undo; two validation steps to keep in line (both covered by red tests, task 2.1).
- Recommendation: this one.

### D3: Range and the constraint W at least twice the hold

Range 2 000 to 60 000 ms (the lower bound follows from W >= 2 x hold >= 2 s, so the range check is the constraint plus a maximum), default 20 000 ms (valid up to hold 10 s; a hold above 10 s raises the stored window, see the hold-only rule). The constraint stays (coordinator decision, review M7): W at twice the hold is the documented lever that restores the old coverage (50 % loud time). Handling of a violation:

- A request that carries hold and window and breaks the rule, or a window below twice the stored hold (`resolve_gate_change`, D2): reject the whole message, nothing changes (like every other invalid value).
- A request or a local change that raises the hold above W / 2 and carries no window: raise the stored W to twice the hold and show it in the status. W is never lowered by the core.

Options: (a) reject everything that breaks the rule; (b) clamp silently on the gate and keep the stored W; (c) raise the stored W on a hold-only change, reject explicit pairs (this design).

- Pros of (c): a hold-only request never fails (the parent just changes the hold); the status tells what is true; the stored value is what the gate uses.
- Cons of (c): a hold change can move W; Undo must carry all three values.
- Pros of (a): simplest to specify. Cons: "hold 15" fails for no visible reason when W was 20.
- Pros of (b): no stored change. Cons: the shown value lies.
- Recommendation: (c). Asked in the map.

### D4: When the count restarts, what the stretch expiry no longer does, and how the window is stored

The loud time of the window is cleared when the gate turns quiet and when a talk restarts the hold (`restart_hold`); the loud time that led to an opening is therefore not used for the next opening. **The stretch expiry no longer clears the window**: today `gate.rs` (lines 98 to 104, `if expired { stretch.end(); window.clear(); }`) ends the stretch and clears the history after 2 s without a loud sample, which would make the whole change do nothing for 2 s on / 3 s off. The expiry ends the stretch only; the old rule keeps its own view, **coverage over the last hold only** (`Window::push(entry, hold)` prunes by hold), and the window rule keeps the sum over W as a second view. If the old rule summed over W, it would open more often than today (coverage would count the whole window); a test covers this (task 1.1, scenario "Old rule coverage stays within the last hold time"). A re-report's loud state keeps counting for the upgrade to a full alarm (D6).

The window is bounded by time (W), not by an entry count: the loud time is stored as coalesced runs (or per-100 ms buckets), so a sample rate of 16 ms, 50 ms or 100 ms gives the same window and a 60 s window never shrinks silently (today `MAX_WINDOW_ENTRIES` is 512, one entry per sample, which breaks at 640 entries of 100 ms). A change of W prunes at the next sample. A unit test covers a 60 s window with 100 ms and with 50 ms samples.

- Pros: simple state; no leftover loud time that would open the gate at the first sample; the old rule's coverage is unchanged.
- Cons: counting restarts when the gate closes, so intermittent crying after an alert depends on the re-report (1 s) and on a new full alarm when the loud time since the last quiet reaches the hold again; two views of the loud time in one gate.
- Recommendation: this one. Asked in the map (restart at quiet).

### D5: Turning quiet, the tail and the claim span stay as they are

The stretch, `RELEASE_MS`, `is_expired` and `on_quiet_sample` keep their meaning: the gate turns quiet 2 s after the last loud sample. Only `has_held` changes. The heartbeat `loud` flag, the audio tail and the claim span therefore end at the same moments as before.

- Pros: a small diff in the alert chain; the earlier rejection of a longer release (`noise-hold-and-audio-tail` D1) stays respected.
- Cons: with 2 s on / 3 s off the gate opens and closes in every pause once alerted (the parent's event stays running; C limits the re-reports to one per 30 s per link, and a new full alarm comes whenever the loud time since the last quiet reaches the hold).
- Recommendation: this one.

### D6: Re-report is an early, short, rate-limited opening with the same event number

While a link's **event window** is open (120 s from the last loud sample of a loud state that is a full alarm, reusing `NOISE_EVENT_QUIET_MS`; **re-reports do not extend it**, only the loud samples of a full alarm do), the gate opens when the loud time since it turned quiet (within W) reaches 1 s instead of the hold. The opening is a **re-report**: a continuation that reuses the link's event number (the number of its latest full alarm; no new `seq`, so gates with equal settings do not drift apart) and sends a `noise_alert` with the re-report marker.

- **It stays short only while it is short (coordinator decision, C1).** The loud time keeps counting through the re-report's loud state. The upgrade uses the same union as every opening (D1): it fires when either the old rule holds (`has_held`: the stretch lasted the hold and loud samples cover at least half of the last hold) or the loud time since the gate turned quiet reaches the hold, whichever comes first (a dense sound of 2 s on / 1.5 s off after an alert upgrades at 5.0 s as today, not at 7.9 s). Then the baby sends a normal, **unmarked** `noise_alert`: a full alarm, a new sound that rings every parent, including one silenced by another parent's claim, exactly as a gate opening after silence does today (D8). The limit below never holds a full alarm back. So a sound that lasts the hold inside the event window always alarms, however long it lasts.
- **Minimum gap: 30 s per link** between re-reports (a new named constant, `REREPORT_MIN_GAP_MS`; it is not `QUIET_RATE_MS`; review I6: 10 s would buzz about every 10 s all night). `>=` 30 000 ms is allowed. A held-back sound keeps counting and opens the gate at the first loud sample after the limit, or as a full alarm when the loud time reaches the hold.
- **Only the baby decides what is a re-report** (review I8): the event window is measured on the baby from the last loud sample of the full alarm's loud state. The parent runs no event window of its own for re-reports (the parent's own 120 s rule counts from its last loud report and ends about 2 s later; two clocks would disagree at the boundary).
- **During an outage** (no trusted link) a re-report counts as a missed sound in the missed-events report (count, maximum level, offset; review I5), and a loud gate from a re-report at link-up is announced as a normal noise event (fail safe, the parent never saw the event).
- **Event number:** the baby's per-link counter (`seq`), carried on every `noise_alert`; a re-report carries the number of that link's latest full alarm.

- Pros: reuses the continuation path and the event numbers; no timers on the platform; boundaries are testable with a fake clock; a long cry always ends in a full alarm.
- Cons: the audio path follows the gate (the tail opens), so a few seconds of audio leave the baby device although the parent only vibrates (the parent can tap Listen); one more state per link (the loud time keeps counting through a re-report).
- Recommendation: this one.

Discarded: a separate "pre-alert" message type (a new wire path for the same thing); a longer window than 120 s (a fourth number); reporting every short sound (alarm fatigue).

### D7: The parent plays one short vibration for a re-report (owner decision)

`noise_alert` gets an optional `reopen: true` (name to be fixed in the spec step). The parent core trusts the marker and the baby's event number and, when the number is that of the latest full alarm it received from this baby, emits one short vibration effect and nothing else: no audio, no tone, no new full-screen alert, no escalation step. A number it does not know (none received, or a different one) is treated as a **new sound**: a normal alert, a full alarm (fail safe). A re-report does not feed the pause-breakthrough counter (review M6: `note_pause_loud` is not called for it), and a paused parent gets no alert from it. No vibration is played while this parent is talking (push-to-talk) or listening live, because the room is already audible (review M5).

The **web parent** shows a short visible cue for a re-report (review I7): a banner line or status chip that uses a copy key in `locales/en.json` (`webScreens.monitor.rereportCue`; the key is added to the catalogue in task 7.1, not now) and vibrates where the Vibration API exists (not on iOS Safari and most desktop browsers). Without the cue the web parent would get no signal at all. An older parent ignores the unknown field and treats the message as an ordinary continuation (short vibration and audio resuming), which is acceptable; in a household with an old and a new parent the old one gets every re-report as a full alarm (audio resumes; review M8), which the release notes say.

- Pros: matches the owner's "only a short vibration"; a whimper does not play sound at night; the web parent is not left blind.
- Cons: a new optional wire field; old parents behave slightly differently; a new copy key.
- Recommendation: this one (owner decision 2026-12-14 for the vibration; coordinator decisions for the rest).

### D8: A short re-report keeps the claim calm; a full alarm rings

Coordinator decision (C1). Today a gate opening after silence is "a new sound and rings" for a parent silenced by the other's claim (scenario "A new sound after silence rings" of `parent-adjusts-sensitivity`). That scenario **stays as it is** and the hub's sound span is not stretched (the first draft kept it alive for the whole event window, which let a cry of minutes stay silent for the parent who was the safety net). Only a marked re-report raises no alert effect for a link whose alert a live claim has silenced (its state stays `NoiseAckedElsewhere`); the parent that acknowledged gets its one short vibration. A full alarm (the upgrade fires on the union of `has_held` and the loud time, D6), also the one that upgrades a re-report's loud state, is a new sound for the claim and rings every parent. So D8 applies only to short re-reports. The hub treats the upgrade as the start of a new sound although the gate was already loud, so its qualifier in task 4.3 is a guard scenario, not a change of the old one.

- Pros: the owner's "claim stays calm" for a whimper; the second parent stays the safety net for a real cry.
- Cons: the upgrade needs its own state in the hub (a re-report's span is separate from a full alarm's span).
- Recommendation: this one. Asked in the map.

### D9: No risky chip and no relation for W

A larger window or a smaller hold only adds alerts; the chip exists to protect against deafness (`is_risky_gate`). The hold-1-s hint ("more alerts") stays. The relation line (more, same, less sensitive) stays threshold and hold; W is shown in the details. A small W is impossible (W >= 2 x hold).

- Pros: no new warning vocabulary; fewer locale keys.
- Cons: the relation line does not say that the other parent has W 10 s and you have 60 s.
- Recommendation: this one. Asked in the map.

### D10: Where the setting lives

Advanced on the baby (choices 10, 20 (default), 30, 45, 60 s, limited to the values at least twice the hold, exact value kept), and under "More" in the parent's Sensitivity control; web the same with the same testTags (`gate_window_*`). Copy only in `locales/*.json`; the user-facing copy asks "within how many seconds" and never says "window" or "hold" (review M8, plain status copy; the key names stay `window*`); no warning keys, one hint line, a key for the "More" row label and one for the web re-report cue; none of the keys is tagged `critical`. An old baby (no window in its status) gets no window row on the parent at all.

- Pros: advanced only; the default works for most.
- Cons: users who never open Advanced get the 20 s default; that is the intended default (owner: smaller than 30 s).
- Recommendation: this one. Asked in the map (the list of choices).

### D11: Sequencing and the WIP limit

`docs/backlog.md` "In progress" is full (three changes plus the owner exception for `parent-adjusts-sensitivity`). This change is recorded there as **next, not started**; it begins when `parent-adjusts-sensitivity` is archived (so the protocol message gets `window_ms` once), without a new exception. The documents can be reviewed now and the example map confirmed in parallel.

- Pros: no second protocol revision; no conflicts in `link/config.rs`, `hub/gate.rs`, `protocol/device_status.rs`.
- Cons: the gap stays open for as long as `parent-adjusts-sensitivity` takes.
- Recommendation: this one.

## Risks / Trade-offs

- **False alarms** (D1): a source that is loud 25 % of the time alerts at the defaults (hold 5 s, W 20 s). Levers: hold up, W down to twice the hold, threshold. Accepted by the owner's decision B; recorded in `docs/concept/threat-model.md` (task 7.2). The alert chain's other guards (pause breakthrough, room activity) are unchanged.
- **Buzzing** (D6): the 30 s minimum gap and the event window (re-reports do not extend it) bound it to at most 4 re-reports per event window per link; a fan at 25 % duty alerts once and then vibrates at most 4 times per 120 s after each full alarm, not all night. A back-off or a cap per event is possible in a later change.
- **Repeated full alarms** (D6): intermittent crying after an alert gives a new full alarm each time the loud time since the last quiet reaches the hold. That is the safety choice (C1); the parent's pause and Quiet settings are the lever.
- **Existing traces and vectors change** (bless, review by hand), and `Talking with natural pauses`, `Occasional knocks`, `Crying after a long noisy background` need new values (this change's modified requirement).
- **Mutation testing:** the new boundaries (W at twice the hold, 119.9 s and 120.0 s, 10.0 s, 1.0 s) are listed in the tasks so `just mutants` has tests that kill them.
- **Old devices:** an old baby has no window rule: the parent shows no window setting and sends none, and the old baby keeps the old rule only; an old parent ignores the re-report marker (D7) and gets every re-report as a full alarm.

## Discarded alternatives

- **Release equal to hold** (a longer close delay): rejected before in `noise-hold-and-audio-tail` D1 and in the analysis; two knocks within 5 s would add up to an alarm, Quiet would come later and the heartbeat, the claim span and the audio length would change for every user.
- **A leaky bucket instead of a window** (a counter that fills while loud and drains while quiet): needs no buffer, but there is no hard W to explain and the duty-cycle figure (25 % at the defaults) becomes a rate pair; rejected for explainability.
- **The window replaces the half-coverage rule** (one rule, simpler to explain and test): rejected by the coordinator because it delays 2 s on / 1.5 s off from 5.0 s to 7.9 s (loud samples 0.0 to 1.9, 3.5 to 5.4 and 7.0 to 7.9 add up to 5.0 s at 7.9).
- **A fixed W (no setting):** simplest, but one value cannot fit a fan and a quiet child; the owner asked for an adjustable value.
- **Default W 30 s** (first draft): a source that is loud 17 % of the time (5 s in 30 s) would alert. Rejected by the owner on 2026-12-14 for a smaller default, because of fewer false alarms from a fan or a TV; 20 s (25 %) is the coordinator's pick, not an exact owner number. Intermittent crying still alerts: 2 s on / 3 s off opens at 10.9 s at W 20 s as at 30 s.
- **W below twice the hold:** a window shorter than twice the hold asks for more than 50 % loud time, which is stricter than today's rule and would make alerts rarer, against the goal; the constraint costs nothing.
- **The hub's sound span stays alive through the whole event window (first D8):** a cry of minutes would stay silent for the parent silenced by the other's claim and give the acknowledging parent only one vibration. Rejected by the coordinator (review C1); a full alarm now rings every parent.
- **A re-report that never upgrades (first D6):** a sustained cry inside the event window would produce only the marked re-report, never today's hold-based continuation. Rejected (C1).
- **Minimum gap 10 s (first D6):** about 12 vibrations in 2 minutes; rejected for alarm fatigue (review I6) in favour of 30 s. Not picked, possible later: a back-off per event (10, 30, 60, 120 s), a cap of N vibrations per event, a gap derived from the hold (loud time = max(1 s, hold / 5)).
- **Re-reports extend the event window (first D6):** the event would never end under a fan; rejected, only a full alarm's loud samples extend it.
- **The parent runs its own 120 s window for re-reports:** two clocks that disagree by about 2 s at the boundary; rejected, the baby decides (review I8).
- **Only reject W above 60 s and let the gate use the larger of W and twice the hold (review M7):** fewer rejected messages, but the stored and shown value would differ from the one the gate uses; kept W >= 2 x hold.

## Review answers (2026-12-14)

Critical Review of PR #357. One line per finding; the changes are in this design, the delta specs, the example map and the tasks.

- **C1:** D6 and D8 rewritten: a re-report stays short only while the loud time since the gate turned quiet is below the hold; at the hold the baby sends a normal, unmarked `noise_alert` that rings every parent, also the claim-silenced one; D8 (claim calm) applies only to short re-reports and the hub span is not stretched; new scenarios (sustained cry, silenced parent rings, a cry of minutes, full alarm not held back by the limit); the first D6 and D8 are under Discarded alternatives. Coordinator decision.
- **N1:** D6, D8, the requirement "A sustained sound after an alert is a full alarm", task 3.2a and the scenario "Dense sound after an alert upgrades as today": the upgrade from a re-report is the union of `has_held` and the loud time reaching the hold, not the loud time alone (dense sound: re-report at t0+0.9 s, full alarm at t0+5.0 s instead of t0+7.9 s). Mutation boundary on both sides of `has_held`.
- **N-minor:** the full alarm "rings B; A, whose event is still running under the parent's 120 s rule, gets a continuation as today" in `audio-monitoring` and `parent-alerts` (A is not rung again).
- **I1:** the scenario "Loud time is not counted again" uses a cry at 130 s (the event window of the cry 0 to 6 s ends at 125.9 s); the map says the same.
- **I2:** an old baby (no `noise_window_ms`): the parent shows no window setting and sends none, the old baby keeps the old rule only; "an older baby uses 20 s" is gone from the proposal, the link-supervision scenario and the map; 20 s stays only as the default of the baby's own stored setting. Coordinator decision.
- **I3:** D2 splits the pure `validate_gate_params` (ranges, the pair when both are carried) from `resolve_gate_change(stored, request)` (stored-hold rule, hold-only raise); the status parse accepts 2 000 to 60 000 ms and otherwise ignores the field (old baby), never rejecting the status (exception: a number JSON cannot hold, such as 1e400, fails the JSON parse of the whole status; accepted, the status comes from the paired device); tasks 2.1 and 2.2 updated. Coordinator decision.
- **I4:** D4 and task 1.2 remove the window clear at stretch expiry (`gate.rs` lines 98 to 104) and keep the old rule's coverage over the last hold only; new scenarios "Stretch expiry keeps the loud time" and "Old rule coverage stays within the last hold time" (0.5 s on / 1.5 s off opens at 18.4 s, not 8.4 s) with an explicit test in task 1.1.
- **I5:** D6, the spec and a scenario: a re-report with no trusted link counts as a missed sound (count, maximum level, offset), and a loud gate from a re-report at link-up is announced as a normal noise event. Coordinator decision.
- **I6:** minimum gap per link 30 s instead of 10 s; re-reports do not extend the event window, only the loud samples of a full alarm; every number and scenario recomputed (at most 4 re-reports per event window per link); a back-off and a cap are under Discarded alternatives. Coordinator decision.
- **I7:** D7, `parent-alerts` and task 6.2: the web parent shows a visible cue (copy key `webScreens.monitor.rereportCue`, added in task 7.1) and vibrates where the Vibration API exists; new scenario "Web parent sees a cue". Coordinator decision.
- **I8:** D6 and D7: only the baby decides what is a re-report; the parent trusts the marker and the baby's event number (`seq`, the per-link counter on every `noise_alert`) and runs no event window of its own; an unknown number (not that of the latest full alarm received from this baby) is a new sound, a full alarm. Coordinator decision.
- **M1:** D1 and the scenario "Continuous cry opens at the hold time" say that a continuous cry opens at 4.9 s, 100 ms earlier than today's 5.0 s, and that the golden traces change.
- **M2:** "8.0" is "7.9" in the map, the scenario "Dense sound opens as today (union)" and the discarded alternative (loud samples 0.0 to 1.9, 3.5 to 5.4, 7.0 to 7.9).
- **M3:** task references fixed (Risks to task 7.2, D8 to task 4.3); the proposal says two new numbers (1 s and 30 s).
- **M4:** every map example without a scenario now has one (paused parent, "Reset all parents" and "Own setting" chip, web baby stores nothing, stored setting without W, NaN / 1e400 / -0.0 / subnormal vectors, event ended more than 120 s ago, first re-report after the alert) or was dropped (the parent-side "more than 120 s" example and the old-baby request that fails after 11 s).
- **M5:** D7 and a scenario: no vibration while this parent is talking (push-to-talk) or listening live. Coordinator decision.
- **M6:** D7 and a scenario: re-reports do not feed the pause-breakthrough counter. Coordinator decision.
- **M7:** W >= 2 x hold stays (D3, one line: it is the documented lever that restores the old coverage); the sample buffer is bounded by time with coalesced runs (D4, task 1.2). Coordinator decision.
- **M8:** the copy asks "within how many seconds" and never says window or hold (key names unchanged); the "More" row label gets its own key; an old parent in a mixed household gets every re-report as a full alarm (D7, release notes). Coordinator decision.
- **Implementation finding (slice 1):** a loud sample after a quiet one counts at most 100 ms for the loud-time rule only (otherwise a lone knock after a 1.8 s gap in the samples counted a second and opened a short hold). The old rule's coverage is untouched: each run keeps `covered` (uncapped, as on main) for `loud_cover` and `counted` (capped) for the window sum. Throttled-tab scenario: twice per second with every second sample loud opens at 5 s as on main; at one sample per second the 2 s release ends every stretch, so main never opens there either.
