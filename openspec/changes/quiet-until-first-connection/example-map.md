# Example map

Session: owner decisions of 2026-12-02 ("loud only after the parent device was connected once; before that a coloured warning and at most a discreet sound; a parent checks that the connection is there before relying on it"; warning style "discreet, repeated"). The planner's analysis of the risk (a parent who starts, puts the device away and never gets a connection) was shown to the owner before the decision.

## Rule: Before the first connection of a session, the parent device never sounds the alarm

### Examples

- confirmed: dad taps Start at 20:00 and the baby device is not started → 20:00:20 orange "Not connected yet"; 20:01:00 one soft tone and a short vibration; a persistent notification "Not monitoring: no connection to the baby device"; 20:06:00, 20:11:00, … the soft tone and short vibration again; never a full-screen alert, never the loud alarm, no Do Not Disturb bypass.
- confirmed: mum starts the baby device at 20:07 → the link connects; the reminder and the notification end; the monitor shows "Connected".
- confirmed: dad taps Stop at 20:09 while still not connected → the reminders end and the notification is removed.
- confirmed (failure): dad puts the device in his pocket right after Start and the baby device never starts → he still gets the soft tone and vibration at 1 minute and then every 5 minutes, and the notification stays.

### Questions

- [x] Loud alarm when the first connection never comes? No: quiet, repeated reminder (owner, 2026-12-02). Asked again after the Security review (a jammer, a blocking server or a baby app that crashed at the start): stays quiet without a time limit, recorded as an accepted risk (owner, 2026-12-03).

### Seam

Core unit tests and the host simulation (escalation clock of a never-verified link), plus the Kotlin acceptance DSL for the feedback.

## Rule: After the first connection, escalation is unchanged, also after a restart

### Examples

- confirmed: mum's device connected at 21:00 and loses the connection at 23:00 → orange at 23:00:20, vibration and full-screen at 23:01:00, loud alarm at 23:03:00, as today.
- confirmed (failure): mum's device connected at 21:00; at 02:00 the system kills the app and it resumes by itself; the baby device is unreachable → the resumed session escalates to the loud alarm as today, not with the quiet reminder.
- confirmed: mum stops at 07:00 and starts again at 20:00 → the new session starts quiet until its first connection.
- confirmed (round 3, failure): mum's link connects at 21:00:00, the monitor shows "Connected" and the app is killed one second later → the resumed session still escalates fully; the flag is stored before "Connected" is shown.
- confirmed (round 3): a web parent connected at 21:00 reloads the page at 22:00 → monitoring has stopped as before; a new start is quiet until its first connection (the web stores nothing).

### Questions

- [x] Does "connected once" survive a restart? Yes; it is stored per pairing until the user stops (owner, 2026-12-02: the parent on duty is never silenced).

### Seam

Core unit tests and the host simulation (resume with the persisted flag), plus the Kotlin acceptance DSL (process death and resume).
