# Concept A: ONE QUIET BUTTON

Basis: the inventories and logic notes in this folder. I did not re-read Kotlin, Svelte or core code. Everything about
"today" comes from `inventory-behaviour.md` (C/S marks) and `logic-core.md`. Unverified points are listed in section 11.

## 1. Mental model (3 sentences)

1. When the baby is loud, your phone buzzes and plays the baby's room, getting louder for about a minute.
2. One button, **Quiet**, stops that now and keeps this app quiet for 10 minutes; it comes back at the time shown, or
   earlier if the baby keeps crying for a minute, and it always tells you with a buzz.
3. A lost connection is different: it can only be quieted for 5 minutes, then it returns louder.

## 2. The rules (one table)

Only ONE way to quiet exists: tap **Quiet**. Same button on alert screen, monitor, notification, lock screen, tile.

| What                                                | Rule                                                                                                                                                                                                                                     | Today it was                                                                                                    |
| --------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| Quiet (noise)                                       | Stops sound and vibration of ALL parent phones for 10 min. Tapping again restarts the 10 min. The chip shows the end time.                                                                                                               | Pause (this phone only, 10 min, 5/10/30 chips, cap 30), Listen-as-ack (60 min), claim (180 s, other phone only) |
| Comes back (noise)                                  | Exactly two causes, both shown the same way: (a) the time on the chip is reached, (b) the baby is loud 60 s within 120 s ("keeps crying"). Then normal alert from the start of the ramp + one buzz + notification "Alerts are on again". | 6 pause ends (time, 2 min quiet, breakthrough, link level 1, End, Undo) x gentle/full                           |
| Quiet (connection)                                  | Silences the connection alarm of THIS phone for 5 min, then it returns at the loud level. Same button, same word, chip says "until 03:12".                                                                                               | "I'm checking" / "Alarm paused" (300 s)                                                                         |
| What Quiet never covers                             | Connection alerts, baby battery, mic silent, baby stopped always alert, whatever Quiet is on.                                                                                                                                            | same                                                                                                            |
| Talk                                                | Holding Talk counts as Quiet (starts the 10 min if off). Listening after talk is dropped.                                                                                                                                                | after-talk listen 60 s that restarted the alert (L7)                                                            |
| Listen                                              | Plays the room on this phone. Has NO effect on alerts. Stops on Stop, link loss, or leaving the monitor.                                                                                                                                 | Listen = acknowledge for whole event, 60 min cap                                                                |
| Claim "I'm going"                                   | Deleted as a button. Quiet from either parent is shared, and the other phone shows "{name} quieted this".                                                                                                                                | claim, 180 s, mutes other phone only                                                                            |
| Pause end "quiet 2 min"                             | Removed.                                                                                                                                                                                                                                 | quiet end opens gentle window                                                                                   |
| Gentle window (soft rule 20 s loud in 60 s, 10 min) | Removed. The ramp start (30 %) is the gentle start.                                                                                                                                                                                      | soft alert, 3rd loudness accumulator                                                                            |
| Breakthrough 60 s / 120 s                           | KEPT, now the only early comeback, announced.                                                                                                                                                                                            | silent                                                                                                          |
| Event end 120 s quiet                               | KEPT, internal, not shown. Missed-alert notice kept.                                                                                                                                                                                     | same                                                                                                            |
| Still-loud 13 s freeze, release 2 s, ramp step 20 s | KEPT internal (core), no UI.                                                                                                                                                                                                             | same                                                                                                            |
| Heartbeat setting 5..15 s                           | Removed, fixed 5 s (K4, fixes L1).                                                                                                                                                                                                       | setting                                                                                                         |
| Link levels 20 s / 60 s / 180 s                     | KEPT internal. UI shows two states only: "Trying" (orange, 20 s) and "No connection" (red, from 60 s).                                                                                                                                   | same                                                                                                            |
| Delayed channel (L5)                                | Delayed sound starts at 60 s after event start if the event still runs, loud right now or not.                                                                                                                                           | never started if quiet at the due moment                                                                        |
| Sticky ack (L2, L6)                                 | Gone. After Quiet ends, the next loud report is a fresh alert at ramp start.                                                                                                                                                             | acked kept for whole event, capped level                                                                        |
| Undo (8 s / 30 s)                                   | Removed: tap the chip to end Quiet. One toggle.                                                                                                                                                                                          | Undo only without event                                                                                         |

Timers left for a parent to know: 10 min (noise Quiet), 5 min (connection Quiet). Everything else is invisible.

## 3. When audio plays (one sentence) and how the UI shows it

