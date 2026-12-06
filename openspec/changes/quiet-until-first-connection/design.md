# Design

## Context

See proposal.md, Why. The examples are in example-map.md.

- **Parent escalation** (`crates/guardedsleep-core/src/link.rs`):
  - `LEVEL1_MS = 20 s`, level 2 at `alarm_after_ms` (default 60 s), `LEVEL3_MS = 180 s`.
  - A link that has never connected uses the run start as `down_since_ms` (`redesign-calm-ui` "Outage timing fields").
- **Existing flags:** `ever_verified` is seeded from the persisted `paired_before`, so it is true for any parent that has ever connected. `verified_in_run` is false after every fresh `Link`, including a resume after process death. Neither one means "connected since the user started" (Technical Review round 2, `baby-hub-five-parents` C1).
- **Resume:** the parent foreground service is sticky and resumes monitoring from the persisted pairing.
- **Level timers** (`escalation.rs`): `natural_level` and `next_level_at_ms` drive the levels; `alarm_after_ms` defaults to 60 s, so a chain tone at that moment would collide with level 2 if it shared the level state.
- **Storage:** `PairingStore.update` is a synchronous, fsync'd sealed write; the core is sans-IO.

## Goals / Non-Goals

**Goals:** the core decides when the parent may reach level 2 and 3; the platform only stores one flag and maps the chain and chime events.

**Non-Goals:** changing any timing after a first connection; the baby side.

## Decisions

### 1. One persisted flag, one config input

- A `LinkConfig` input `connected_since_start: bool` tells the core whether this run belongs to a session that has already connected.
- The core keeps its own `connected_once = connected_since_start || verified_in_run`.
- Before `connected_once`:
  - level 2 and 3 are suppressed;
  - the core runs the **not-connected chain** (decision 2) with its own `next_chain_at_ms`; it never touches `outage.max_level` or the level timers; the platform wakes for it the same way as for a level timer (the earlier of both), so Doze and time jumps behave alike.
- **First connected** means pin-proven and alive, the moment `verified_in_run` becomes true, never a bare socket or room membership.
- **Write path** (Technical round 3 I3, Critical round 3 M9, Security round 3 I7):
  - At that moment the core emits `LinkAction::PersistConnected` before the `connected` state.
  - The platform writes the flag into the sealed pairing record off the core thread and shows "Connected" when the write has finished (a few milliseconds).
  - If the write fails, the platform retries at most 3 times within 10 s and shows "Connected" anyway: in this run the core already escalates fully, and only a later restart would be quiet. A fixed-string log line records the failure. A RAM-only marker does not help, because it dies with the process (round 4 I4).
- The flag is cleared on a user stop, on forget and when a run ends with "places full" (`baby-hub-five-parents`).
- A resume passes it in; a user start passes `false`. Vectors cover a resume with the flag set and unset (Technical round 3 I6).
- **Option: derive it from `ever_verified` (`paired_before`).** Pros: no new storage. Cons: true for every parent that ever connected, so the quiet phase would never apply after the first night. Discarded.
- **Option: keep it in memory only.** Pros: simpler. Cons: a resumed run after process death would be quiet, silencing the parent on duty. Discarded (owner, 2026-12-02).

### 2. The not-connected chain (owner, 2026-12-05)

The chain start `t0` is the run start, or the moment of the last `KeepTrying` command. Times are relative to `t0`:

| From `t0` | Event                                 | Cadence                                                |
| --------- | ------------------------------------- | ------------------------------------------------------ |
| 15 s      | `ChainTone(Soft)`                     | every 15 s up to 120 s                                 |
| 150 s     | `ChainTone(Soft)`                     | every 30 s up to 270 s                                 |
| 300 s     | `ChainTone(Urgent)` and `ChainPrompt` | `ChainTone(Urgent)` repeats every 30 s until an action |

- Slot times are absolute offsets from `t0`, not "previous tone plus interval". After a time jump (Doze, 30 minutes) the core emits **one** catch-up event for the latest slot passed and schedules the next slot after now, never a burst.
- `LinkCommand::KeepTrying` sets `t0 = now` and restarts the chain. It changes only the cadence clock: the transport attempt is not touched (the link already retries by itself), and the level 1 (orange) clock is not reset: the orange state and the ongoing notification stay.
- `LinkCommand::Stop` (the user stop) ends the session as today; "Stop monitoring" in the prompt is that command. The core ignores both commands once `connected_once` holds, so a late tap on a stale prompt after the link connected is harmless.
- A resumed run without the persisted flag (never connected, then process death) starts a new chain at the resume time, because the platform does not store `t0`. The chain restarts at 15 s, which is louder, not quieter.
- The urgent tone is a new core recipe, distinct from the soft recipe in pitch contour and rhythm, with its own loudness floor test. It is **never** the level 3 alarm recipe and never on the alarm stream. The soft tone is the soft reminder of the tone pair chosen in `add-connection-alarm-tone`; the urgent tone is fixed and does not follow the pair.
- "Stop monitoring" in the prompt, on the card and in the notification, stops without a confirmation (like the notification action). Both entries call the one controller `stopMonitoring`.
- The prompt is unanswered at 300 s → `ChainTone(Urgent)` repeats at 330 s, 360 s, ... until `KeepTrying`, Stop or a connection; the soft tones do not resume.

