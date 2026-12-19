# Concept B: "The app always says what happens next"

Basis: the five inventories in this folder plus the brief. I did not re-read the Kotlin or Rust code; every "today" claim comes
from inventory-behaviour.md (core constants marked verified there). Unverified items are listed at the end.

## 1. Mental model (3 sentences)

1. The phone is always in one of four states: **Watching**, **Quiet**, **Gentle**, **Alert**; a fifth, **Alarm**, means the baby device is lost.
2. The top line of every screen says what the phone does now and when it changes; **Quiet is the only mute, it has a clock time, and it always ends at that time.**
3. When Quiet ends you are told, and alerts start gently for 10 minutes; a long cry (1 min) rings through Quiet at any time.

## 2. Vocabulary (one word per concept)

| Concept                                                                                                                        | EN        | DE (du)      | Replaces today                                                        |
| ------------------------------------------------------------------------------------------------------------------------------ | --------- | ------------ | --------------------------------------------------------------------- |
| App is on, noise will alert                                                                                                    | Watching  | Wacht        | "Monitoring", "Listening" (status)                                    |
| The only mute, timed                                                                                                           | Quiet     | Ruhe         | Pause, Silence, snooze, claim mute, "Alarm paused", Quiet mode (baby) |
| Hear the room live                                                                                                             | Listen    | Mithören     | Listen + after-talk listen (one thing now)                            |
| Soft start after Quiet                                                                                                         | Gentle    | Sanft        | gentle/soft alert, soft window                                        |
| What a parent phone does for baby noise                                                                                        | Alert     | Meldung      | alert, sequence                                                       |
| Baby device lost                                                                                                               | Alarm     | Alarm        | connection alert, level 1-3                                           |
| Going to the child                                                                                                             | I'm going | Ich gehe hin | "I'm going to the child"                                              |
| Baby noise                                                                                                                     | noise     | Geräusch     | sound, crying (UI says "noise" only)                                  |
| Baby-phone DND ("Quiet mode") is renamed **Do not disturb on baby device / Nicht stören am Babygerät** (frees the word Quiet). |
| Level numbers, "gate", "hold", "tail", "heartbeat", "breakthrough" never appear in the UI.                                     |

## 3. Rules (one table; every way to quiet the app)

| #                                                                                                                                             | Action (label)                                                                             | Covers                                | Ends                                                        | What brings alerts back                             | Announced by                                     |
| --------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------- | ----------------------------------------------------------- | --------------------------------------------------- | ------------------------------------------------ |
| R1                                                                                                                                            | **Quiet 10 min / Quiet 30 min** (Ruhe 10 Min / 30 Min)                                     | noise alerts on THIS phone            | at the shown clock time, or "End Quiet" tap                 | (a) clock time, (b) 60 s of loud noise inside Quiet | line, haptic, notification, see 3.1              |
| R2                                                                                                                                            | **Listen** (Mithören) = Quiet with room audio on                                           | same as R1 + live audio               | same time as R1 (10 min, "+10 min" button), or tap Stop     | same as R1                                          | same                                             |
| R3                                                                                                                                            | **I'm going** (Ich gehe hin) = Quiet 3 min on ALL parent phones, works with one parent too | all connected parents                 | 3 min, or the going parent's link drops (then back at once) | clock time                                          | line on both phones: "Anna is going. Back 03:43" |
| R4                                                                                                                                            | **Alarm quiet 5 min** (Alarm ruhig 5 Min)                                                  | connection Alarm only, this phone     | 5 min                                                       | clock time, then Alarm is at full volume (as today) | line + haptic                                    |
| R5                                                                                                                                            | Baby phone off switch                                                                      | none (baby phone cannot mute parents) |                                                             |                                                     |                                                  |
| Rules after any Quiet (R1-R3) ends, however it ended (time, End tap, long cry): **Gentle for 10 min**, always the same, shown with clock end. |
| Gentle = screen and vibration at once; audio and volume steps start after 20 s of loud noise in total. Then normal alerts.                    |
| Faults (Alarm, baby stopped, battery critical, mic silent) are never covered by R1-R3. R4 is the only quiet for a fault.                      |

