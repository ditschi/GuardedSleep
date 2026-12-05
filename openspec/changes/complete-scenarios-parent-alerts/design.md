# Design

## Context

The audit of 2026-12-03 compared the `parent-alerts` requirements that no other open change modifies with the code on `main` (commit 7779e936). The owner decided the divergences on 2026-12-04 (`example-map.md`). Most scenarios restate built behaviour and need markers; the code change that remains comes from decision 3 (one end-of-event rule in the core). On 2026-12-04 the owner also decided to redesign how parents quiet alerts, alert styles and escalation; everything that redesign touches moved to `rework-noise-alerting` (see "Left out"), and this change keeps only the uncontested scenario completion. The work runs at four seams: core Rust tests and `gs-scenario`, the Kotlin acceptance DSL over `TestPhones`, JUnit/Robolectric in `apps/android/platform`, and Vitest for the web parent model.

## Goals / Non-Goals

**Goals:**

- Every scenario of the touched requirements has exact values and a test with a `spec: parent-alerts/<slug>` marker.
- Each remaining owner decision is built or pinned by a red test first.
- The platform (Android and web) keeps no end-of-event rule of its own.

**Non-Goals:**

- Requirements other changes own (see the proposal), the speaker-only route (`alpha-field-test-feedback` 6.8) and `audio-monitoring`.
- New features: no new setting, no new screen, no stop or pause behaviour (`rework-noise-alerting`).

## Decisions

### D1 One end-of-event rule in the core (owner decision 3, open sub-question)

Today the core ends an event after 120 000 ms without a loud report (`NOISE_EVENT_QUIET_MS`), while `NoiseTracker` on Android (and `noise-tracker.ts` on the web) additionally joins noise up to `NOISE_EVENT_JOIN_MS` = 120 s after the end to the old event, silently, with no full-screen alert and no new escalation count. The main spec's "New noise within 2 minutes after an event ended SHALL continue that event" describes the platform reading and contradicts the core and "Escalation acknowledgment" (a new event restarts the count).

How the platform learns the core's decision:

- A: the core adds a `continued` flag to `LinkEvent::NoiseAlert` and a `NoiseEnded` event when its housekeeping ends the event; the platform's `NoiseTracker` is removed and `ParentModel` only follows these.
  - Pros: one rule, testable in the simulation; removes the duplicate Kotlin and TypeScript trackers; the end of the event reaches the UI at the core's time.
  - Cons: changes the binding surface (`api.txt`, `core.d.ts`, vectors); events cross the FFI per noise alert (a bool and one small event, negligible).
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

A reviewer decision for B rewrites the examples of rule 2 and the spec text before slice 2 starts.

**Critical review verdict (coordinator, 2026-12-04): join window A (none) is confirmed.** The core already ends an event after 120 000 ms of quiet (`noise_event.rs` `on_noise_alert` and `noise_housekeeping`, `peer_messages.rs` `on_peer_heartbeat`), so no second duration is needed.

Core API sketch (D1-A):

- `LinkEvent::NoiseAlert { continued: bool, .. }`: `continued == false` implies the previous event has ended (the 120 000 ms case: the alert at exactly 120 000 ms is a new event even if housekeeping has not run yet).
- `LinkEvent::NoiseEnded { last_loud_ms }`: emitted when housekeeping ends a quiet event. `ParentModel` computes `quiet.sinceWall` from `last_loud_ms`.
- The flag and the event change the binding surface once, in slice 2.
- The platform keeps one `eventActive` flag set from these events and from the local paths `onTest`, `onEscalated`, `playsBackToSound` and `restartsQuietAfterTalk`; the probe path stays outside it. Stop, pause and the restart of a paused event are not part of this change (`rework-noise-alerting`).