"The room sound plays on your phone when the baby has been loud for 5 seconds (alert) or when you tap Listen, and never
while Quiet is on."
UI: a single sound strip with the words "Playing the room" and a level bar, shown on the alert screen and monitor only
while audio plays. A speaker icon in the status line is on/off with the same meaning. Quiet on = strip replaced by chip
"Quiet until 03:40". Listen while Quiet is on is allowed (you chose it); strip shows "Listening".

## 4. Alert profiles (replaces 5 presets + Custom + gentle + delays + gain + adaptive volume)

Two profiles, setting "Alert style", default "Wake me":

- **Wake me**: screen + vibration at 0 s, tone + room sound at 2 s, ramp 30/45/60/80/100 % of system alarm volume every 20 s.
- **Gentle**: screen + vibration at 0 s, tone + room sound only at 60 s, then the same ramp.
  No profile without sound exists. Awake and wanting silence = Quiet, not a profile. Wearable re-alert follows the ramp, always on.

## 5. Screens

Word limits are per screen, without the status bar. German is du form.

### 5.1 Noise alert screen (max 12 words)

Order: title, time, sound strip, QUIET (primary), Listen (secondary), open link.

```
+--------------------------------+
|            03:02              |
|        Baby is loud            |
|   )))  Playing the room  |||   |
|                                |
|  +--------------------------+  |
|  |                          |  |
|  |          QUIET           |  |
|  |      for 10 minutes      |  |
|  |                          |  |
|  +--------------------------+  |
|          [ Listen ]            |
|         Open the app           |
+--------------------------------+
```

| Element                                                                                                              | EN                      | DE                          |
| -------------------------------------------------------------------------------------------------------------------- | ----------------------- | --------------------------- |
| Title                                                                                                                | Baby is loud            | Baby ist laut               |
| Sub (since)                                                                                                          | since 03:02             | seit 03:02                  |
| Primary                                                                                                              | Quiet / for 10 minutes  | Leise / für 10 Minuten      |
| Secondary                                                                                                            | Listen / Stop listening | Mithören / Mithören beenden |
| Link                                                                                                                 | Open the app            | App öffnen                  |
| Other parent quieted                                                                                                 | Anna quieted this       | Anna hat auf leise gestellt |
| Ended                                                                                                                | Sound stopped / OK      | Wieder ruhig / OK           |
| Primary fills at least 40 % of the screen height, reachable with thumb. Back does nothing. Opening the app is not a  |
| reaction; the ramp keeps climbing (kept, safety). If another parent quieted: sound stops, screen stays with name and |
| time, and the button turns into the chip "Quiet until 03:12 . tap to end".                                           |

### 5.2 Connection alert screen (max 14 words)

Order: title, instruction, status, QUIET, secondary none.

```
+--------------------------------+
|      No connection to          |
|        the baby                |
|      Go to the baby.           |
|  Alarm gets louder at 03:15    |
|  +--------------------------+  |
|  |          QUIET           |  |
|  |       for 5 minutes      |  |
|  +--------------------------+  |
+--------------------------------+
```

EN: "No connection to the baby" / "Go to the baby." / "Louder at {time}" / "Quiet, for 5 minutes".
DE: "Keine Verbindung zum Baby" / "Geh zum Baby." / "Lauter um {time}" / "Leise, für 5 Minuten".
After tap: title unchanged, line "Quiet until 03:12. Then it is loud again." / "Leise bis 03:12. Dann wird es wieder laut."
Orange "Trying" (20 s..60 s) is a status strip on the monitor, no screen, no sound, as today.
Not-connected-yet chain (setup phase): reduced to one soft tone every 30 s up to 5 min, then the same red screen with
"Keep trying" / "Stop monitoring" ("Weiter versuchen" / "Beenden"). I could not check which wording is final.

### 5.3 Parent monitor (max 25 words)

Order: baby name + link state, STATUS CARD (one of 3 states), Quiet button, Listen button, Talk, small "Alert style" line, Stop.

```
+--------------------------------+
|  Emma           * Connected    |
|--------------------------------|
|   Listening for Emma           |   state A (normal)
|   Last sound 02:41             |
|   [ level bar ..........  ]    |
|                                |
|  +--------------------------+  |
|  |          QUIET           |  |   becomes chip when on:
|  +--------------------------+  |   "Quiet until 03:40 . tap to end"
|   [ Listen ]    [ Talk (hold) ]|
|                                |
|   Alerts: Wake me  >           |
|   Sensitivity: Normal  >       |
|  ------------------------------|
|             Stop               |
+--------------------------------+
```