### 3.1 Announcement table (every change of what the parent will hear)

| Transition                                                                                                                                         | Line shown (<= 8 words)                                    | Haptic              | Notification                                      |
| -------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------- | ------------------- | ------------------------------------------------- |
| Quiet starts                                                                                                                                       | Quiet until 03:40, then alerts again                       | 1 tick              | status notification text updates                  |
| Quiet ends (time/End)                                                                                                                              | Quiet ended. Gentle until 03:50                            | 2 short             | silent update "Quiet ended" (no sound)            |
| Long cry inside Quiet                                                                                                                              | Loud for 1 min. Quiet ended                                | long (alert)        | normal Alert                                      |
| Gentle ends                                                                                                                                        | Gentle ended. Alerts are full again                        | none                | silent update                                     |
| Listen starts / ends                                                                                                                               | Listening until 03:40, then alerts again / Listening ended | tick / 2 short      | updated                                           |
| Alert starts                                                                                                                                       | Noise since 03:02. Louder every 20 s                       | long                | high priority                                     |
| Alert delayed sound                                                                                                                                | Vibrating. Sound at 03:41 if still noisy                   | long                | high priority                                     |
| Noise stops                                                                                                                                        | Noise stopped. Watching again                              | 1 tick if screen on | "Noise 03:02, no reaction" only if nobody reacted |
| Alarm stage change                                                                                                                                 | see 4.2                                                    | per stage           | per stage                                         |
| Rule for the designer: if a state change has no line, it does not exist. All lines are produced by the core as message keys with a time parameter. |

## 4. When audio plays (one sentence) and how the UI shows it

**Room audio plays on an alert from 2 s after the alert starts at 30 %, rises every 20 s to 100 % at 80 s, and stays there; during Listen it plays at one fixed level.**
UI: the alert screen carries a volume staircase (5 bars, current one filled, next rise as a clock time in the line), a speaker icon with a pulsing ring
while audio really plays, and a crossed speaker with "Sound at 03:41" while the delay runs. Monitor: speaker icon in the status row = audio on now.

## 5. Screens

Max words are for visible copy excluding the line itself. Buttons are primary first.

### 5.1 Noise alert screen (over lock screen, dark, red `SafetyColors`)

Order: status line, timeline strip, since-time, volume staircase, buttons. Primary: **I'm going**. Max 22 words.

```
+------------------------------------------+
| Noise since 03:02. Louder every 20 s     |  <- status line (one line, 8 words max)
|                                          |
|  03:02   03:03   03:04   (=clock times)  |
|  ##|##|###|####|#####  full at 03:03:20  |  <- staircase = volume now / next
|  [speaker pulsing]  audio on             |
|                                          |
|  [        I'm going  (3 min)        ]    |  <- big, whole width
|  [ Quiet 10 min ]  [ Listen ]            |
|  second parent: "Anna is going. Back 03:43"
+------------------------------------------+
```

| Button                                                                                                                                    | EN           | DE           | Consequence sub-line (EN / DE)                      |
| ----------------------------------------------------------------------------------------------------------------------------------------- | ------------ | ------------ | --------------------------------------------------- |
| Primary                                                                                                                                   | I'm going    | Ich gehe hin | Quiet 3 min, both phones / Ruhe 3 Min, beide Handys |
| Secondary                                                                                                                                 | Quiet 10 min | Ruhe 10 Min  | Back at 03:12 / Zurück um 03:12 (time computed)     |
| Secondary                                                                                                                                 | Listen       | Mithören     | Hear the room 10 min / Raum hören, 10 Min           |
| No "Open GuardedSleep" button (the screen is the app). After the event: line "Noise stopped. Watching again", button **OK / OK**.         |
| Opening or unlocking is still not a reaction (kept: no silent state without a tap), but the line says it: "Not quiet yet. Tap I'm going". |

