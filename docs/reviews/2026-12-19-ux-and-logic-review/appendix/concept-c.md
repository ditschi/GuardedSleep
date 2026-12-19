# Concept C: "It behaves like the baby monitor you already know"

Method: read the brief, inventory-behaviour.md, inventory-screens.md, logic-core.md (summary and K1-K6). Not re-checked in code
(marked "unverified"): alarm-stream volume keys, web gain, any Kotlin detail beyond the inventories.

## 1. The mental model (3 sentences)

1. Your phone is the receiver and the baby phone is the baby unit: the room sound plays when the child is loud.
2. One switch says how: "Always" (hear the room all the time), "On noise" (hear it when the child is loud), "Silent" (lights and buzz only, for a short time).
3. If the child stays loud and you do not touch the receiver, it gets louder and louder until you tap "I'm here"; if the signal is lost, it beeps like a receiver out of range.

No other mute exists. There is no preset, no pause, no listen button, no delay, no gentle window.

## 2. The rules (one table: every way to quiet the app)

Two things quiet the app, nothing else. Volume cannot go to zero (floor = 30 %, the old first step); zero would be a hidden mute.

| Action                                                | Covers                                                                                                                   | Ends                                                                       | What returns and how                                                                                                                                                            |
| ----------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Mode "Silent" (15 min or 1 h)                         | Room sound of THIS receiver only. Lights and buzz stay.                                                                  | Timer; or the child is loud for 60 s within 2 min; or you switch the mode. | Mode snaps to "On noise" and the receiver says it: one beep + buzz + line "Sound is on again". If the child is loud right then, the room sound plays at once. No gentle window. |
| "I'm here" (button, notification, other parent's tap) | The rising loudness (insistence) of the current noise, on ALL parent receivers. Room sound keeps playing at your volume. | 5 minutes; or the noise event ends (2 min quiet).                          | Insistence starts again from the beginning (first step), not at full. One rule for you and for the other parent.                                                                |
| "I'm here" during a connection alert                  | The beeping/alarm on THIS receiver only (never shared, never covered by Silent).                                         | 5 minutes.                                                                 | Straight to the loudest stage if still no connection (kept: nobody has seen the child).                                                                                         |

Everything else is not a mute: opening the app, unlocking, switching mode to "Always" or turning the volume up do not stop the climb (only "I'm here" or talking does). Talking (hold to talk) counts as "I'm here" while you talk and for the 5 minutes after.
Faults (connection, baby unit stopped, baby battery, microphone silent) ignore both mutes. Always.

### Timers and rules: removed, merged, kept

| Today                                                                                                                                                                                                                   | Decision                                                                                                                             |
| ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| Pause 10 min, cap 30, chips 5/10/30, Undo 8 s, tile                                                                                                                                                                     | Merged into mode "Silent" (15 min / 1 h). Undo gone: switching mode back is the undo.                                                |
| Pause end rules (quiet 2 min, duration, breakthrough 60/120, End, link loss) = L4                                                                                                                                       | Removed except two: timer and breakthrough (60 s loud in 2 min, kept as is). Link loss no longer needs a rule: faults ignore Silent. |
| Gentle window (10 min), 20 s loud in 60 s soft rule, "Gentle alerts until" banner                                                                                                                                       | Removed. Return from Silent is always the normal "On noise" behaviour.                                                               |
| Presets, Custom, delays 30/60 s (L5), risky-setting warning and confirm                                                                                                                                                 | Removed. "Silent" is the only no-sound state and it ends by itself.                                                                  |
| Listen (60 min, L3, acknowledges all events), baby chip "Parent is listening"                                                                                                                                           | Replaced by mode "Always". No timer, does not acknowledge anything.                                                                  |
| Sticky reaction for the whole event (L2), ack caps level (L6 for noise)                                                                                                                                                 | Replaced by "I'm here": 5 min, sound keeps playing so a renewed cry is never silent.                                                 |
| Claim "I'm going" (180 s) vs own ack                                                                                                                                                                                    | Merged into "I'm here"; the other receiver shows "{name} is here".                                                                   |
| After-talk listen 60 s that restarts the alert (L7)                                                                                                                                                                     | Talk = "I'm here"; afterwards 30 s of "Always" sound (override, not a state). A refused talk changes nothing (L7 gone).              |
| Heartbeat setting (L1), hold 1-15 s, tail 2-60 s, gain 0-200 %, step interval                                                                                                                                           | Fixed: heartbeat 5 s, hold 5 s, tail 15 s; STILL_LOUD constant stays 13 s (K4). Sensitivity is the only dial.                        |
| Connection levels 20 / 60 / 180 s; "I'm checking" 300 s                                                                                                                                                                 | Kept (safety), "I'm checking" renamed "I'm here", 5 min. Not-connected chain 300 s prompt kept.                                      |
| Event end 120 s quiet, baby gate release 2 s                                                                                                                                                                            | Kept.                                                                                                                                |
| Insistence steps: tone 2 s, steps every 20 s to 100 % at 80 s                                                                                                                                                           | Kept in total length: sound at once at knob volume, climb starts at 20 s, full at 80 s.                                              |
| Timers left in a night: hold 5 s, release 2 s, still-loud 13 s, event 120 s, climb 20 s steps, Silent 15 min / 1 h, breakthrough 60/120 s, I'm here 5 min, link 20/60/180 s, talk 30 s + 30 s. About 12, from about 20. |

## 3. When audio plays (one sentence) and how the UI shows it

"The room sound plays when the child is loud; in 'Always' it plays all the time, in 'Silent' it waits until the child has been loud for a minute."
UI: a speaker light under the level lights with one of four short lines: "Sound on" (playing), "Waiting for noise" (On noise, quiet), "Hearing the room" (Always), "Sound off, 12 min left" (Silent, with a ring that runs down). The mode switch itself is always visible, so the active state is never hidden. No banner ranking.

## 4. Screens

### 4.0 The receiver rises in loudness (what "alert" means)

The alert is not a separate world: it is the parent monitor in its "loud" state (same screen, same position of the lights, red edge). Android needs one activity; today's separate AlertActivity merges into the over-lock-screen monitor (`monitor-over-lock-screen`, in progress).
Sequence in "On noise" or "Always", nobody touches: 0 s room sound at volume (min 30 %) + screen on + buzz; 20 s beep + buzz, volume +; then every 20 s a step up to full at 80 s; stays full. Watch notification re-posts with each step. "Silent": 0 s screen on + one buzz, then a buzz every 20 s while loud, no sound until breakthrough.

### 4.1 Parent monitor (the receiver), calm state. Max 22 words.

Order: status line (name, "Connected"); level lights; speaker line; mode switch; volume; talk button; "..." menu.
Primary action: the mode switch (a one-hand 3-position segmented control, 64 dp high). Second: Talk.

```
+--------------------------------+
| Emma  ·  Connected         ... |
|                                |
|   . . : | | I | | : . .        |   level lights (60 bars -> 12 lights),
|   -------------- <- sound line |   line = where "loud" starts
|   [)) Waiting for noise        |
|                                |
| [ Always | ON NOISE | Silent ] |
|                                |
|  Volume  -  ====o------  +     |
|                                |
|   (  HOLD TO TALK  )           |
+--------------------------------+
```

Buttons (EN / DE): mode "Always" / "Immer"; "On noise" / "Bei Lärm"; "Silent" / "Lautlos" (taps open chips "15 min" / "15 Min", "1 hour" / "1 Std"); "Hold to talk" / "Zum Sprechen halten"; menu items in 4.6.
Texts: "Connected" / "Verbunden"; "Waiting for noise" / "Warte auf Geräusch"; "Hearing the room" / "Ich höre den Raum"; "Sound on" / "Ton läuft"; "Sound off, {n} min left" / "Ton aus, noch {n} Min"; "Sound is on again" / "Ton ist wieder an".
Hardware volume keys change the volume while monitoring (alarm stream, unverified on all OEMs); on the web the slider is a gain.
Battery of the baby unit sits in the status line only when under 15 %: "Emma's phone: 12 %" / "Emmas Handy: 12 %".

### 4.2 Noise alert screen (the monitor, loud state). Max 14 words.

Order: red edge + headline; level lights (live); speaker line; two buttons; hold-to-talk.
Primary: "I'm here". Secondary: "Silent 15 min".

```
+================================+
| THE CHILD IS LOUD       03:02  |   red edge
|   | | I | | I | | | I | |      |   lights, moving
|   [)) Sound on                 |
|                                |
|  [         I'M HERE          ] |   big, 96 dp
|  [      Silent 15 min        ] |
|  (  HOLD TO TALK  )            |
+================================+
```

EN / DE: "The child is loud" / "Das Kind ist laut"; "I'm here" / "Ich bin da"; "Silent 15 min" / "Lautlos 15 Min"; "Hold to talk" / "Zum Sprechen halten". With the other parent: line "{name} is here" / "{name} ist da" and the climb is held. After the event ends: edge turns calm, line "Sound has stopped" / "Es ist wieder ruhig", screen falls back to 4.1 by itself after 10 s (no OK button; today's OK goes). The mode switch is not on the alert screen: one decision at a time.

### 4.3 Connection alert screen. Max 16 words.

Same frame, amber then red. Order: headline; lights shown dashed (no signal); one line; "I'm here"; "Try again".
20 s: lights dashed, line "No signal" / "Kein Signal" (no sound, as today's level 1). 60 s: red edge, "Check on the child" / "Sieh nach dem Kind", beep every 10 s (receiver out of range). 180 s: loud looping alarm: "Go to the child now" / "Geh jetzt zum Kind". Buttons: "I'm here" / "Ich bin da" (5 min, then loudest stage, line "Comes back at {time}" / "Kommt wieder um {time}"); "Try again" / "Nochmal versuchen". Never covered by Silent, never shared with the other parent.
Internet breaks the analogy: a receiver out of range is a distance, here it can be the baby's wifi or ours. The line under the headline names the likely side in two words only when known: "Baby's wifi" / "WLAN beim Baby", "Your internet" / "Dein Internet".

### 4.4 Baby unit (one screen, dark). Max 12 words.

Order: light (green connected, dashed edge no receiver); one line; battery if low; hold button at the bottom.
Primary: none (the baby unit is a transmitter). Only action: "Hold to switch off" / "Zum Ausschalten halten" (hold 2 s, ring fills, then asks nothing). Lines: "Receiver is listening" / "Empfänger hört zu"; "Waiting for a receiver" / "Warte auf Empfänger"; "Receiver is not listening" / "Empfänger hört nicht zu"; low battery "Plug me in" / "Bitte ans Ladegerät". Screen dims after 30 s, any touch wakes it. No unlock gesture, no settings, no "Not my device" here. Kiosk and unlocked screen merge into this one.

### 4.5 Home. Max 20 words.

First launch: one question "Which one is this phone?" / "Was ist dieses Handy?" with "Receiver" / "Empfänger" and "Baby unit" / "Babyeinheit". The choice sticks. A phone with both roles gets a small segmented switch at the bottom ("Receiver | Baby unit").
Receiver Home order: list of saved babies (name, last used); "Add baby unit" / "Baby-Einheit hinzufügen"; gear. Whole row = start (one tap). A row shows "Start" / "Starten" as a visible label (today's row has none). Long-press or "..." on the row: "Rename" / "Umbenennen", "Forget" / "Vergessen", "Start automatically" / "Automatisch starten". At the cap, "Add" shows "Five babies saved" / "Fünf Babys gespeichert".
Baby unit Home: one big "Switch on" / "Einschalten" (or "Pair with a receiver" / "Mit Empfänger koppeln" the first time, shows the QR); list of receivers with a switch "May manage" / "Darf verwalten" and "Add receiver" / "Empfänger hinzufügen"; gear.
Gone: Favourite star, two role cards, per-row pencil + trash + kebab, "Forget all" (moves to Settings), privacy line (moves to first run).

### 4.6 Menu "..." on the monitor and Settings tree

Monitor menu (receiver): "Sensitivity" / "Empfindlichkeit" (Low, Normal, High) with the lights line moving live; "Test the alert" / "Alarm testen"; "Add a receiver" / "Empfänger hinzufügen" (manager, unlocked); "Switch off" / "Ausschalten" -> sheet "You will not hear the child." / "Du hörst das Kind dann nicht." buttons "Switch off" / "Ausschalten", "Keep listening" / "Weiter hören".
App Settings (gear on Home only; the monitor has no gear and no moon):

- Receiver: Sound plays on (System / Phone speaker); Alerts on my watch (on); Check this phone's setup; Test the alert.
- Baby unit: Do not disturb while monitoring (off); May manage (per receiver, on its row).
- Smart home (MQTT, webhook), unchanged.
- Display: Night mode (Auto), Language.
- Saved devices: Forget all.
- About.
  Sensitivity per receiver is stored on the baby unit per link (`parent-adjusts-sensitivity`), set only from the receiver.

## 5. Notification and lock screen

Lock screen = the receiver lying on the nightstand: monitor screen (4.1 / 4.2) over the lock screen, same controls; talk and "I'm here" work locked. Mode and volume: mode switch works locked (it is safe: every Silent is timed), volume via the hardware keys.
Persistent notification: "Listening to Emma" / "Höre Emma", mode as text ("On noise"), action "Silent 15 min".
Noise: title "The child is loud" / "Das Kind ist laut"; actions "I'm here" / "Ich bin da", "Silent 15 min" / "Lautlos 15 Min". Two actions (today up to three, three names).
Connection: "No signal" / "Kein Signal", then "Check on the child" / "Sieh nach dem Kind"; action "I'm here" / "Ich bin da".
Silent ended: "Sound is on again" / "Ton ist wieder an" (silent heads-up, no action).
Missed: "Noise at {time}, you did not react" / "Geräusch um {time}, keine Reaktion".
Watch gets the same notification; re-posts at each climb step, not in Silent.

## 6. Settings: kept, hidden, deleted, moved

Kept (default): Mode (On noise); Volume (60 %, floor 30 %); Sensitivity (Normal, per receiver); Sound plays on (System); Alerts on watch (on); Night mode (Auto); Language; Smart home; Do not disturb on the baby unit (off).
Hidden (stay in a "Developer" page of debug builds): heartbeat, hold, tail, test compression.
Deleted: alert presets and Custom, default per start, delays, gentle alert and its length, extra loud %, adapt volume to the room, connection tone choice (one built-in tone), flash the screen (screen always lights), Pause default, risky-default confirm, Favourite role, "Silence" sheet with remote Quiet mode.
Moved: sensitivity from the baby phone to the receiver (in progress anyway); test alert 4 entries -> 1 ("..." menu and Settings > Receiver, same sheet); night mode 2 entries -> Settings only; readiness items -> "Check this phone's setup" only, plus a single dot on the gear when something is wrong (no "+N more" banners).

## 7. Walkthroughs

a) Baby cries at 3 am, parent goes. Parent sleeps, receiver on "On noise", volume 60 %. 0 s: room sound plays at once (crying audible), screen lights, buzz. Parent half awake hears the cry, does nothing: 20 s beep + buzz, louder each 20 s. Parent grabs the phone, taps "I'm here" (one tap, one hand). Climb stops, sound keeps playing at 60 %. Parent walks, talks via "Hold to talk" if wanted (counts as "I'm here"). Child calms, 2 min quiet: screen says "It is quiet again", returns to the monitor after 10 s.
b) Awake, wants silence but keeps watch. Taps "Silent" then "15 min". Mode shows "Silent", ring runs down, line "Sound off, 15 min left". A cry: screen lights and buzz every 20 s, no sound; after 60 s of crying within 2 min, sound is on, mode snaps to "On noise". Wants to hear the room instead: taps "Always", no timer.
c) Muted, child cries again later. Silent 15 min is running; 4 min in a 30 s cry: buzz only (screen shows "Child is loud" calmly, no insistence). Ten minutes later: Silent runs out, beep + buzz + "Sound is on again". If the child is loud then, sound plays at once. Parent used "I'm here" earlier instead? Then the climb returns after 5 min from the first step, and any cry plays sound anyway.
d) Connection lost at night. 20 s: lights dashed, "No signal", nothing sounds. 60 s: red edge, beep every 10 s, "Check on the child". 180 s: loud alarm. Parent taps "I'm here": silent 5 min, "Comes back at 03:40"; at 5 min, loudest stage if still no signal. Silent mode never mutes this. Link back: chime, "Connected again, not monitored for {duration}", "It heard 1 sound".
e) Two parents, one goes. Both receivers climb. Ben taps "I'm here". Anna's receiver holds the climb, sound keeps playing at her volume, line "Ben is here". After 5 min with the child still loud and nobody touching, both climb again from the first step. Silent of one parent does not affect the other. If Ben's link drops, Anna's hold ends at once and her climb resumes.
f) First evening. Parent installs, asks "Which one is this phone?" -> "Baby unit" on the baby phone (mic permission asked right here, one card), QR shown. On the parent phone: "Receiver", QR scan, camera permission, name field, then Home shows "Emma, Start". One tap on the row: notification and full-screen permission asked as one card the first time, then the monitor says "Connected" and "Waiting for noise". Taps: role 1, scan 1, name 1, start 1, permission 1-2. A "Test the alert" prompt appears once as a card on the monitor.