### 3. Positive tone on connection (owner, 2026-12-05)

- At the moment the core emits `PersistConnected` and then the `connected` state, it also emits `LinkEvent::ConnectedChime`. The platform plays the positive recipe once, after the sealed write has finished (together with "Connected"), so the tone and the status agree.
- The recipe lives in the core: 3 rising notes, under 1 s, about 50 % of the soft tone's amplitude (persona research suggestion, to be confirmed by listening on a device). A unit test pins the duration, the rising order and the amplitude ratio.
- It plays on every successful connection, also when no warning was ever audible (owner). It also plays when the link returns after a loss in a session that connected before (the "all clear"). It uses the soft tone's output, with no Do Not Disturb bypass and no vibration.
- It never plays on the baby device and never for "places full".

### 4. Feedback

- The platform maps the soft chain tone to a normal-importance notification channel that does not bypass Do Not Disturb. The urgent tone and the prompt use the same non-bypassing path.
- The prompt is a heads-up notification with the actions "Keep trying" and "Stop monitoring", plus the same card on the monitor screen; no full-screen alert.
- Vibration: none with soft tones, one short vibration with each urgent tone.
- It posts the persistent notification at the first chain tone (15 s) and removes it on connect or stop.
- **Web** (Technical round 3 I8): the flag lives in memory only and starts `false` at every page load (AGENTS.md §7.2). A reload stops monitoring as before, so a new start is a new run and quiet until it connects. The spec says so.
- **Troubleshooter:** tapping the orange state opens it from level 1, as an exception to "Never give up while monitoring", which surfaces it from level 2 by itself. `baby-hub-five-parents` adds the join hint to it.

### 5. Discarded alternatives

- **Superseded timing (owner, 2026-12-02):** a quiet reminder at 60 s and then every 5 minutes, with a soft tone and a short vibration. Replaced on 2026-12-05 by the chain in decision 2: 5 minutes between reminders is too sparse for a parent who is waiting, and nothing asks the parent to decide. Kept as history.
- **A pause button "I'm going to the baby device" with a fixed 2 minute pause (rejected by the owner, 2026-12-05):** pros, a walking parent gets quiet; cons, the pause either ends while the parent is still in the nursery and rings there, or it ends later and wakes the partner. The prompt offers only "Keep trying" and "Stop monitoring".
- **Urgent tone once only, or soft tones after the prompt (owner, 2026-12-05):** the chain would end silently or fall back to the quiet tone.
- **Full-screen prompt, or full-screen only with the screen on (owner, 2026-12-05):** too loud for a state that is never an alarm.
- **Do Not Disturb bypass for the urgent tone (owner, 2026-12-05):** contradicts "never level 3".
- **"Keep trying" resets the orange state and the notification (owner, 2026-12-05):** would hide how long the parent has not been monitoring.
- **Urgent tone follows the chosen tone pair (owner, 2026-12-05):** the 5-minute tone would not be recognisable.
- **Short vibration with every tone, or none at all (owner, 2026-12-05):** soft tones stay discreet; the urgent tone needs a second channel.
- **Positive tone only on the first connection, or only after a level 2 alarm; positive tone on the alarm stream (owner, 2026-12-05):** the parent would miss the all clear after a loss, or the tone would bypass silent settings.
- **One tone type for the whole chain:** the 5-minute moment would not stand out (owner chose a distinct urgent tone).
- **The positive tone only after an audible warning:** the parent would not hear that a calm start worked (owner chose every connection).

- **Only one quiet hint:** easier to miss for a parent who put the device away (owner chose repeated, 2026-12-02).
- **Full escalation as today:** the false alarms at the start of a night stay (owner, 2026-12-02).
- **A loud alarm after a long time without a first connection** (for example 15–30 minutes, Security round 3 I7): the owner keeps the quiet phase without a time limit (2026-12-03).
- **A chain tone at the level-2 moment inside the level state:** collides with level 2 (Technical round 3 I10).

### Privacy and layers

The rule (suppression, the chain cadence) lives in the core. The platform holds the flag inside the sealed pairing record, so nothing new is written in plain preferences. No logs, no new host, no new permission.

## Risks / Trade-offs