### 5.2 Connection Alarm screen (red full-screen, `SafetyColors`)

Order: status line, timeline strip (20 s / 1 min / 3 min times), button. Primary: **Alarm quiet 5 min**. Max 18 words.
Lines: 20 s "No signal. Alarm at 03:12 if still gone" (orange, no sound) / 60 s "Baby device lost. Loud alarm at 03:14" / 180 s "Baby device lost. Go to the child now" /
quiet "Alarm quiet until 03:45, then loud". Buttons: **Alarm quiet 5 min** (Alarm ruhig 5 Min; sub: Loud again at 03:45 / Danach wieder laut um 03:45), **Try now / Jetzt verbinden**.
Back online: line "Connected again. Not watched 4 min", one chime, **OK**.

### 5.3 Parent monitor (the home of states)

Order: status line (permanent, big, top), timeline strip (only if not plain Watching), baby name + link dot, noise level bar, dock (3 buttons), footer. Primary: depends on state (see wireframe).

```
+------------------------------------------+
| Quiet until 03:40, then alerts again     |  <- status line, ALWAYS present
| now |====== Quiet ======|~Gentle~| Alert  |  <- strip: moon, half ring, bell
| 03:30         03:40           03:50      |
|                                          |
|  Mia's room  (o) connected    [bar ||||] |
|  Sensitivity: Normal  (>)                |
|                                          |
| [ End Quiet ] [ Listen ] [ I'm going ]   |  <- dock: same 3 slots, label changes
|   alerts at once   hear room   Quiet 3 min
| Stop watching                            |
+------------------------------------------+
Watching: line "Watching. Noise alerts you at once"; dock = [Quiet 10 min][Listen][I'm going]; sub-lines: "Back at 03:40" / "Hear the room 10 min" / "Quiet 3 min".
Gentle: line "Gentle until 03:50: sound after 20 s noise"; dock first slot "Quiet 10 min".
Listening: line "Listening until 03:40, then alerts again"; dock = [Stop][+10 min][End Quiet].
```

Dock labels EN/DE: Quiet 10 min / Ruhe 10 Min; End Quiet / Ruhe beenden (sub: Alerts at once / Meldungen sofort wieder; note: ends into Gentle: line shows it);
+30 min is a second chip on the Quiet button (Quiet 30 min / Ruhe 30 Min) via long press OR a visible "30 min" chip beside it (visible chip chosen: no hidden gestures).
Tapping the active state's button always does something (End); never a dead tile. Max 28 words besides the line.
Banners: remove the 9-banner ranking; warnings (battery, readiness) sit below the dock in one "Fix N things" row, never above the status line.

### 5.4 Baby monitor (kiosk, unlocked and locked)

Status line permanent too: "Parent watching. Nothing plays here" / "Waiting for a parent. Nobody alerted" (the second is warning-coloured) / "Parent talking. Noise check paused".
Primary: **Lock screen / Sperren**. No alert sound ever (unchanged). Chips for DND: line "Do not disturb on, set by parent". Max 12 words. Sensitivity is set by the parent (parent-adjusts-sensitivity); baby shows the value read-only.

### 5.5 Home

One list of saved babies and one of saved parents; row = name + line "Last watched 03:12 yesterday" and a separate big **Start watching / Wachen starten** button (row tap no longer starts). Pencil/trash behind a "..." menu.
Add button **Add device / Gerät hinzufügen**. Favourite star removed (role picked by the order of last use). Max 6 words per row.

### 5.6 Settings tree (flat, 6 entries, no descriptions longer than 8 words)

1 Alerts, 2 Baby device (sensitivity), 3 Devices, 4 Smart home, 5 Display and language, 6 Help (replay "How it works", test). Details in section 7.

## 6. Notification and lock-screen actions

