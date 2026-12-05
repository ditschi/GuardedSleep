# Example map

Session: owner decisions of 2026-12-02 ("loud only after the parent device was connected once; before that a coloured warning and at most a discreet sound; a parent checks that the connection is there before relying on it"; warning style "discreet, repeated"). The planner's analysis of the risk (a parent who starts, puts the device away and never gets a connection) was shown to the owner before the decision.

Amended 2026-12-05 (owner): the timing of the quiet phase, the 5-minute prompt and the positive tone on connection. The 2026-12-02 timing examples (reminder at 60 s, then every 5 minutes) are superseded; they stay below as history, marked.

## Rule: Before the first connection of a session, the parent device never sounds the alarm

### Examples

- confirmed (owner, 2026-12-05): dad taps Start at 20:00:00 and the baby device is not started → 20:00:15 one soft tone, then 20:00:30, 20:00:45, 20:01:00, 20:01:15, 20:01:30, 20:01:45, 20:02:00 (every 15 s until 2 minutes); then 20:02:30, 20:03:00, 20:03:30, 20:04:00, 20:04:30 (every 30 s); orange "Not connected yet" from 20:00:20; a persistent notification "Not monitoring: no connection to the baby device"; never level 2 or 3, never the loud alarm, no Do Not Disturb bypass.
- confirmed (owner, 2026-12-05): at 20:05:00 (5 minutes) → a more urgent tone, distinct from the soft one, and a prompt "Time to act now, or end monitoring" with the actions "Keep trying" and "Stop monitoring".
- confirmed (owner, 2026-12-05): dad taps "Keep trying" at 20:05:20 → the chain restarts from the start: soft tones at 20:05:35, 20:05:50, ... and the urgent tone and prompt again at 20:10:20.
- confirmed (owner, 2026-12-05): dad taps "Stop monitoring" in the prompt at 20:05:20 → monitoring ends, the tones and the notification stop.
- superseded (2026-12-02): "20:01:00 one soft tone and a short vibration, then 20:06:00, 20:11:00, ...". Replaced by the chain above.
- confirmed: mum starts the baby device at 20:07 → the link connects; the chain and the notification end; the monitor shows "Connected".
- confirmed: dad taps Stop at 20:09 while still not connected → the chain ends and the notification is removed.
- confirmed (failure): dad puts the device in his pocket right after Start and the baby device never starts → he hears the soft tones every 15 s, then every 30 s, and the urgent tone and prompt at 5 minutes; the notification stays; no loud alarm.
- proposed (planner, not yet owner-confirmed): a 30-minute Doze jump in the chain gives one catch-up tone, then the next slot after now, no burst.

### Questions

- [x] Loud alarm when the first connection never comes? No: quiet, repeated reminder (owner, 2026-12-02). Asked again after the Security review (a jammer, a blocking server or a baby app that crashed at the start): stays quiet without a time limit, recorded as an accepted risk (owner, 2026-12-03).

- open (owner question 1): After 5 minutes with the prompt unanswered: does the urgent tone repeat? Options: (a) every 30 s until an action (recommended, otherwise the chain ends silently), (b) once only, (c) soft tones continue.
- open (owner question 2): Is the prompt a full-screen alert or a heads-up notification with the two actions? Options: (a) heads-up notification with actions plus a card on the monitor screen (recommended), (b) full-screen alert, (c) full-screen only when the screen is on.
- open (owner question 3): Does the urgent tone or prompt bypass Do Not Disturb? Options: (a) no (recommended, consistent with "never level 3"), (b) yes for the urgent tone only.
- open (owner question 5): What does "Keep trying" do to the orange state and the notification? Options: (a) both stay, the orange clock is not reset (recommended), (b) both reset with the chain.
- open (owner question 6): Is the urgent tone fixed or does it follow the chosen connection alarm tone pair? Options: (a) fixed (recommended), (b) follows the pair.
- open (owner question 7): Vibration with the soft tones? Options: (a) none for soft, short with the urgent tone (recommended), (b) short with every tone, (c) none at all.

### Seam

Core unit tests and the host simulation (chain clock of a never-verified link), plus the Kotlin acceptance DSL for the feedback.

## Rule: A short positive tone plays on every successful connection

### Examples

- confirmed (owner, 2026-12-05): mum starts the baby device at 20:07 after dad's chain had started → the link connects, "Connected" shows, the notification ends, and one short positive tone plays (3 rising notes, under 1 second, about half the volume of the soft tone).
- confirmed (owner, 2026-12-05): dad taps Start at 20:00 and the baby device is already running → the link connects at 20:00:03 without any warning having sounded, and the positive tone plays anyway (every connection, not only after an audible warning).
- proposed (planner, not yet owner-confirmed): the baby device never plays the positive tone; a parent that receives "places full" does not either (it is not connected, `baby-hub-five-parents`).

### Questions

- open (owner question 4): Does the positive tone also play when the link returns after a loss in a session that connected before? Options: (a) yes (recommended, the "all clear"), (b) no, only the first connection of a run, (c) yes only if a level 2 alarm had sounded.
- open (owner question 8): Which output does it use? Options: (a) the soft tone's output, no Do Not Disturb bypass (recommended), (b) the alarm stream.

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
