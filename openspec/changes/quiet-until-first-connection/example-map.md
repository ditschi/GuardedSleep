# Example map

Session: owner decisions of 2026-12-02 ("loud only after the parent device was connected once; before that a coloured warning and at most a discreet sound; a parent checks that the connection is there before relying on it"; warning style "discreet, repeated"). The planner's analysis of the risk (a parent who starts, puts the device away and never gets a connection) was shown to the owner before the decision.

Amended 2026-12-05 (owner): the timing of the quiet phase, the 5-minute prompt and the positive tone on connection. The 2026-12-02 timing examples (reminder at 60 s, then every 5 minutes) are superseded; they stay below as history, marked.

## Rule: Before the first connection of a session, the parent device never sounds the alarm

### Examples

- confirmed (owner, 2026-12-05): dad taps Start at 20:00:00 and the baby device is not started → 20:00:15 one soft tone, then 20:00:30, 20:00:45, 20:01:00, 20:01:15, 20:01:30, 20:01:45, 20:02:00 (every 15 s until 2 minutes); then 20:02:30, 20:03:00, 20:03:30, 20:04:00, 20:04:30 (every 30 s); orange "Not connected yet" from 20:00:20; a persistent notification "Not monitoring: no connection to the baby device"; never level 2 or 3, never the loud alarm, no Do Not Disturb bypass.
- confirmed (owner, 2026-12-05): at 20:05:00 (5 minutes) → a more urgent tone, distinct from the soft one, and a prompt "Time to act now, or end monitoring" with the actions "Keep trying" and "Stop monitoring".
- confirmed (owner, 2026-12-05): the prompt is a heads-up notification with the two actions "Keep trying" and "Stop monitoring", plus the same card on the monitor screen; it is not a full-screen alert.
- confirmed (owner, 2026-12-05): the prompt is unanswered at 20:05:00 → the urgent tone repeats at 20:05:30, 20:06:00, 20:06:30, ... every 30 s until an action (Keep trying, Stop monitoring or a connection); the soft tones do not resume.
- confirmed (owner, 2026-12-05): with Do Not Disturb on, neither the urgent tone nor the prompt bypasses it; the orange state, the notification and the card stay visible.
- confirmed (owner, 2026-12-05): the urgent tone is one fixed recipe; whichever connection alarm tone pair dad chose in settings, the urgent tone at 20:05:00 is the same.
- confirmed (owner, 2026-12-05): the soft tones at 20:00:15 and the following slots come with no vibration; the urgent tone at 20:05:00 comes with one short vibration (each repeat at 20:05:30, ... too).
- confirmed (owner, 2026-12-05): dad taps "Keep trying" at 20:05:20 → the chain restarts from the start: soft tones at 20:05:35, 20:05:50, ... and the urgent tone and prompt again at 20:10:20.
- confirmed (owner, 2026-12-05): after "Keep trying" at 20:05:20 the monitor stays orange "Not connected yet" and the notification stays; the orange clock keeps counting from 20:00:20 (it is not reset to 20:05:20); only the tone chain restarts.
- confirmed (owner, 2026-12-05): dad taps "Stop monitoring" in the prompt at 20:05:20 → monitoring ends, the tones and the notification stop.
- superseded (2026-12-02): "20:01:00 one soft tone and a short vibration, then 20:06:00, 20:11:00, ...". Replaced by the chain above.
- confirmed: mum starts the baby device at 20:07 → the link connects; the chain and the notification end; the monitor shows "Connected".
- confirmed: dad taps Stop at 20:09 while still not connected → the chain ends and the notification is removed.
- confirmed (failure): dad puts the device in his pocket right after Start and the baby device never starts → he hears the soft tones every 15 s, then every 30 s, and the urgent tone and prompt at 5 minutes; the notification stays; no loud alarm.
- confirmed (owner, 2026-12-05): a 30-minute Doze jump in the chain gives one catch-up tone, then the next slot after now, no burst.

### Questions

- [x] Loud alarm when the first connection never comes? No: quiet, repeated reminder (owner, 2026-12-02). Asked again after the Security review (a jammer, a blocking server or a baby app that crashed at the start): stays quiet without a time limit, recorded as an accepted risk (owner, 2026-12-03).

### Seam

Core unit tests and the host simulation (chain clock of a never-verified link), plus the Kotlin acceptance DSL for the feedback.

## Rule: A short positive tone plays on every successful connection

### Examples

- confirmed (owner, 2026-12-05): mum starts the baby device at 20:07 after dad's chain had started → the link connects, "Connected" shows, the notification ends, and one short positive tone plays (3 rising notes, under 1 second, about half the volume of the soft tone).
- confirmed (owner, 2026-12-05): mum's link connected at 21:00 and is lost at 23:00; it returns at 23:00:40 → "Connected" shows again and the positive tone plays once (the "all clear"); a session that connected before gets it on every return.
- confirmed (owner, 2026-12-05): the positive tone plays on the soft tone's output, at about half its volume, with no Do Not Disturb bypass and no alarm stream; it comes with no vibration.
- confirmed (owner, 2026-12-05): dad taps Start at 20:00 and the baby device is already running → the link connects at 20:00:03 without any warning having sounded, and the positive tone plays anyway (every connection, not only after an audible warning).
- confirmed (owner, 2026-12-05): the baby device never plays the positive tone; a parent that receives "places full" does not either (it is not connected, `baby-hub-five-parents`).

### Questions

### Seam

Core unit tests (recipe: duration, rising notes, amplitude ratio; event order after `PersistConnected`) and the Kotlin acceptance DSL for playing it once per connection.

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