| Surface                                                                                                                                                                 | Text                                  | Actions (EN / DE)                                                    |
| ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------- | -------------------------------------------------------------------- |
| Alert notification                                                                                                                                                      | Noise since 03:02. Louder every 20 s  | **I'm going / Ich gehe hin**, **Quiet 10 min / Ruhe 10 Min**, Listen |
| Alert, 2nd parent going                                                                                                                                                 | Anna is going. Back at 03:43          | Quiet 10 min                                                         |
| Status (ongoing, silent)                                                                                                                                                | the current line of the monitor       | **End Quiet** when in Quiet; otherwise **Quiet 10 min**              |
| Alarm (lost)                                                                                                                                                            | Baby device lost. Loud alarm at 03:14 | **Alarm quiet 5 min**, Open                                          |
| Quiet ended                                                                                                                                                             | Quiet ended. Gentle until 03:50       | none (silent, replaces the status text)                              |
| Missed                                                                                                                                                                  | Noise 03:02, no reaction              | Open                                                                 |
| Labels are identical to the buttons on screens. All actions work locked (monitor-over-lock-screen). Quick-settings tile shows the line, tap = Quiet 10 min / End Quiet. |
| The old "Pause 10 min" lock action that hid what is paused becomes "Quiet 10 min" with the end time in the notification text.                                           |

## 7. Settings kept (default) / removed / moved

Keep: Alert style (2 choices: **Sound and vibration** [default] / **Vibration first, sound after 1 min**), Alert volume (Normal 100 % default / Louder 150 %),
Sound plays on (system default / phone speaker), Also alert on watch (on), Alarm tone (1 of 5), Quiet length chips (10, 30; not a setting), Test alert (Help),
Baby sensitivity (one slider per parent, in Baby device; default as today), Smart home (unchanged), Do not disturb on baby device (baby: off), Language, Display/night, Start mode, Connect automatically (per row).
Removed: Custom alert setting with per-channel delays, "Vibrate only", "Screen only" (and their risky-default confirm), Gentle on/off and length (fixed 10 min, always on),
Extra loud 0-200 % slider (two steps), Adaptive volume (hidden, off; remove after owner OK), Flash screen (kept only if a spec needs it: unverified), Heartbeat interval (fixed 5 s, K4),
noise hold seconds (fixed 5 s, parent sees only Sensitivity), audio tail (fixed 15 s), default pause length, banner 5/10/30 pause choices.
Moves: readiness advice becomes the "Fix N things" row (not in Settings); test alert exists once (Help); night mode once (Display).

## 8. Walkthroughs

a) **3 am, baby cries, parent goes.** Sees: screen on, line "Noise since 03:02. Louder every 20 s", staircase. Hears: tone, audio at 30 %. Taps **I'm going** (about 5 s in).
Phone goes silent, line "Quiet until 03:05, you're going". Parent walks, child settles. Noise stops. At 03:05 haptic 2 short, line "Quiet ended. Gentle until 03:15". If the child cries again at 03:08: screen and vibration at once, sound only after 20 s of noise. Back to Watching at 03:15 with a silent update.
b) **Awake, wants silence, keep watch.** Parent taps **Quiet 10 min** on the monitor (or lock screen). Line "Quiet until 03:40, then alerts again", strip shows the moon until 03:40. Noise shows only as a quiet bar. If crying lasts 1 min: alert rings, line "Loud for 1 min. Quiet ended". Otherwise at 03:40 two haptic pulses and Gentle starts.
c) **Muted, child cries again later.** Short cries (under 1 min in total): nothing rings, bar shows them, line stays. Crying at 03:36 for 60 s: Alert starts (gentle: screen and vibration at once, audio after 20 s loud), line "Loud for 1 min. Quiet ended". At 03:40 with no noise: Quiet ends with haptic and Gentle line.
d) **Connection lost at night.** 20 s: orange line "No signal. Alarm at 03:12 if still gone", no sound. 60 s: red screen, vibration, soft tone every 10 s, line "Baby device lost. Loud alarm at 03:14". 180 s: loud looping alarm. Parent taps **Alarm quiet 5 min**, line "Alarm quiet until 03:45, then loud". Back online: chime, "Connected again. Not watched 4 min". Quiet never mutes this alarm.
e) **Two parents, one goes.** Both phones alert. Parent A taps **I'm going**. A: "Quiet until 03:05, you're going". B: tone and vibration stop, line "Anna is going. Back 03:05". At 03:05 both phones get Gentle. If A's link drops, B alerts at once ("Anna is gone. Alert again").
f) **First evening, saved pairing.** Home, tap **Start watching** on the baby row. 20 s walkthrough plays once (section 9). Status line "Connecting. Watching in a moment", then "Watching. Noise alerts you at once". Baby side: "Parent watching. Nothing plays here". Readiness items appear as "Fix 2 things" below the dock; they do not block.