## 8. Required changes

Core rules and specs (effort):

- parent-alerts: remove presets, delays, gentle window, soft rule, Pause with six ends, sticky ack, claim. Add `ReceiverMode {Always, OnNoise, Silent(until)}` in the core link state, "I'm here" with 5 min, climb restart from step 1 (L), tests and vectors.
- audio-monitoring: "Always" requires a continuous mic stream from the baby unit and a sound policy per mode (M). Event gating unchanged for "On noise" and "Silent".
- link-supervision: "I'm checking" -> "I'm here", unify constant ACK 300 s with I'm here 5 min, keep return at level 3 (S). L6 kept on purpose.
- talk-back: talk counts as "I'm here"; after-talk 30 s "Always" override instead of 60 s listen that restarts the alert (L7 removed) (M).
- Heartbeat fixed 5 s (K4 removes L1); delete the setting (S).
- parent-adjusts-sensitivity: three steps instead of a dB threshold and hold choices (S).
- device-setup / home: role question once, one list, one start (M).
- baby unit: hold-to-switch-off, no unlock gesture (S).
- monitor-over-lock-screen: absorbs the alert activity (M, already planned).
- Core L2, L3, L4, L5, L7 disappear by removal (net deletions); L8: visible "{name} is here" line; L1 by fix.
  Platform: one monitor/alert Compose surface; remove sheets ALERT_SETTING, SILENCE, PROBE intro and BANNERS; one notification per state; volume keys wired to the knob (unverified feasibility, M); Silent timer and I'm-here timer live in the core clock, platform only renders (no platform timers) (M). Web: slider = gain, mode switch identical (M).
  Copy: about 40 new keys, about 120 old keys deleted (presets, gentle, delays, pause banner, risky copy); critical-tag the alert, connection and mode lines for the 20 locales (M).
  Effort total: core L, platform L, copy M.

