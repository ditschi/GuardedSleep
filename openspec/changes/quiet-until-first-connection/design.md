# Design

## Context

See proposal.md, Why. The examples are in example-map.md.

- **Parent escalation** (`crates/guardedsleep-core/src/link.rs`):
  - `LEVEL1_MS = 20 s`, level 2 at `alarm_after_ms` (default 60 s), `LEVEL3_MS = 180 s`.
  - A link that has never connected uses the run start as `down_since_ms` (`redesign-calm-ui` "Outage timing fields").
- **Existing flags:** `ever_verified` is seeded from the persisted `paired_before`, so it is true for any parent that has ever connected. `verified_in_run` is false after every fresh `Link`, including a resume after process death. Neither one means "connected since the user started" (Technical Review round 2, `baby-hub-five-parents` C1).
- **Resume:** the parent foreground service is sticky and resumes monitoring from the persisted pairing.
- **Level timers** (`escalation.rs`): `natural_level` and `next_level_at_ms` drive the levels; `alarm_after_ms` defaults to 60 s, so a reminder at that moment would collide with level 2 if it shared the level state.
- **Storage:** `PairingStore.update` is a synchronous, fsync'd sealed write; the core is sans-IO.

## Goals / Non-Goals

**Goals:** the core decides when the parent may reach level 2 and 3; the platform only stores one flag and maps a reminder event.

**Non-Goals:** changing any timing after a first connection; the baby side.

## Decisions

### 1. One persisted flag, one config input

- A `LinkConfig` input `connected_since_start: bool` tells the core whether this run belongs to a session that has already connected.
- The core keeps its own `connected_once = connected_since_start || verified_in_run`.
- Before `connected_once`:
  - level 2 and 3 are suppressed;
  - `LinkEvent::NotConnectedReminder` is emitted at `alarm_after_ms` and then every `NOT_CONNECTED_REMINDER_MS = 300 s` (Technical round 3 I10);
  - the reminder has its own `next_reminder_at_ms` and never touches `outage.max_level` or the level timers; the platform wakes for it the same way as for a level timer (the earlier of both), so Doze and time jumps behave alike.
- **First connected** means pin-proven and alive, the moment `verified_in_run` becomes true, never a bare socket or room membership.
- **Write path** (Technical round 3 I3, Critical round 3 M9, Security round 3 I7):
  - At that moment the core emits `LinkAction::PersistConnected` before the `connected` state.
  - The platform writes the flag into the sealed pairing record off the core thread and shows "Connected" when the write has finished (a few milliseconds).
  - If the write fails, the platform retries at most 3 times within 10 s and shows "Connected" anyway: in this run the core already escalates fully, and only a later restart would be quiet. A fixed-string log line records the failure. A RAM-only marker does not help, because it dies with the process (round 4 I4).
- The flag is cleared on a user stop, on forget and when a run ends with "places full" (`baby-hub-five-parents`).
- A resume passes it in; a user start passes `false`. Vectors cover a resume with the flag set and unset (Technical round 3 I6).
- **Option: derive it from `ever_verified` (`paired_before`).** Pros: no new storage. Cons: true for every parent that ever connected, so the quiet phase would never apply after the first night. Discarded.
- **Option: keep it in memory only.** Pros: simpler. Cons: a resumed run after process death would be quiet, silencing the parent on duty. Discarded (owner, 2026-12-02).

### 2. Feedback

- The platform maps `NotConnectedReminder` to one soft tone (the existing stage-1 tone) and a short vibration, on a normal notification channel that does not bypass Do Not Disturb.
- It posts the persistent notification at the first reminder and removes it on connect or stop.
- **Web** (Technical round 3 I8): the flag lives in memory only and starts `false` at every page load (AGENTS.md §7.2). A reload stops monitoring as before, so a new start is a new run and quiet until it connects. The spec says so.
- **Troubleshooter:** tapping the orange state opens it from level 1, as an exception to "Never give up while monitoring", which surfaces it from level 2 by itself. `baby-hub-five-parents` adds the join hint to it.

### 3. Discarded alternatives

- **Only one quiet hint:** easier to miss for a parent who put the device away (owner chose repeated, 2026-12-02).
- **Full escalation as today:** the false alarms at the start of a night stay (owner, 2026-12-02).
- **A loud alarm after a long time without a first connection** (for example 15–30 minutes, Security round 3 I7): the owner keeps the quiet phase without a time limit (2026-12-03).
- **A reminder at the level-2 moment inside the level state:** collides with level 2 (Technical round 3 I10).

### Privacy and layers

The rule (suppression, reminder cadence) lives in the core. The platform holds the flag inside the sealed pairing record, so nothing new is written in plain preferences. No logs, no new host, no new permission.

## Risks / Trade-offs

- [A parent starts, puts the device away, and the baby device never connects] → reminders at 1 minute and every 5 minutes with tone and vibration, plus a persistent notification; but no loud alarm. The owner accepted this on 2026-12-02 after the analysis.
- [A jammer, a relay that drops messages or a baby app that crashed at the start keeps the first connection from ever forming] → the same quiet feedback without a time limit. Accepted risk (owner, 2026-12-03, after the Security review): the parent never saw "Connected", and the orange state plus notification say that it is not monitoring.
- [The sealed write fails after all retries and the system then kills the app] → the resumed run is quiet while the baby device is unreachable: the one remaining way a parent connected tonight can go quiet. Accepted risk (owner, 2026-12-03, round 4): a failing write of the encrypted record means a broken device, and the log line records it.
- [Do Not Disturb silences the reminder] → the notification and the orange state stay visible. The readiness check already warns when DND access is missing.
- [Overlapping changes] → archive after `redesign-calm-ui` and `add-connection-alarm-tone`; `baby-hub-five-parents` builds on this change.

## Review history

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
