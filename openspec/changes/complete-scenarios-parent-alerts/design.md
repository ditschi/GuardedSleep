# Design

## Context

The audit of 2026-12-03 compared the `parent-alerts` requirements that no other open change modifies with the code on `main` (commit 7779e936). The owner decided the divergences on 2026-12-04 (`example-map.md`). Most scenarios restate built behaviour and need markers; code changes come from the decisions: the Stop choice with a confirmed stop for the whole event (1, answers A, D, E), a pause that stops a running alert (2), one end-of-event rule in the core (3) and the pause restart rules (5). The owner's answers of 2026-12-04 (A to K) are folded in; `redesign-calm-ui` vocabulary is used ("Pause noise alerts", "Vibrate only"). The work runs at four seams: core Rust tests and `gs-scenario`, the Kotlin acceptance DSL over `TestPhones`, JUnit/Robolectric in `apps/android/platform`, and Vitest for the web parent model.

## Goals / Non-Goals

**Goals:**

- Every scenario of the touched requirements has exact values and a test with a `spec: parent-alerts/<slug>` marker.
- Each owner decision is built or pinned by a red test first.
- The platform (Android and web) keeps no end-of-event rule of its own.

**Non-Goals:**

- Requirements other changes own (see the proposal), the speaker-only route (`alpha-field-test-feedback` 6.8) and `audio-monitoring`.
- New features beyond the Stop choice dialog: no new setting, no new screen.

## Decisions

### D1 One end-of-event rule in the core (owner decision 3, open sub-question)

Today the core ends an event after 120 000 ms without a loud report (`NOISE_EVENT_QUIET_MS`), while `NoiseTracker` on Android (and `noise-tracker.ts` on the web) additionally joins noise up to `NOISE_EVENT_JOIN_MS` = 120 s after the end to the old event, silently, with no full-screen alert and no new escalation count. The main spec's "New noise within 2 minutes after an event ended SHALL continue that event" describes the platform reading and contradicts the core and "Escalation acknowledgment" (a new event restarts the count).

How the platform learns the core's decision:

- A: the core adds a `continued` flag to `LinkEvent::NoiseAlert`, a `NoiseEnded` event when its housekeeping ends the event, and a `NoiseRestarted` event when a snooze ends in noise; the platform's `NoiseTracker` is removed and `ParentModel` only follows these.
  - Pros: one rule, testable in the simulation; removes the duplicate Kotlin and TypeScript trackers and the second "still loud" threshold (D-PA-10); the end of the event reaches the UI at the core's time.
  - Cons: changes the binding surface (`api.txt`, `core.d.ts`, vectors); events cross the FFI per noise alert (a bool and two empty events, negligible).
  - Recommendation: adopt.
- B: keep `NoiseTracker`, only delete the join window.
  - Pros: smallest diff; no binding change.
  - Cons: two implementations of the end rule stay and can drift again; contradicts "one rule in the core".

Open question for the Critical Reviewer: does the core get a **join window** (a short stretch after the end in which noise still continues the event)?

- A: no window. An event ends at 120 000 ms after its last loud report; noise at or after that starts a new event (full alert, new escalation count).
  - Pros: simplest; matches the escalation rule and the owner's "one end-of-event rule"; every noise after two quiet minutes wakes the parent fully, which is the safe side for a baby monitor.
  - Cons: a baby who fusses with a pause of 2 to 4 minutes now alerts fully a second time (louder night, more wake-ups).
  - Recommendation: adopt (the examples of rule 2 assume it).
- B: the core joins noise within a window of N seconds after the end (the Android rule moved into the core, N = 120).
  - Pros: keeps today's Android behaviour for the parent.
  - Cons: a second duration next to the 2-minute quiet rule; a noise 3 minutes after the last loud report would continue silently, i.e. no full alert for noise the parent has not heard for 3 minutes; the escalation count and the platform's "continued" disagree unless the core also keeps the escalation state through the window.
  - Recommendation: reject unless the reviewer sees a night-time argument for it.

A reviewer decision for B rewrites the examples of rule 2 and the spec text before slice 4 starts.

**Critical review verdict (coordinator, 2026-12-04): join window A (none) is confirmed.** The core already ends an event after 120 000 ms of quiet (`noise_event.rs` `on_noise_alert` and `noise_housekeeping`, `peer_messages.rs` `on_peer_heartbeat`), so no second duration is needed.