## 9. What gets worse or is lost (with the safety argument)

- Lost: preset "Vibrate first, sound after 1 minute", "Screen only", "Vibrate only" (no end). Safety: they all let a sleeping parent miss a cry; Silent ends by itself and sound returns after 60 s of crying. Removing delays removes L5 (a delayed channel that never starts).
- Lost: gentle window. Safety: nothing gets quieter than today; the return from Silent is "On noise", which is louder than a gentle alert. Cost: a parent who ended a pause early gets the room sound at once (plausible and honest).
- Lost: Listen 60 min and its auto-acknowledge. "Always" replaces it without acknowledging, so it can never hide a later event.
- Lost: adapt volume to the room, extra loud 0-200 %, connection tone choice, flash the screen. Cost: a parent in a loud flat loses tuning; mitigation: system alarm volume and the 30 % floor.
- Lost: remote Quiet mode request and the baby's unlock gesture. Cost: a toddler can touch the baby phone, but only a 2 s hold switches off, and switching off alerts the receiver ("Baby unit stopped") as today.
- Worse by design: Silent can last 1 h. Today Pause is 10 min (30 min max) with no buzz, and "Vibrate only" has no end; Silent buzzes and breaks through at 60 s. The 1 h is the one stretch that is longer than today's Pause (see open decision 1).
- Worse: sound plays from 0 s even when the parent only wanted a glance; a partner next to the parent hears the cry too (hardware monitors do the same; the volume knob helps).
- Worse: "I'm here" every 5 min during a long cry (replaces a sticky ack). Safer; slightly annoying.
- "Always" mode needs a constant mic stream: more baby battery use and more bandwidth over the internet (unverified size).