## 9. First-run walkthrough (replaces dead coach code), 20 s, once per install, skippable

Four frames, 5 s each, auto-advance, tap = next, "Skip" top right. Each frame is one icon animation on the real timeline strip plus one line (<= 8 words, localised).

1. Baby icon, waves, phone buzzes. Line: "Noise reaches you at once." / "Geräusche melden sich sofort."
2. Staircase fills from 30 % to 100 %. Line: "Louder every 20 seconds." / "Alle 20 Sekunden lauter."
3. Moon icon, clock "03:40". Line: "Quiet mutes this phone until a time." / "Ruhe schaltet dieses Handy bis zur Uhrzeit stumm."
4. Half ring then bell on the strip. Line: "Quiet ends, then gentle alerts, then full." / "Ruhe endet, dann sanft, dann laut."
   Last button: **Got it / Verstanden** (primary), **Show again in Help** is a link. A test alert is not part of it (it stays in Help, labeled with real times, not 3 s compression: see section 11).
   Replaces: the coach code, "Default for each start" text, 41-word Settings descriptions.

## 10. How explanations appear without long text

Three tools only: (1) the status line with a clock time, (2) the timeline strip (icons: moon = Quiet, half ring = Gentle, bell = Alert, siren = Alarm; always real clock times on the axis),
(3) a sub-line of 3-5 words under every button that states the consequence with a time ("Back at 03:40"). No text paragraphs in the app; "How it works" is the 4 frames again.
Strip colours come from `SafetyColors`/`--safety-*`; Quiet is never green, because it is the risky state.

## 11. Required changes (effort S/M/L)

| Item                                                                                                                                                                                         | Where                                                                            | Effort |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------- | ------ |
| Status line as core-produced message key + time param on the monitor, alert screens, notification, baby side                                                                                 | core (`link` events), ui-contract `UiContract.kt`, web store                     | L      |
| One Quiet rule: remove 120 s quiet end and link-level-1 end (L4 six ends -> time or long cry, plus End tap); remove Undo                                                                     | core pause logic; spec `parent-alerts` (pause scenarios)                         | M      |
| Gentle always 10 min after any Quiet end; remove gentle on/off and duration; accumulated 20 s loud replaces "20 s in 60 s" (K3)                                                              | core `soft_window.rs`; spec `parent-alerts`                                      | M      |
| Listen = Quiet with audio (timed 10 min, "+10 min"); remove 60 min limit, sticky `acked` (L2, L6) and after-talk special case (L7), per K1; after talk, Listen runs 60 s then ends announced | core `noise_event.rs`, `alert_sequence.rs`; spec `audio-monitoring`, `talk-back` | M      |
| I'm going works with one parent, = Quiet 3 min on all parents; drop "screen alert stays" variant                                                                                             | core `claim.rs`; spec `parent-alerts`                                            | M      |
| Presets reduced to 2, remove Custom, Vibrate only, Screen only; delayed-sound line with time (L5: sound starts only if noise is still loud at due time, line says so)                        | core `alert_sequence.rs`, platform AlertNotifications, spec `parent-alerts`      | M      |
| Heartbeat setting removed, fixed 5 s (L1, K4)                                                                                                                                                | core constants, settings, spec `link-supervision`                                | S      |
| Alarm "I'm checking" renamed Alarm quiet 5 min, timed line                                                                                                                                   | copy, ui-contract; behaviour unchanged                                           | S      |
| Banner ranking replaced by status line + one "Fix N things" row; `Banners.kt` shrinks                                                                                                        | ui-contract, app                                                                 | M      |
| Home start button, drop favourite star                                                                                                                                                       | app, web                                                                         | S      |
| Haptic and notification "Quiet ended" via core event, silent channel                                                                                                                         | platform                                                                         | S      |
| Test alert in real time units (or labeled compression), once, in Help                                                                                                                        | platform, copy                                                                   | S      |
| Walkthrough 4 frames, delete coach code, "Show again"                                                                                                                                        | app, web, locales                                                                | S      |
| Copy: about 45 strings reworded, 15 deleted, DE written, 18 other locales machine-translated; critical keys: all lines, Alarm lines, Alert actions                                           | locales (en master)                                                              | M      |
| Web: same states, haptic is `navigator.vibrate` if present; no lock-screen actions (document)                                                                                                | web                                                                              | M      |