Core API sketch (D1-A, complete):

- `LinkEvent::NoiseAlert { continued: bool, .. }`: `continued == false` implies the previous event has ended (the 120 000 ms case: the alert at exactly 120 000 ms is a new event even if housekeeping has not run yet).
- `LinkEvent::NoiseEnded { last_loud_ms }`: emitted when housekeeping ends a quiet event and when a restart finds the noise quiet. `ParentModel` computes `quiet.sinceWall` from `last_loud_ms`.
- `LinkEvent::NoiseRestarted`: emitted when a snooze ends (or is cleared) while the last loud report is at most 13 000 ms old; the full alert starts at once.
- `restart_snoozed_noise_event` takes `out` (it must push these events) and emits `NoiseEnded` when the event is quiet.
- The flag and the two events change the binding surface once, in slice 4.
- Stop and pause inputs (owner answer A): `Link::stop_noise_event()` sets the core's `event_stopped` state for the current event, acknowledges the escalation and is cleared only by `NoiseEnded` or a new event; `LinkEvent::NoiseAlert { continued, stopped }` carries the flag so the platform stays silent without a flag of its own. `Link::snooze_for(minutes)` takes an enum of 5, 10 or 30 minutes (other values are refused in the core), computes the end from the core's `now`, and also acknowledges the running event; `set_snooze(end)` stays for the restore after a restart. A pause never sets `event_stopped`: when it ends in noise within 13 000 ms the core emits `NoiseRestarted`, a new event that rings (answer B).
- The platform keeps one `eventActive` flag set from these events and from the local paths `onTest`, `onEscalated`, `playsBackToSound` and `restartsQuietAfterTalk`; the probe path stays outside it.