State B (Quiet on): card text "Quiet until 03:40", button label "Alerts on" (ends Quiet), under it "Comes back if Emma cries for 1 min."
State C (connection trouble): orange strip "Trying to reach Emma", no other change.

| Element                                                                                                                    | EN                             | DE                                                                             |
| -------------------------------------------------------------------------------------------------------------------------- | ------------------------------ | ------------------------------------------------------------------------------ |
| Card                                                                                                                       | Listening for {name}           | Ich höre auf {name}                                                            |
| Last                                                                                                                       | Last sound {time}              | Letztes Geräusch {time}                                                        |
| Primary                                                                                                                    | Quiet                          | Leise                                                                          |
| On state                                                                                                                   | Quiet until {time}             | Leise bis {time}                                                               |
| End                                                                                                                        | Alerts on                      | Alarm an                                                                       |
| Rule hint                                                                                                                  | Back if {name} cries for 1 min | Zurück, wenn {name} 1 Min weint                                                |
| Listen                                                                                                                     | Listen / Stop                  | Mithören / Stopp                                                               |
| Talk                                                                                                                       | Hold to talk                   | Halten zum Sprechen                                                            |
| Alerts line                                                                                                                | Alerts: {style}                | Alarm: {style}                                                                 |
| Sensitivity                                                                                                                | Sensitivity: {Low/Normal/High} | Empfindlichkeit: {Niedrig/Normal/Hoch}                                         |
| Stop                                                                                                                       | Stop                           | Beenden (confirm: "Stop monitoring?" / "Überwachung beenden?" + Stop / Weiter) |
| The banner stack and "+N more" are gone; at most ONE notice line sits under the header (fault first: battery, mic, setup), |
| because there are only 3 sources: baby fault, setup gap (readiness), connection. Readiness is a single line                |
| "Setup incomplete >" (DE "Einrichtung unvollständig >") that opens the device check.                                       |

### 5.4 Baby monitor (max 12 words)

Order: status line, level bar, Lock screen (primary), Stop. Unlocked: "Parent is listening" / "Waiting for a parent" /
"Parent not listening" ("Eltern hören zu" / "Warte auf Eltern" / "Eltern hören nicht zu"), button "Lock screen" /
"Bildschirm sperren", "Stop" / "Beenden". Removed from the unlocked baby screen: facts list, Last talk, "Not my device",
"Let another join" (moves to Settings > People), hint text. Kiosk (locked) unchanged: edge mark, no copy, no sound.
Baby side gets no Quiet effect, never makes sound.

### 5.5 Home (max 15 words)

One list of saved connections, role grouped by icon only, one row = Start (name, last used). Row has no pencil, trash or
kebab: long-press opens "Rename / Forget / Auto-connect". Buttons: "Add device" ("Gerät hinzufügen"), gear. Favourite star
deleted (Home opens the last used connection after the first start, with "Change" top left). Privacy line only on first run.

### 5.6 Settings tree (3 pages, replaces ~12 sections)

1. **Alerts**: Alert style (Wake me / Gentle), Sensitivity (Low / Normal / High + live level, per parent link), Test alert, Device check.
2. **Devices**: this device's name, Connect automatically (per saved baby), People (let another join, manage places), Do not
   disturb on baby (was "Quiet mode"; renamed so "Quiet" means one thing).
3. **App**: Language, Night display, Smart home outputs (MQTT, webhook, behind "Advanced").
   Test alert lives ONLY here (and on first run). Night mode only here.

## 6. Notifications and lock screen

| Notification                                                                                                           | Text                                 | Actions (max 2)                          |
| ---------------------------------------------------------------------------------------------------------------------- | ------------------------------------ | ---------------------------------------- |
| Noise (high, full-screen)                                                                                              | "Baby is loud" / "Baby ist laut"     | **Quiet** / **Leise**, Listen / Mithören |
| Connection lost (red, from 60 s)                                                                                       | "No connection to the baby"          | **Quiet** / **Leise**                    |
| Quiet running (low, ongoing, replaces foreground text)                                                                 | "Quiet until 03:40"                  | Alerts on / Alarm an                     |
| Quiet ended                                                                                                            | "Alerts are on again" + one buzz     | none                                     |
| Missed                                                                                                                 | "Noise at 03:02. You did not react." | none                                     |
| Quiet works on the locked phone (needs `monitor-over-lock-screen`, in progress) with no unlock. "Alerts on" also works |
| locked: ending Quiet raises safety, so no unlock needed. Starting Quiet from the lock screen is the same touch it is   |
| today (Pause 10 min), now for the same length and with a visible end.                                                  |