## 12. What gets worse or is lost, and the safety argument

- **Vibrate-only and Screen-only presets removed.** Loss for a parent who shares a room and wants no sound. Argument: today these are unlimited silent states (sleep-through risk, per brief 3); Quiet has the same silence but ends at a shown time. Cost: after 10 min the phone makes sound-after-20 s again.
- **Quiet ending on 2 min quiet removed.** A parent who pauses and the baby settles gets Gentle at the clock time instead of at +2 min. Safer: the end time is predictable; the line shows it.
- **End Quiet now gives Gentle, not full alert** (today End gives full). Weaker for 20 s of loud noise. Mitigation: screen and vibration at once; 1 min of loud inside Quiet always becomes an Alert.
- **Listen no longer acknowledges the whole event.** Safer: a parent who falls asleep while Listening gets an alert at the end time, not never (today up to 60 min, then no restart for the same event).
- **I'm going now silences even the second parent's tone** (today the screen stays loud-free on B, tone stops): same, but both come back at 3 min together. Link drop of the going parent returns alerts at once (kept).
- **Custom delays, sound-in-2 min windows lost.** Power users lose control; no safety effect since all remaining delays are one fixed 60 s.
- **Gentle is not turn-off-able.** A parent who wants full alerts straight after Quiet cannot; owner decision 3 below.
- **Fixed hold 5 s and tail 15 s hidden.** Parents with too many alerts have only Sensitivity; owner decision 5.
  No fault alert (Alarm, battery, stopped, mic silent) can be quieted except R4, which returns at the loudest level (unchanged).

## 13. Open decisions for the owner (max 5, with recommendation)

1. Delete Vibrate-only / Screen-only, or keep one "Vibrate only for 1 hour" as a Quiet variant. Recommend delete; the room-sharing parent uses Quiet 30 min.
2. Quiet length chips: 10 and 30 only, or also "Until 06:00". Recommend 10 and 30; "Until" brings back long unannounced mutes.
3. Gentle always on for 10 min after Quiet (no switch). Recommend fixed; a switch recreates a hidden rule.
4. Does a long cry (60 s) ring through Quiet, or should Quiet be absolute for its time? Recommend keep the 60 s rule (safety), even though it breaks "Quiet means silent".
5. Merge noise hold and tail into the Sensitivity slider (fixed 5 s / 15 s). Recommend yes; a child with a short hold is a different product question.

## 14. Not verified

- Behaviour of Quiet/Gentle/claim/Listen interactions in the Rust core was taken from inventory-behaviour.md, not re-read; the proposed rule merges need a sim scenario each.
- Whether the web client can show the status line as a notification (limited by browser API); `Flash the screen` default and whether a spec requires it.
- Whether "Quiet" as translation survives in all 20 locales (DE "Ruhe" is an assumption); the 8-word limit in German (longer words) is not tested; 3 lines may exceed 8 words in DE.
- Battery of a permanent status notification and OS limits on silent updates at 3 am (Android 14+ notification grouping).
