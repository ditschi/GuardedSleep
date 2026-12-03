# Design

## Context

The audit of 2026-12-03 compared the `parent-alerts` requirements that no other open change modifies with the code on `main` (commit 7779e936). The owner decided the divergences on 2026-12-04 (`example-map.md`). Most scenarios restate built behaviour and need markers; code changes come from four decisions: Stop sound for the whole event (1), snooze stops a running alert (2), one end-of-event rule in the core (3) and the snooze restart rules (5). The work runs at four seams: core Rust tests and `gs-scenario`, the Kotlin acceptance DSL over `TestPhones`, JUnit/Robolectric in `apps/android/platform`, and Vitest for the web parent model.

## Goals / Non-Goals

**Goals:**

- Every scenario of the touched requirements has exact values and a test with a `spec: parent-alerts/<slug>` marker.
- Each owner decision is built or pinned by a red test first.
- The platform (Android and web) keeps no end-of-event rule of its own.

**Non-Goals:**

- Requirements other changes own (see the proposal), the speaker-only route (`alpha-field-test-feedback` 6.8) and `audio-monitoring`.
- New features: no new setting, no new screen.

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
- The platform keeps one `eventActive` flag set from these events and from the local paths `onTest`, `onEscalated`, `playsBackToSound` and `restartsQuietAfterTalk`; the probe path stays outside it.

Hidden shift: until now the platform ended events from remote audio levels against `threshold()`. The core ends them from the heartbeat's `loud` flag (every 10 s) and ignores heartbeats while a talk's noise pause is active (`heartbeat_is_loud`). A loud heartbeat therefore extends the event, and the end can come up to one heartbeat interval later than before. The example "A loud heartbeat extends the event" and a core test pin it.

### D2 Stop sound is an event flag the next alert cannot clear (decision 1)

`soundStopped` stays set until the event ends (`NoiseEnded`), whatever alerts follow. Options: A: clear it only on `NoiseEnded` and on a new event. B: clear it on any alert (today). Recommendation: A (owner decision 1). B is discarded.

### D3 Snooze acts on the running event (decision 2)

`ParentModel.snooze` mutes the audio, stops the haptic loop and closes the full-screen alert through the existing sink (`stopNoiseSound`, `noiseEnded`-like dismissal) in the same call. The notification of the running event is not part of the decision and stays as it is.

### D4 Snooze end window and the two thresholds (decision 6)

The core restarts a snoozed event when the snooze ends and the last loud report is at most `NOISE_RECENT_MS` + the heartbeat interval old (13 000 ms by default). The platform's `STILL_LOUD_MS` (3 s) is a second threshold for the same decision. With D1-A the core's `NoiseRestarted` event is the only trigger and `STILL_LOUD_MS` is deleted. With D1-B the platform constant would have to be derived from the heartbeat interval; this is one more reason for D1-A.

### D5 Snooze clock (decision 5)

`SnoozeState` already runs on the elapsed clock while the app lives (`start`, `isActive`); the stored value is a wall-clock end. `restore` already drops a past end but does not clear the stored value, and `RunEffects.snoozeEnded` clears it only when a snooze ends in a run. The slice clears the stored value in `restore` when the end has passed, and pins the three examples. No new storage.

### D6 Gain wording (decision 4)

The spec text says "the system alarm volume stays the ceiling" while `LibWebRtcMediaEngine.setPlaybackGainPct` allows 0 to 200 %. The text now reads: the system alarm volume is the base level, the gain scales it by 0 to 200 % (default 100 %). Discarded: capping the gain at 100 % (the owner chose to keep the boost for quiet rooms, decision 4).

### D7 Process kill and reboot (decision 7)

`MonitorService.onStartCommand` returns `START_STICKY`, so the system restarts the service after a kill; `ensureRun` then resumes from the stored pairing. No boot receiver exists; the slice adds a manifest test so none appears unnoticed. A boot start is `DEFERRED` beyond alpha (backlog entry if it is not there yet).

### Scenario identity under MODIFIED

`openspec validate` refuses a MODIFIED block that drops a scenario, so the four MODIFIED requirements keep every existing scenario title ("Baby fusses again after a minute", "Headphones connected with "Speaker only"", "Phone on silent", "App killed by the system").

## Risks / Trade-offs

- **`redesign-calm-ui` renames "Snooze" to "Pause noise alerts"** and ADDs "Pause scope" and "Pause end time and expiry" (one scenario "Pause survives a restart"). This change ADDs separate requirements ("Snooze stops a running alert", "Snooze end", "Snooze survives a restart") in the old vocabulary. Whichever change archives second renames or merges them; task 0.3 names the check. "Pause survives a restart" and "Remaining snooze after a restart" must stay consistent.
- **`alpha-field-test-feedback` ADDs the scenario "Headphones connected with "Speaker only""** under "Speaker only reaches the speaker", while the main spec keeps the same title under "Alert output and gain". `openspec validate` refuses a MODIFIED block that drops a scenario, so this change keeps it, takes no marker for it (#138 has merged that code), and task 0.3 asks `alpha-field-test-feedback` to rename its scenario to "Alert tones on the speaker with headphones", so the title exists once.
- **Mixed versions after D1-A.** The new core events change the binding surface; Android and web ship together with the core, so no old-client case exists.
- **More full alerts at night (D1)**: the persona trade-off above. Mitigation: the escalation count and snooze are unchanged.
- **Guard tests that pass at once.** Several new tests pin built behaviour (DND channels, gain range, markers). They are reported as guards, not as red; a guard that fails is a new divergence and goes to the owner before any code change.

## Left out (not decided by the owner, so not specified here)

- D-PA-7: the 4 s vibration continues through quiet stretches until the event ends; the spec's "while the event is not stopped" is unchanged, no scenario.
- D-PA-3: the escalation message shows `afterMs / 60 000` rounded down, at least 1; low impact.
- A readiness item for a missing Do Not Disturb bypass (D-PA-8 was a false finding: `AndroidReadinessEnv.dndBypassAllowed()` already checks it) and a real-device scenario "silent phone with Do Not Disturb on" (needs the emulator gate or a manual check).
- A warning when the user swipes the notification away or revokes the notification permission, and a restart after a reboot (decision 7 says none in alpha).
- Owner decision 6 literally says "for the connection alarm"; the audit item behind it is the snooze end ("alerted at once"), so the spec applies it there. The connection alarm's own timing belongs to `link-supervision` (levels and thresholds, 90 s / 180 s).
- Decision 7 reads "restarts via the notification"; this change specifies the service restart with the notification shown again.

## Critical review

Mandatory (AGENTS.md section 6: the change alters a core concept, the end-of-event rule). Answered: D1 join window A confirmed; core API completed and the hidden shift named (D1). Waiting for the owner: the readings under "Left out" and the remaining findings. Slice 4 starts after that. Findings and answers are recorded here.

## ATDD alignment review (`059-design-atdd`)

Pending until the tasks are final; run before archiving.

## Discarded alternatives

- D1 B (keep the trackers, delete the join window only): rejected, two end rules remain.
- D1 join window in the core: rejected unless the reviewer decides otherwise (see D1).
- D2 B (clear Stop sound on any alert): rejected, that is today's bug.
- D6 cap at 100 %: rejected by the owner.
- A boot receiver for monitoring after a reboot: out of alpha (decision 7).
- Mapping the DND-bypass readiness item here: it belongs to `Readiness check`, which `redesign-calm-ui` and `alpha-field-test-feedback` modify.