## 7. Settings kept, deleted, moved

Kept (default): Alert style (Wake me), Sensitivity (Normal, per parent link, `parent-adjusts-sensitivity`), Language
(system), Night display (auto), Connect automatically (off), Smart home outputs (off, hidden), Do not disturb on baby (off),
Test alert (action), Device check (action).
Deleted: five presets and Custom, "Vibrate only", "Screen only" (risky ones, no more warning flow), gentle alert + window
length, Extra loud alerts 0-200 %, Adaptive volume, Alert sound plays on (route), Connection tone choice (one tone),
Flash the screen, Wearables switch, Noise-must-last (hold, fixed 5 s), Audio tail (fixed 15 s), heartbeat, Quiet-mode
status lines, Favourite, risky-default confirm, pause length chips, banner stack, first-run coach (dead code).
Moved: Test alert x4 into one place, Night mode x2 into one, "Let another join" to Devices > People, sensitivity
to the monitor line (one tap).

## 8. Walkthroughs

**a) Baby cries at 3 am, parent goes.** 0 s phone buzzes, screen on, "Baby is loud", room sound at low volume at 2 s.
Parent taps the huge **Quiet** (one thumb, no unlock). Sound and buzz stop; monitor chip "Quiet until 03:12". The other
parent's phone also stops and says "Anna quieted this". Parent walks, settles the baby, comes back: Quiet ends by time,
"Alerts are on again" buzz. If the baby keeps crying for a minute meanwhile, alert returns with a buzz before the time.
**b) Awake, wants silence but keeps watch.** Taps **Quiet** on the monitor. Chip "Quiet until 03:40, back if Emma cries
for 1 min". Wants longer: taps Quiet again, clock restarts. Wants alerts earlier: taps "Alerts on". Short noises never
disturb; one minute of crying always does. This is the only awake mode (no "Screen only").
**c) Muted, child cries again later.** Under 1 min of crying: nothing (as today). 1 min of loud in 2 min: alert from ramp
start 30 %, one buzz, notification "Alerts are on again", chip gone. If Quiet runs out first: the same buzz and note.
Tap Quiet again = new 10 min. No gentle/full difference, no hidden window.
**d) Connection lost at night.** 20 s orange strip, silent. 60 s red screen, buzz, soft tone every 10 s, "Go to the
baby." 180 s loud alarm until **Quiet**. Quiet gives exactly 5 min, shown "Quiet until 03:15. Then it is loud again."
At 03:15 the loud alarm starts at once if still no link. Noise Quiet does not mute this. Link back: chime once,
"Connected again. Not monitored for 4 min." plus "It heard 1 sound."
**e) Two parents, one goes.** Both phones alert. Anna taps **Quiet**. Ben's phone stops sound and buzz at once; the screen
shows "Anna quieted this", chip "Quiet until 03:12". If Anna's phone loses the link, Ben's Quiet stays (cost, see 10)
until time or breakthrough; connection alerts for Anna's phone are independent. Ben may tap "Alerts on" to take over.
**f) First evening.** Install, pick "Baby" or "Parent" (2 cards). Baby phone: show QR (one screen, privacy line once).
Parent phone: allow permissions in ONE combined "Allow all" (mic, camera, notifications, full-screen, battery), scan,
name the baby (skippable), tap "Start". Monitor shows "Listening for Emma", test alert offered once ("Try an alert",
"Alarm testen") at the end. Two taps after the scan to "monitoring runs". Next evening: Home opens the last connection
with a single "Start" tap ("Start" / "Starten").

## 9. Required changes (S/M/L)