Hidden shift: until now the platform ended events from remote audio levels against `threshold()`. The core ends them from the heartbeat's `loud` flag (every 10 s) and ignores heartbeats while a talk's noise pause is active (`heartbeat_is_loud`). A loud heartbeat therefore extends the event, and the end can come up to one heartbeat interval later than before. The example "A loud heartbeat extends the event" (confirmed by the owner, answer K: except during a talk's noise pause, pinned by an edge example) and a core test pin it.

### D2 Stop opens a choice; a confirmed stop is a core flag the next alert cannot clear (decision 1, answers A, D, E)

Tapping Stop sound or Stop vibration opens a dialog (D8) and stops nothing. "Stop for this event" is a core state (`event_stopped`, D1) that is cleared only when the event ends (`NoiseEnded`) or a new event starts; no alert, loud heartbeat or escalation timer clears it. Options for what a stop means:

- A (owner, answer A): choice dialog: pause for 5, 10 or 30 minutes (preselected, 10 minutes by planner assumption) or a confirmed "Stop for this event".
  - Pros: the parent decides how long; the permanent stop is guarded by a warning and a second confirmation; no hidden re-arm.
  - Cons: two taps more at night; a confirmed stop can leave a crying baby unheard for the rest of the event (the warning says so).
  - Recommendation: adopt (owner decision).
- B: stop at once for the event (the earlier example map).
- C: stop at once and re-arm after 10 minutes (the planner's earlier recommendation).

"Permanent" means the rest of the current event, not until monitoring stops (planner assumption, open question Q18 for the owner). Stop vibration follows the same rules (answer E); in "Vibrate only" a completed choice acknowledges the event, so the escalation timer stops; cancelling the dialog acknowledges nothing and the timer keeps running. The web client implements the same per-event rule and the same dialog (answer D); its `parent-model.ts` today follows the Android model.

### D3 A pause acts on the running event (decision 2)

`ParentModel.snooze` (copy: "Pause noise alerts") mutes the audio, stops the haptic loop and closes the full-screen alert through the existing sink in the same call, and calls the core's `snooze_for`. The notification of the running event is not part of the decision and stays as it is. From a running alert the pause is started in the Stop choice dialog; the tile offers the same 5, 10 and 30 minutes.

### D4 Pause end window and the two thresholds (decision 6, answer F)

The core restarts a paused event when the pause ends and the last loud report is at most `NOISE_RECENT_MS` + the heartbeat interval old (13 000 ms by default). The platform's `STILL_LOUD_MS` (3 s) is a second threshold for the same decision. With D1-A the core's `NoiseRestarted` event is the only trigger and `STILL_LOUD_MS` is deleted. With D1-B the platform constant would have to be derived from the heartbeat interval; this is one more reason for D1-A.

### D5 Pause clock (decision 5)

`SnoozeState` already runs on the elapsed clock while the app lives (`start`, `isActive`); the stored value is a wall-clock end. `restore` already drops a past end but does not clear the stored value, and `RunEffects.snoozeEnded` clears it only when a snooze ends in a run. The slice clears the stored value in `restore` when the end has passed, and pins the three examples. No new storage.

### D6 Gain wording (decision 4)

The spec text says "the system alarm volume stays the ceiling" while `LibWebRtcMediaEngine.setPlaybackGainPct` allows 0 to 200 %. The text now reads: the system alarm volume is the base level, the gain scales it by 0 to 200 % (default 100 %). Discarded: capping the gain at 100 % (the owner chose to keep the boost for quiet rooms, decision 4).

### D7 Process kill and reboot (decision 7)

`MonitorService.onStartCommand` returns `START_STICKY`, so the system restarts the service after a kill; `ensureRun` then resumes from the stored pairing. No boot receiver exists; the slice adds a manifest test so none appears unnoticed. A boot start is `DEFERRED` beyond alpha (backlog entry if it is not there yet).

### D8 Stop choice dialog: contract, ids and copy (answers A, D, E)

State lives in the contract layer (`UiContract.kt`; the web store mirrors it): `StopChoiceState { open, kind: Sound | Vibration, step: Choice | Warning, minutes: 5 | 10 | 30 (default 10), option: Pause | StopEvent (default Pause) }`. The UI renders it and sends `snoozeFor(minutes)` or `stopNoiseEvent()` to the platform controller, which calls the core; the UI keeps no rule. Stable test ids (snake_case, shared Android and web): `alert_stop_sound` and `alert_stop_vibration` (openers, `alert_stop_sound` exists), `stop_choice_dialog`, `stop_choice_option_pause`, `stop_choice_option_stop_event`, `stop_choice_minutes_5`, `stop_choice_minutes_10`, `stop_choice_minutes_30`, `stop_choice_confirm`, `stop_choice_cancel`, `stop_event_warning`, `stop_event_confirm`, `stop_event_back`. New copy in `locales/en.json` (master) and the 20 catalogues, group `alert.stopChoice` and `alert.stopEvent`; the warning and both confirm labels are tagged `critical`: `stopChoice.title` "Stop the alert?", `stopChoice.pauseOption` "Pause noise alerts", `stopChoice.pauseHelp` "Connection and battery alerts still come.", `stopChoice.stopEventOption` "Stop for this event", `stopChoice.stopEventHelp` "No sound or vibration until this noise ends.", `stopChoice.confirm` "Continue", `stopChoice.cancel` "Cancel", `stopEvent.warningTitle` "Stop for this event?", `stopEvent.warningBody` "No sound or vibration will play for the rest of this noise event, even if the crying continues.", `stopEvent.confirm` "Stop for this event", `stopEvent.back` "Back". The minute labels reuse `snooze.minutes`; "Sound stopped" and "Vibration stopped" reuse `alert.soundStopped` and `alert.vibrationStopped`. The 5-minute option also joins the existing pause tile (no new key).

### Scenario identity under MODIFIED

`openspec validate` refuses a MODIFIED block that drops a scenario, so the four MODIFIED requirements keep every existing scenario title ("Baby fusses again after a minute", "Headphones connected with "Speaker only"", "Phone on silent", "App killed by the system").

## Risks / Trade-offs

- **`redesign-calm-ui` renames "Snooze" to "Pause noise alerts" (10 or 30 min)** and ADDs "Pause scope" and "Pause end time and expiry" (scenario "Pause survives a restart"). This change MODIFIES the main requirement "Snooze" (5, 10 or 30 minutes; the header must match the main spec) in the new vocabulary and ADDs "Pause stops a running alert", "Pause end" and "Stored pause time after a restart". Overlap is dropped (owner answer C): the scenario "Remaining snooze after a restart" went; its values move to calm-ui's "Pause survives a restart". Whichever change archives second rebases on the archived text (task 0.3); calm-ui's "Pause noise alerts" text must read 5, 10 or 30 minutes.
- **`alpha-field-test-feedback` ADDs the scenario "Headphones connected with "Speaker only""** under "Speaker only reaches the speaker", while the main spec keeps the same title under "Alert output and gain". `openspec validate` refuses a MODIFIED block that drops a scenario, so this change keeps it, takes no marker for it (#138 has merged that code), and task 0.3 asks `alpha-field-test-feedback` to rename its scenario to "Alert tones on the speaker with headphones", so the title exists once.
- **Mixed versions after D1-A.** The new core events change the binding surface; Android and web ship together with the core, so no old-client case exists.
- **More full alerts at night (D1)**: the persona trade-off above. Mitigation: the escalation count and pause are unchanged.
- **A confirmed stop can leave a crying baby unheard for the rest of the event** (D2). Mitigation: the warning and the second confirmation; the default option is the pause, which comes back; connection and battery alarms are untouched.
- **Two more taps at night** to stop an alert (answer A); the pause is preselected so one confirm is enough.
- **Guard tests that pass at once.** Several new tests pin built behaviour (DND channels, gain range, markers). They are reported as guards, not as red; a guard that fails is a new divergence and goes to the owner before any code change.

## Left out (not decided by the owner, so not specified here)

- D-PA-7: the 4 s vibration continues through quiet stretches until the event ends; the spec's "while the event is not stopped" is unchanged, no scenario.
- Escalation acknowledgment (`Escalation acknowledgment` is out of scope, other changes modify it): a completed choice (pause or confirmed stop) acknowledges the event, cancelling acknowledges nothing; the requirement's wording "Stop sound or Stop vibration ... SHALL acknowledge" is read that way.
- D-PA-3: the escalation message shows `afterMs / 60 000` rounded down, at least 1; low impact.
- A readiness item for a missing Do Not Disturb bypass (D-PA-8 was a false finding: `AndroidReadinessEnv.dndBypassAllowed()` already checks it) and a real-device scenario "silent phone with Do Not Disturb on" (needs the emulator gate or a manual check).
- A warning when the user swipes the notification away or revokes the notification permission, and a restart after a reboot (decision 7 says none in alpha).
- Owner decision 6 literally says "for the connection alarm"; owner answer F confirms it applies to the end of a pause. The connection alarm's own timing belongs to `link-supervision` (levels and thresholds, 90 s / 180 s).
- Decision 7 reads "restarts via the notification"; this change specifies the service restart with the notification shown again (planner reading, not separately confirmed).

## Critical review

Mandatory (AGENTS.md section 6: the change alters a core concept, the end-of-event rule). Answered: D1 join window A confirmed; core API completed and the hidden shift named (D1). Owner answers of 2026-12-04: A (Stop choice: pause 5, 10, 30 minutes or a confirmed stop for the event, no re-arm), B (a pause that ends in noise after Stop rings as a new event), C (`redesign-calm-ui` vocabulary, overlapping scenarios dropped), D (the web gets the same dialog and per-event rule), E (Stop vibration follows the same rules), F (13 s means the alert starts at once if the last loud report is at most 13 s old), G (channels bypass Do Not Disturb, ringer mode untouched), K (a loud heartbeat extends the event, except during a talk's noise pause). Open for the owner: Q17 (10 minutes preselected) and Q18 ("permanent" means the rest of the event). The Critical Reviewer reads the new stop state and the dialog (D2, D8) before slice 4 starts.

## ATDD alignment review (`059-design-atdd`)

Pending until the tasks are final; run before archiving.

## Discarded alternatives

- D1 B (keep the trackers, delete the join window only): rejected, two end rules remain.
- D1 join window in the core: rejected unless the reviewer decides otherwise (see D1).
- D2 B (clear Stop sound on any alert): rejected, that is today's bug.
- Stop at once for the event (no dialog) and re-arm after 10 minutes: replaced by the owner's choice dialog (answer A).
- Platform-held "stopped" flag and platform timers for the pause: rejected, safety logic lives once in the core (AGENTS.md section 5.1).
- D6 cap at 100 %: rejected by the owner.
- A boot receiver for monitoring after a reboot: out of alpha (decision 7).
- Mapping the DND-bypass readiness item here: it belongs to `Readiness check`, which `redesign-calm-ui` and `alpha-field-test-feedback` modify.