- [A parent starts, puts the device away, and the baby device never connects] → soft tones every 15 s, then every 30 s, the urgent tone and prompt at 5 minutes, plus a persistent notification; but no loud alarm. The owner accepted the quiet phase on 2026-12-02 after the analysis. An unanswered prompt repeats the urgent tone every 30 s until an action, so the chain never ends silently.
- [A jammer, a relay that drops messages or a baby app that crashed at the start keeps the first connection from ever forming] → the same quiet feedback without a time limit. Accepted risk (owner, 2026-12-03, after the Security review): the parent never saw "Connected", and the orange state plus notification say that it is not monitoring.
- [The sealed write fails after all retries and the system then kills the app] → the resumed run is quiet while the baby device is unreachable: the one remaining way a parent connected tonight can go quiet. Accepted risk (owner, 2026-12-03, round 4): a failing write of the encrypted record means a broken device, and the log line records it.
- [The chain wakes a partner in the same room] → the cadence thins after 2 minutes and the 5-minute prompt asks the parent to decide; the soft tone is the quiet one of the chosen pair. The owner chose this timing on 2026-12-05.
- [Do Not Disturb silences the chain tones] → the notification and the orange state stay visible. The readiness check already warns when DND access is missing.
- [Overlapping changes] → archive after `redesign-calm-ui` and `add-connection-alarm-tone`; `baby-hub-five-parents` builds on this change.

## Owner decisions (2026-12-05)

The owner chose the recommended option (a) for all eight questions; the specs and examples describe them. The rejected options are under "Discarded alternatives".

1. After 5 minutes with the prompt unanswered, the urgent tone repeats every 30 s until an action.
2. The prompt is a heads-up notification with the two actions plus the same card on the monitor screen.
3. Neither the urgent tone nor the prompt bypasses Do Not Disturb.
4. The positive tone also plays when the link returns after a loss in a session that connected before (the "all clear").
5. "Keep trying" keeps the orange state and the ongoing notification; the orange clock is not reset; only the tone chain restarts.
6. The urgent tone is fixed and does not follow the chosen alarm tone pair.
7. No vibration with soft tones; one short vibration with the urgent tone.
8. The positive tone uses the soft tone's output, with no Do Not Disturb bypass.

## Review history

**Round 5 (2026-12-05),** Critical Reviewer on the owner's new timing (timing is safety logic). No CRITICAL finding; the owner decisions are the baseline.

| Finding                                                                                                                                    | Resolution                                                                                                                                          |
| ------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| IMPORTANT: a prompt with no repeat and no follow-up silently ends the audible chain, back to the unbounded quiet phase                     | Owner chose a repeat every 30 s until an action (decision 1); named in Risks                                                                        |
| IMPORTANT: the pre-connection soft tone sounds like the level 2 soft tone of a lost link, so "never connected" and "lost" are alike by ear | Colour and wording differ (orange "Not connected yet", red for a loss); the urgent tone is a distinct recipe, never the alarm recipe (§2). Accepted |
| IMPORTANT: "Keep trying" could be read as a transport action, or let a parent loop forever                                                 | It resets only the cadence clock (§2); a parent who taps it every 5 minutes still hears the chain, never silence                                    |
| IMPORTANT: a positive tone on every connection may wake a partner on a flaky link                                                          | Owner chose every connection; short, rising, half volume, pinned by a unit test (§3); the owner also chose it after a loss (decision 4)             |
| MINOR: time jumps (Doze, kill) with a 15 s grid                                                                                            | Absolute slots, one catch-up event, no burst (§2); a resumed quiet run restarts the chain                                                           |
| MINOR: stale prompt after the link connected                                                                                               | Commands are ignored once `connected_once` holds (§2)                                                                                               |
| MINOR: web parity                                                                                                                          | The web plays the same recipes through `AlertPlayer`; the prompt is a card on the monitor screen                                                    |
| Security: no protocol or storage change                                                                                                    | `KeepTrying` is a local command; nothing new is persisted or logged; the log canary still applies                                                   |

**Round 4 (2026-12-03),** Critical Reviewer with `baby-hub-five-parents` (8/10, no CRITICAL): I4, a failed write followed by a kill, is an accepted risk with bounded retries (owner); M6, the "places full" notice ends the reminders, lives in the hub change.

**Round 3 (2026-12-03),** reviewed together with `baby-hub-five-parents`: Critical Reviewer, Technical Architect and Security Architect (the persisted flag).

| Finding                                                                           | Resolution                                                                                                                                                       |
| --------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Technical I10, Critical M8: reminder collides with level 2                        | Separate event with its own timer at `alarm_after_ms` (§1); spec wording                                                                                         |
| Technical I3, Critical M9, Security I7: write path and failure                    | `PersistConnected` before `connected`, written off the core thread, "Connected" after the write; retry on failure (§1); scenario "Killed right after connecting" |
| Technical I6: resume seeding                                                      | Resume passes the flag; vectors with flag set and unset (§1)                                                                                                     |
| Technical I8: web parity                                                          | Memory only, `false` at page load, stated in the spec; scenario "Web page reloaded" (§2)                                                                         |
| Critical M10: troubleshooter before level 2                                       | Stated in the requirement and §2                                                                                                                                 |
| Critical M12, I3: help for a forgotten or reset baby device, a missed join window | `manage-saved-connections` troubleshooter step; join hint in `baby-hub-five-parents`                                                                             |
| Security I7: unbounded quiet phase                                                | Owner keeps it; accepted risk (Risks)                                                                                                                            |
| Critical M13: Security Architect missing                                          | Added for this round                                                                                                                                             |