## 10. Where the hardware analogy breaks, and the fix

1. Phone in a pocket or locked: a receiver sits where it lights up. Fix: over-lock-screen monitor, climb to full volume, buzz, watch re-posts; volume keys act as the knob.
2. Phone is also a phone: calls and other apps steal audio, DND may hide it. Fix: alarm stream and DND bypass as today; readiness check in "Check this phone's setup" (unverified: call behaviour in code, as in inventory).
3. Two parents: hardware has two receivers that do not talk. Fix: separate mode/volume/Silent, shared "I'm here" for noise only, shown as "{name} is here".
4. Internet instead of range: faults need a reason and recover later. Fix: same "No signal" ladder with two-word cause hint; connection alert ignores every mute.
5. A hardware receiver has no "I'm here" button. Reason: a phone can go unheard for hours; the climb is the price of that, and "I'm here" is its only off.
6. A hardware receiver can be switched to zero. Here zero is replaced by Silent (timed) because a phone is not seen by a sleeping parent.

## 11. Open decisions for the owner (max 5)

1. Silent max length: 15 min and 1 h (recommended; long evenings), or 15 and 30 min (matches today's Pause cap, safer). Recommendation: 15 min and 1 h, because Silent buzzes.
2. "I'm here" duration: 5 min (recommended, one number for noise, other parent and connection) or 3 min (today's claim, more taps).
3. Volume floor 30 % (old first step): recommended; zero never allowed in "On noise" or "Always".
4. Baby unit switch-off by a 2 s hold with no confirm (recommended; dark screen, no unlock) versus keeping today's unlock-then-confirm (safer against a toddler, 3 more taps).
5. Delete the dB/hold/tail knobs completely from release builds (recommended; Sensitivity 3 steps) or keep an "Advanced" page.