Hidden shift: until now the platform ended events from remote audio levels against `threshold()`. The core ends them from the heartbeat's `loud` flag (every 10 s) and ignores heartbeats while a talk's noise pause is active (`heartbeat_is_loud`). A loud heartbeat therefore extends the event, and the end can come up to one heartbeat interval later than before. The example "A loud heartbeat extends the event" (confirmed by the owner, answer K: except during a talk's noise pause, pinned by an edge example) and a core test pin it.

### D2 Gain wording (decision 4)

The spec text says "the system alarm volume stays the ceiling" while `LibWebRtcMediaEngine.setPlaybackGainPct` allows 0 to 200 %. The text now reads: the system alarm volume is the base level, the gain scales it by 0 to 200 % (default 100 %). Discarded: capping the gain at 100 % (the owner chose to keep the boost for quiet rooms, decision 4).

### D3 Process kill and reboot (decision 7)

`MonitorService.onStartCommand` returns `START_STICKY`, so the system restarts the service after a kill; `ensureRun` then resumes from the stored pairing. No boot receiver exists; the slice adds a manifest test so none appears unnoticed. A boot start is `DEFERRED` beyond alpha (backlog entry if it is not there yet).

### Scenario identity under MODIFIED

`openspec validate` refuses a MODIFIED block that drops a scenario, so the four MODIFIED requirements keep every existing scenario title ("Baby fusses again after a minute", "Headphones connected with "Speaker only"", "Phone on silent", "App killed by the system").

## Risks / Trade-offs

- **`alpha-field-test-feedback` ADDs the scenario "Headphones connected with "Speaker only""** under "Speaker only reaches the speaker", while the main spec keeps the same title under "Alert output and gain". `openspec validate` refuses a MODIFIED block that drops a scenario, so this change keeps it, takes no marker for it (#138 has merged that code), and task 0.3 asks `alpha-field-test-feedback` to rename its scenario to "Alert tones on the speaker with headphones", so the title exists once.
- **Overlap with `rework-noise-alerting`.** It rewrites the stop, pause and alert-style behaviour that the main spec still describes (for example the main-spec requirement "Snooze" and the sentence on "Stop sound" kept in "Noise event lifecycle"). Whichever change archives second rebases on the archived text (task 0.3).
- **Mixed versions after D1-A.** The new core event and flag change the binding surface; Android and web ship together with the core, so no old-client case exists.
- **More full alerts at night (D1)**: a parent who relied on the quiet continuation of an event 2 to 4 minutes after it ended now gets a full alert for that noise. Mitigation: the escalation count is unchanged.
- **Guard tests that pass at once.** Several new tests pin built behaviour (DND channels, gain range, markers). They are reported as guards, not as red; a guard that fails is a new divergence and goes to the owner before any code change.

## Left out (not decided by the owner, so not specified here)

- D-PA-7: the 4 s vibration continues through quiet stretches until the event ends; the spec's "while the event is not stopped" is unchanged, no scenario.
- D-PA-3: the escalation message shows `afterMs / 60 000` rounded down, at least 1; low impact.
- A readiness item for a missing Do Not Disturb bypass (D-PA-8 was a false finding: `AndroidReadinessEnv.dndBypassAllowed()` already checks it) and a real-device scenario "silent phone with Do Not Disturb on" (needs the emulator gate or a manual check).
- A warning when the user swipes the notification away or revokes the notification permission, and a restart after a reboot (decision 7 says none in alpha).
- Stop sound and Stop vibration open a choice (dialog, "Pause noise alerts" for 5, 10 or 30 minutes, 10 preselected, "Stop for this event"), cancelling the choice, Stop vibration following the same rules, and the web dialog (owner decision 1, answers A, D, E): moved to `rework-noise-alerting` (owner 2026-12-04).
- "Stop for this event": the warning and second confirmation, it lasting for the event, it ending with the event, the core `stop_noise_event` input and `stopped` flag on the alert event, and the stop after an escalation: moved to `rework-noise-alerting` (owner 2026-12-04).
- Pause stops a running alert (owner decision 2), the pause lengths 5, 10 and 30 minutes, "Pause during a running event", "Pause after an escalation", and the core input `snooze_for`: moved to `rework-noise-alerting` (owner 2026-12-04).
- Pause end including the 13 s rule (owner decision 6, answer F): "Pause runs out", the two scenarios on ending a pause while noise lasts or after it stopped, "Pause from Stop ends in noise", the core event `NoiseRestarted`, and deleting the platform `STILL_LOUD_MS`: moved to `rework-noise-alerting` (owner 2026-12-04).
- Stored pause time after a restart (owner decision 5): "Expired pause after a restart (failure)", "Wall clock changes during a pause", the pause clock rules: moved to `rework-noise-alerting` (owner 2026-12-04).
- The MODIFIED requirement "Snooze" and its scenarios on a snooze ending in noise and on the pause lengths: moved to `rework-noise-alerting` (owner 2026-12-04).
- Escalated sound uses the Sound style's volume (owner decision 8) and its scenario "Escalated sound at the chosen gain"; alert style, discreet and escalation requirements and examples generally: moved to `rework-noise-alerting` (owner 2026-12-04).
- Escalation acknowledgment by a completed stop or pause choice: moved to `rework-noise-alerting` (owner 2026-12-04).
- The new locale keys `alert.stopChoice.*` and `alert.stopEvent.*` (11 keys) and the test ids of the stop dialog (`stop_choice_*`, `stop_event_*`): moved to `rework-noise-alerting` (owner 2026-12-04).
- Decision 7 reads "restarts via the notification"; this change specifies the service restart with the notification shown again (planner reading, not separately confirmed).

## Critical review

Mandatory (AGENTS.md section 6: the change alters a core concept, the end-of-event rule). Answered: D1 join window A confirmed; core API completed and the hidden shift named (D1). Owner answers of 2026-12-04 that remain here: C (`redesign-calm-ui` vocabulary), G (channels bypass Do Not Disturb, ringer mode untouched), K (a loud heartbeat extends the event, except during a talk's noise pause).

Critical Reviewer on D1 (2026-12-05): approved with changes. Each finding and the planner's answer:

- CRITICAL 1, silent event drops: `restart_snoozed_noise_event` clears a quiet snoozed event without any event, so a platform flag cleared only by `NoiseEnded` could stay set. Answer: every `event = None` goes through one helper `end_event(out)` that emits `NoiseEnded`. The loud snooze restart keeps the event running (no `NoiseEnded`); the platform's local snooze-end path stays until `rework-noise-alerting` replaces snooze.
- CRITICAL 2, expired event revived: `on_peer_heartbeat` sets `last_loud` on an event already 120 000 ms quiet when housekeeping has not run (Doze time jump), and `on_noise_alert` replaces an expired event without an end. Answer: one `NoiseEvent::expired(now)` predicate used by the heartbeat, the alert and housekeeping; replacing an expired event emits `NoiseEnded` right before the new `NoiseAlert { continued: false }`. Red tests: a loud heartbeat at 125 s with no tick since 0 s; an alert at exactly 120 000 ms with no tick.
- CRITICAL 3, platform restart mid-event: a new `ParentModel` starts with the flag clear while the core event runs, so the next alert has `continued == true`. Answer: every non-probe `NoiseAlert` sets `eventActive`; `continued` only chooses new versus continued (the new-event path resets the escalation and the noise start). `reset()` clears the flag. Red test in slice 3: flag clear, first alert `continued == true`.
- IMPORTANT 4, threshold and clocks: the event end follows the core's threshold (`peer_status.noise_threshold`, else the config); the platform's `threshold()` leaves this path and `onRemoteLevel` feeds only the level meter. `NoiseEnded` carries `ended_ms` next to `last_loud_ms`, so the platform computes the quiet start as `wall - (ended_ms - last_loud_ms)` without mixing clocks. A probe alert carries `continued` = an event is running; probes never start one.
- IMPORTANT 5 and 6: `onEscalated` keeps its event guard; snoozed alerts carry `continued` too.
- Compatibility with `rework-noise-alerting` (recommended): adopted to avoid a second binding break: `NoiseAlert { event_id, continued, .. }` and `NoiseEnded { event_id, last_loud_ms, ended_ms, reacted }`, `reacted = acked || snooze_acked`; `event_id` counts up per link. The later change renames and drops `snooze_acked`.
- MINOR 7: a core test that a heartbeat with `rms` hidden and `loud == true` extends the event. MINOR 8 and 9 noted: an event still ends 120 s after the last loud report during link loss (the platform's `CONNECTED` guard stays); an end can only come later, never earlier.
- Bindings: one `just api-snapshot`; traces and vectors that serialise `LinkEvent` blessed and read by hand; every Kotlin and TypeScript `when`/`switch` over `LinkEvent` handles `NoiseEnded`.

## ATDD alignment review (`059-design-atdd`)

Run on 2026-12-05 after slice 6: changes requested. Each finding and the planner's answer:

- Slices 5 and 6 unticked while their tests were committed: ticked after the seam commit; the gain seam `playbackGainFactor` was the only green step, every other slice 5 and 6 test passed as a guard.
- "Gain changed during an event" proved without a running event: the test now starts a noise event before it sets 50 % and asserts factor 0.5 with the event kept.
- "Phone on silent" proves the noise playout's alarm usage by a source scan: accepted as a proof limit. The libwebrtc audio device module has no JVM seam; the alarm channels are asserted with Robolectric, and the playout on the alarm stream is observed on hardware (`alpha-field-test-feedback` 7.4). The THEN stays as written, because it describes built behaviour.
- D1 obligations without a scenario (quiet snoozed end, expired event not revived, platform restart mid-event, hidden `rms` heartbeat): core-internal safety cases are tested without a scenario on purpose; they are no owner-facing examples, and the red tests of slices 2 and 3 hold them (`noise_event_guards.rs`, `noise_event_end.rs`, `ParentModelTest`, `parent-model.test.ts`).
- "(unless stopped)" refers to a removed behaviour: kept, because "Stop sound" is built today and defined in the requirement body; `rework-noise-alerting` replaces it.
- "A loud heartbeat during a talk does not extend the event" was a guard: the talk noise pause already existed in the core.
- Slice 1 verify list and the speaker-only marker: the marker on `SpeakerRouteTest` is the known risk of 0.3; the rename in `alpha-field-test-feedback` moves the slug.

Re-run on 2026-12-05 at the cleanup commit: ready.

## Discarded alternatives

- D1 B (keep the trackers, delete the join window only): rejected, two end rules remain.
- D1 join window in the core: rejected unless the reviewer decides otherwise (see D1).
- Stop choice design (a dialog with a pause for 5, 10 or 30 minutes or a confirmed "Stop for this event", held by a core `event_stopped` flag; with its earlier forms: clear Stop sound on any alert, which is today's bug, and stop at once with a re-arm after 10 minutes): replaced by the owner's pause and profile model in `rework-noise-alerting` (owner 2026-12-04).
- Platform-held "stopped" flag and platform timers for a pause: rejected, safety logic lives once in the core (AGENTS.md section 5.1).
- D2 cap at 100 %: rejected by the owner.
- A boot receiver for monitoring after a reboot: out of alpha (decision 7).
- Mapping the DND-bypass readiness item here: it belongs to `Readiness check`, which `redesign-calm-ui` and `alpha-field-test-feedback` modify.
