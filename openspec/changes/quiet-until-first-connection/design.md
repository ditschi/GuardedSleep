# Design

## Context

See proposal.md, Why. The examples are in example-map.md.

- **Parent escalation** (`crates/guardedsleep-core/src/link.rs`):
  - `LEVEL1_MS = 20 s`, level 2 at `alarm_after_ms` (default 60 s), `LEVEL3_MS = 180 s`.
  - A link that has never connected uses the run start as `down_since_ms` (`redesign-calm-ui` "Outage timing fields").
- **Existing flags:** `ever_verified` is seeded from the persisted `paired_before`, so it is true for any parent that has ever connected. `verified_in_run` is false after every fresh `Link`, including a resume after process death. Neither one means "connected since the user started" (Technical Review round 2, `baby-hub-five-parents` C1).
- **Resume:** the parent foreground service is sticky and resumes monitoring from the persisted pairing.

## Goals / Non-Goals

**Goals:** the core decides when the parent may reach level 2 and 3; the platform only stores one flag and maps a reminder event.

**Non-Goals:** changing any timing after a first connection; the baby side.

## Decisions

### 1. One persisted flag, one config input

- A `LinkConfig` input `connected_since_start: bool` tells the core whether this run belongs to a session that has already connected.
- The core keeps its own `connected_once = connected_since_start || verified_in_run`.
- Before `connected_once`:
  - level 2 and 3 are suppressed;
  - a `NotConnectedReminder` event is emitted at `alarm_after_ms` and then every `NOT_CONNECTED_REMINDER_MS = 300 s`;
  - `next_level_at_ms` carries the next reminder.
- The platform stores the flag per pairing in the encrypted pairing record.
  - It is set on the first `connected` of a run and cleared on a user stop and on forget.
  - A resume passes it in; a user start passes `false`.
- **Option: derive it from `ever_verified` (`paired_before`).** Pros: no new storage. Cons: true for every parent that ever connected, so the quiet phase would never apply after the first night. Discarded.
- **Option: keep it in memory only.** Pros: simpler. Cons: a resumed run after process death would be quiet, silencing the parent on duty. Discarded (owner, 2026-12-02).

### 2. Feedback

- The platform maps `NotConnectedReminder` to one soft tone (the existing stage-1 tone) and a short vibration, on a normal notification channel that does not bypass Do Not Disturb.
- It posts the persistent notification at the first reminder and removes it on connect or stop.
- **Web:** the flag lives in memory only. A page reload restarts the quiet phase, which is acceptable because the web parent already warns that a closed or reloaded page stops monitoring.

### 3. Discarded alternatives

- **Only one quiet hint:** easier to miss for a parent who put the device away (owner chose repeated, 2026-12-02).
- **Full escalation as today:** the false alarms at the start of a night stay (owner, 2026-12-02).
- **A loud alarm after a long time without a first connection** (for example 30 minutes): not asked for; the repeating reminder plus the notification is the owner's choice.

### Privacy and layers

The rule (suppression, reminder cadence) lives in the core. The platform holds the flag inside the sealed pairing record, so nothing new is written in plain preferences. No logs, no new host, no new permission.

## Risks / Trade-offs

- [A parent starts, puts the device away, and the baby device never connects] → reminders at 1 minute and every 5 minutes with tone and vibration, plus a persistent notification; but no loud alarm. The owner accepted this on 2026-12-02 after the analysis.
- [Do Not Disturb silences the reminder] → the notification and the orange state stay visible. The readiness check already warns when DND access is missing.
- [Overlapping changes] → archive after `redesign-calm-ui` and `add-connection-alarm-tone`; `baby-hub-five-parents` builds on this change.

## Review history

**Pending:** Critical Reviewer (mandatory: escalation timing is safety logic) and Technical Architect.