| Item                              | Change                                                                                                                                                                                    | Effort |
| --------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------ |
| spec `parent-alerts`              | Replace Pause, Listen-ack, claim, gentle window, quiet end by one Quiet requirement, two comeback rules. Delete scenarios on soft window, quiet end, pause end reasons, undo, after-talk. | L      |
| core `noise_event.rs`             | Remove L2 sticky ack, L6 level cap, L7 talk-restart; pause = fixed timer + breakthrough; Quiet shared across parent links (hub); announce end as event.                                   | L      |
| core `soft_window.rs`             | Delete.                                                                                                                                                                                   | S      |
| core `alert_sequence.rs`          | Two profiles; fix L5 (delayed start by event age); drop custom delays, gain, adaptive.                                                                                                    | M      |
| core `claim.rs`                   | Delete; replace by shared Quiet message in the existing claim transport (baby hub or sync message).                                                                                       | M      |
| spec `link-supervision`           | "I'm checking" becomes Quiet with 5 min; one UI word. Remove heartbeat setting (L1, K4). Core ack stays 300 s.                                                                            | S      |
| spec `audio-monitoring`           | Listen does not acknowledge; remove 60 min and the after-talk listen; fix hold 5 s and tail 15 s.                                                                                         | M      |
| spec `talk-back`                  | Talk starts Quiet; no after-talk listen.                                                                                                                                                  | S      |
| spec `parent-adjusts-sensitivity` | Keep, 3 steps over hold/threshold, per link. Only UI name changes.                                                                                                                        | S      |
| platform (Android)                | Rebuild alert screens, monitor, notifications, tile (one action), settings (3 pages), Home; remove banner stack; end-of-Quiet buzz channel; sensitivity line.                             | L      |
| platform (web)                    | Same models; end-of-Quiet shown as tab title + notification if allowed; remove dead "Stop sound" code.                                                                                    | M      |
| copy                              | About 45 strings removed, 25 added (Quiet, Alerts on, Wake me, Gentle ...). Re-translate 20 locales; critical keys: Quiet, Alerts on, No connection.                                      | M      |
| sim, vectors                      | New scenarios: Quiet shared, breakthrough announce, L5 fix. Bless traces.                                                                                                                 | M      |

## 10. What gets worse or is lost, and the safety argument

- **Shared Quiet (largest trade-off).** Ben cannot be the backup while Anna handles it; if Anna falls asleep at the cot,
  Ben's phone is quiet for the rest of the 10 min. Today claim re-alerted Ben after 180 s. Mitigation: breakthrough
  (1 min of crying) rings both phones; Ben sees the chip with Anna's name and can tap "Alerts on". Residual risk is real:
  3 min of whimpering under 60 s total loud is not heard by Ben. Same as a solo pause today.
- **No per-phone Pause, no 30 min Pause.** A parent who wants 30 min silence taps 3 times. Cost: taps. Benefit: one rule.
- **Quiet end by 2 min of quiet removed.** Today early return when the room turns quiet; now Quiet always lasts 10 min.
  Safety: this makes it slightly easier to sleep through the first minute of a new cry, but breakthrough (60 s) and the
  buzz at end remain. Equal to today's worst case (a pause that does not end by quiet).
- **Listen no longer acknowledges.** Parent who listens still gets the ramp to 100 %. Safer than today (Listen used to
  stop all alerts for 60 min). Cost: a parent listening on purpose must tap Quiet too.
- **Gentle window and gentle ending deleted.** After Quiet the alert starts at ramp 30 %, not full; same as a normal start.
  Lost: gentle alert only after 20 s loud; now starts at once at low volume. More wake-ups, not fewer.
- **Risky profiles deleted** (Vibrate only, Screen only). Removes a way to sleep through. Cost: parents who used them
  awake now use Quiet (alert returns on 1 min of crying, they could not get that before).
- **Gain 0-200 % and adaptive volume deleted.** Cannot exceed system alarm volume; if the phone is quiet the device check
  warns (alarm volume). Loss for users with loud rooms who relied on 200 %.
- **Connection Quiet keeps 5 min and returns loud**: unchanged. The word is now shared with noise Quiet, a risk of
  confusion: chip text says what it covers ("No connection: quiet until 03:15").
- **Sensitivity 3 steps, hold/tail fixed.** Power users lose fine tuning; baby cannot be tuned per child beyond 3 steps.
- **Wearable and sound route options gone.** A parent who wants sound on the phone speaker only while wearing earbuds loses it.

## 11. Open decisions for the owner (max 5)

1. Shared Quiet between parents (vs per phone + info line). Recommendation: shared, because it is the only way to remove
   "claim"; accept the residual risk and keep breakthrough. Fallback: shared but ends early if the quieting parent's link drops.
2. Quiet length: 10 min noise, 5 min connection, tap again to restart. Recommendation: yes; no chips.
3. Remove risky profiles and gain >100 %. Recommendation: remove; Quiet covers the awake case.
4. Breakthrough threshold 60 s in 120 s: keep or lower to 30 s. Recommendation: lower to 40 s once the owner confirms on
   hardware; it is the only real safety net during Quiet.
5. Does Talk start Quiet automatically? Recommendation: yes; otherwise a parent talking to the baby gets alerted by the
   baby's own crying.

## 12. Could not verify

Kotlin and Svelte behaviour (notification actions on locked screens, tile), whether the baby hub can relay a shared Quiet
without new wire messages, how breakthrough interacts with multiple parent links, the German strings against the locale
files and character limits on 20 locales, and whether `link-supervision` allows renaming "I'm checking" without a spec scenario rewrite.
