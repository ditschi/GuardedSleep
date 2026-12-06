# Example map

Source: owner decision record of 2026-12-04 including the section "Revision after the critical, UX and persona reviews" (product owner; binding; the revision supersedes the first decisions where they differ). `confirmed` marks an example the owner stated with those values; where only the rule is the owner's and the clock times or counts are the planner's, the example is `proposed`. The owner then confirmed every proposed value and answered Q1 to Q12 (2026-12-04, "as recommended"); all examples are now `confirmed` and the questions are recorded as `- [x]` lines. Q13 (moved in from `complete-scenarios-parent-alerts`) was already decided there as owner decision 5. Times are seconds from the start of the alert (the moment the threshold is crossed) unless a clock time is given. Wording: the app hears noise only; examples say "noise", never what causes it.

Seams: core = Rust unit tests in `crates/guardedsleep-core/src/link` and `gs-scenario` simulation files (`crates/guardedsleep-sim/scenarios`); DSL = the Kotlin acceptance DSL over `TestPhones`; store = Android `SettingsRepository` JVM tests and web Vitest; UI = Robolectric/Compose and Vitest/Playwright as extra evidence only.

## Rule: Alert sequence — the screen stays on at normal brightness for the whole alert, one short warning tone plays, then the live audio is the alarm

### Examples

- confirmed: "Tone, then the nursery" — "Sound and vibration", threshold crossed at 0 s, no pause: the screen shows the alert at 0 s; one warning tone plays for about 2 s; right after the tone the live audio starts (exact tone length `2000 ms` is the planner's value).
- confirmed: "Screen stays on for the whole alert" — noise for 5 minutes: the alert screen stays on at normal brightness; there is no dimming.
- confirmed: "Wake lock released at the alert end" — when the alert ends or the parent pauses, the wake lock is released.

### Questions

None.

### Seam

core (`AlertChannelDue`, `AlertVolumeStep` at 2000 ms) and DSL for the screen and wake lock. Not caught: that the tone is audible on a real device (emulator gate, later).

## Rule: Volume steps and safety net — the audio never starts at zero, rises in steps, reaches full volume at the latest 90 s after the sound starts, and the tone repeats at every step until a reaction

### Examples

- confirmed: "Never silent at the start" (failure) — step 0 is greater than zero and audible in a quiet bedroom.
- confirmed: "Full volume within 90 s of the sound" — the sound starts after 1 minute (at 60 s): full volume at the latest 90 s later.
- confirmed: "Volume rises every 20 s" — sound at 0 s: audio at 2 s step 0 (after the first tone), 20 s step 1, 40 s step 2, 60 s step 3, 80 s step 4 (maximum), then it stays at 4 (owner, 2026-12-05: round 20 s marks counted from the sound start; tone and step start together, the tone plays first).
- confirmed: "Warning tone repeats at every step" — tone at 0, 20, 40, 60 and 80 s, 2000 ms each, until a reaction; after each tone the audio continues at the new step.
- confirmed: "Continued event resumes at its step" — noise stops at 45 s (step 2 reached at 40 s; the 13 s still-loud window closes at 58 s, before step 3 at 60 s), returns at 110 s: the same event continues, the audio resumes at step 2 with one short vibration and no new full-screen alert. (Owner, 2026-12-05: 50 s became 45 s after the round 20 s steps; steps advance only inside the 13 s still-loud window.)

### Questions

- [x] Q4 Step levels and interval: 5 steps at 30 / 45 / 60 / 80 / 100 % of the alert playback gain (the system alarm volume stays the ceiling), steps at 20 s marks counted from the sound start, so step 4 comes 80 s after the sound starts (owner, 2026-12-05, replacing the earlier 2 s offset). The core knows only the index 0 to 4. Owner (2026-12-04): 30 / 45 / 60 / 80 / 100 %, one step every 20 s, full volume after 80 s.

### Seam

core (the step index and tone repeats at each time, unit test with a fake clock); DSL for the gain applied on the platform. Not caught: the real loudness of step 0 on a device.

## Rule: Reaction — only Pause or Listen counts as a reaction

### Examples

- confirmed: "Opening the app is no reaction" (failure) — the parent unlocks the phone and opens the app during an alert without tapping Pause or Listen: steps and repeating tone continue.

### Questions

None.

### Seam

core (acknowledgment only through Pause and Listen inputs) and DSL.

## Rule: Presets and Custom — five presets and one Custom setting; the display is always on with no delay

### Examples

- confirmed: "Sound and vibration starts everything at once" — built-in default: at 0 s screen, vibration and tone; audio at 2 s.
- confirmed: "Vibrate first, sound after 1 minute" — screen and vibration at 0 s, tone at 60 s, audio at 62 s step 0.
- confirmed: "Screen and sound without vibration" — tone at 0 s, audio at 2 s, no vibration (like a classic monitor with level LEDs).
- confirmed: "Vibrate only" — no tone and no audio at any time.
- confirmed: "Screen only" — nothing vibrates or plays.
- confirmed: "Custom sound after 30 s" — vibration Now, sound after 30 s: tone at 30 s, audio at 32 s.
- confirmed: "Both delayed is refused" (failure) — vibration after 30 s and sound after 1 minute cannot be saved; one must be Now.
- confirmed: "No delay beyond 1 minute" — the Sound choices are Off, Now, after 30 s, after 1 minute.
- confirmed: "Delayed channel skipped after the noise stopped" (failure) — sound after 1 minute, noise stops at 20 s: at 60 s the last loud report is 40 s old (over 13 s), so no tone and no audio.

### Questions

None.

### Seam

core (channel start times and skipped channels, `gs-scenario` with fake clock); DSL for what each channel does on the parent device; store for the saved choice.

## Rule: Default setting and risky settings — the parent picks the default in Settings; a setting without sound is risky and warns once; a risky default needs confirmation

### Examples

- confirmed: "Default chosen in Settings" — "Screen and sound" is chosen; the next start uses it.
- confirmed: "Risky default needs confirmation" — choosing "Vibrate only" as default asks for the confirmation "I understand that the phone will not make a sound"; without it the previous default stays.
- confirmed: "Vibrate only warns" — the first choice shows the warning that the parent is assumed to be awake.
- confirmed: "Custom with sound off warns".
- confirmed: "Warning not repeated at the start" (failure) — the parent who saw the warning for "Screen only" starts monitoring with no dialog.
- confirmed: "Sound on shows nothing" — "Vibrate first" shows no warning.
- confirmed: migration — stored style "Sound" becomes "Sound and vibration"; stored "Vibrate only" becomes the preset "Vibrate only" and stays the default, with the warning once.

### Questions

- [x] Q12 Migration: a stored "Vibrate only" stays the default (the parent chose it) with the warning once, and is not reset to a sound setting. Owner (2026-12-04): stays the default, the warning is shown once.

### Seam

store (`SettingsRepository` JVM test, web Vitest); `AlertSetting::risks()` is a pure function in the core so both clients agree.

## Rule: State line, risky chip and quick switch — the monitor names the effect in words, a risky setting shows a never-folded chip, and a switch in 2 taps lasts for the session

### Examples

- confirmed: "State line names the effect" — "Vibrate first" shows "Alerts: screen, vibration, sound after 1 min".
- confirmed: "Hint on the monitor, one tap to switch" — "Vibrate only" active: the chip "Switch to Sound and vibration" makes it active at once and the chip goes.
- confirmed: "Chip is never folded" (failure) — a risky setting and three banners: the chip stays visible, outside "+N more".
- confirmed: "Two taps to Vibrate only" — state chip, then the preset.
- confirmed: "Switch lasts for the session" (failure) — after stopping and starting again the default applies.
- confirmed: "Back to normal during an event" — "Vibrate only" active, event at 0 s, the parent switches to "Sound and vibration" at 40 s: the tone plays at once and the audio starts at 42 s at step 0 (the new setting applies to the running event; delays counted from 0 s).

### Questions

None.

### Seam

store (session scope, pairing material test: no setting field) and core (running-event switch); DSL for the two taps.

## Rule: Pause — one tap pauses for 10 minutes from the alert screen or the notification, turns alert and automatic listening off, and counts as a reaction

### Examples

- confirmed: "One tap pauses for 10 minutes" — alert running, Pause at 00:00: audio and vibration stop, the alert closes into the monitor, the pause runs until 10:00.
- confirmed: "Pause from the notification" — the same from the notification with the phone locked, no unlock.
- confirmed: "Pause counts as a reaction" — sound after 1 minute, Pause at 20 s: the sound channel never starts.
- confirmed: "Paused by mistake" — no event, Pause on the monitor, Undo 8 s after the start works; at 9 s no Undo.
- confirmed: "Pause from a running alert" — no Undo (the pause acknowledged the event).
- confirmed: "Undo stays longer with a screen reader" — with a screen reader active, Undo is still offered at 29 s (value: Q8).
- confirmed: removed: "Stop sound", "Stop vibration", the choice dialog, "Stop for this event" with warning and confirmation.

### Questions

- [x] Q8 Undo stays offered for at least 30 s while a screen reader is active (the system accessibility timeout may make it longer). Owner (2026-12-04): at least 30 s.

### Seam

core (pause start, acknowledgment, no further channel starts) and DSL; the notification action: JVM test of the intent plus emulator gate later.

## Rule: Pause banner — one sentence with a clock time, 5 / 10 / 30 minutes and End

### Examples

- confirmed: "Monitor view during a pause" — status, a quiet noise indicator with the level, the pause banner.
- confirmed: "Banner sentence names the time" — paused at 03:30 for 10 minutes: "Paused until 03:40, or after 2 min of quiet"; in the soft phase "Gentle alerts until 03:50".
- confirmed: "Banner changes the duration" — 10-minute pause at 00:00, 30 picked at 04:00: the pause ends at 34:00 (counted from the tap).
- confirmed: "Banner ends the pause" — End ends it at once.

### Questions

None.

### Seam

core (`ChangePause`, `PauseEnded` reasons, the clock times in the events) and UI (banner, test ids).

## Rule: Pause end — the first of 2 minutes of quiet or the duration; at the end of the duration with noise present a soft alert starts; the end is stored

### Examples

- confirmed: "Pause ends while noise continues" — 10-minute pause, last loud report 13 s before the end: a soft alert starts at once (screen and vibration; tone and audio after 20 s of loud time within 60 s, owner 2026-12-05).
- confirmed: "Noise stopped 14 s before the pause ends" — last loud report at 09:46: no alert, the pause just ends (13 s = 3 s still-loud window plus the 10 s heartbeat interval).
- confirmed: "Pause ends after 2 minutes of quiet" — pause during an event at 00:00, last loud report at 01:00: the pause ends at 03:00, soft window opens.
- confirmed: "Quiet rule waits for noise" — pause from the monitor, no event, 5 minutes of silence: not ended by quiet; noise 02:00 to 03:00, then quiet: ends at 05:00.
- confirmed: "Duration ends in quiet" — ends at 10:00 with no alert and no window.
- confirmed: "Pause survives a restart" — the end time is stored and kept.
- confirmed: "Expired pause after a restart (failure)" — the stored end time has passed: no pause is restored, the next noise starts the normal alert sequence.
- confirmed: "Wall clock changes during a pause" — a 10 minute pause, the phone clock set back by 1 hour: the pause still ends after 10 minutes (the core counts the duration on its own clock; the platform restores the remaining time).

### Questions

- [x] Q10 After a pause ended by its duration with noise present, or by a breakthrough, does the soft window also stay open for later bursts? Owner (2026-12-04): only a quiet end opens the soft window.
- [x] Q13 Expired pause after a restart and the wall clock change (moved from `complete-scenarios-parent-alerts`): an expired stored pause is dropped and a clock change never moves a running pause. Owner decision 5 (2026-12-04, confirmed in `complete-scenarios-parent-alerts`): yes; the elapsed clock runs the pause while the app lives, wall time only carries the end over a restart.

### Seam

core (fake clock; boundary 13 s and 14 s; the quiet rule only after noise during the pause). Not caught: process restart persistence on a device (JVM store test).

## Rule: Pause breakthrough — 60 s of loud time within 2 minutes ends the pause and starts a soft alert

### Examples

- confirmed: "Loud for 60 s ends the pause" — the noise stays loud from 02:00 to 03:00: the pause ends at 03:00, a soft alert starts.
- confirmed: "Intermittent noise breaks through" — bursts of 20 s at 02:00, 02:40 and 03:20: the pause ends at 03:40 (60 s of loud time within 2 minutes), a soft alert starts.
- confirmed: "Short noise keeps the pause" — 40 s of noise: nothing changes.

### Questions

- [x] Q5 Breakthrough counts 60 s of loud time accumulated within 2 minutes, not in a row. Owner (2026-12-04): as recommended, the same accumulated logic as the soft window.

### Seam

core (fake clock, 60 s boundary within the 2 minute span, the same accumulation as the soft window).

## Rule: Missing data is not quiet — silence from the link never ends a pause through quiet; link loss ends the pause

### Examples

- confirmed: "No reports are not quiet" (failure) — after a noise event the baby unit sends nothing for 3 minutes: the pause is not ended through quiet.
- confirmed: "Link loss ends the pause" (failure) — the connection reaches a loss level: the pause ends and the connection alert applies.

### Questions

- [x] Q7 The pause ends at connection level 1 (the first sign, "still trying"), not only at level 2 or 3. Owner (2026-12-04): level 1.

### Seam

core (reports with gaps; link level input) and DSL (`TestPhones` link loss).

## Rule: Listen — manual Listen stays available during a pause and acknowledges a running event

### Examples

- confirmed: "Listening while paused" — pause from 00:00, Listen at 02:00: audio at the listen level, the pause banner stays, the pause still ends at 10:00 or through quiet.
- confirmed: "Listen before the delayed sound" — sound after 1 minute, Listen at 30 s: no tone at 60 s; the audio plays at the listen level.

### Questions

None.

### Seam

core (pause unaffected, acknowledgment) and DSL (`listens`).

## Rule: Soft alert window — after a pause ended through quiet, a new alert is soft: display and vibration at once, tone and audio after loud time accumulated

### Examples

- confirmed: "Leaving the room after a nap" — the pause ended through quiet at 00:00, noise from 02:00 on: screen and vibration at 02:00, tone at 02:20, audio at 02:22 at step 0 (with 20 s; Q1).
- confirmed: "Short noise stays gentle" — 15 s of noise: no tone and no audio.
- confirmed: "Bursts count together" — bursts of 8 s at 02:00, 02:22 and 02:44: the tone plays at 02:48 (20 s loud within 60 s). Owner (2026-12-05): gaps of 12 s (02:00, 02:20, 02:40) count as still loud under the 13 s rule, so the example uses gaps above 13 s.
- confirmed: "Delays never add up" — sound after 30 s inside the window: tone at 02:30, not at 02:50 (the longer of the two applies).
- confirmed: "Window over" — default window 10 minutes: noise at 10:01 is a normal alert.
- confirmed: "Only a quiet end opens the window" — a pause ended by End, Undo or the duration in quiet: the next alert is normal.
- confirmed: "Window survives a restart" — the window end is stored.
- confirmed: "Switched off" — with the soft alert off a new alert is normal.
- confirmed: "Window set to 5 minutes".

### Questions

- [x] Q1 The loud time that starts tone and audio: 20 s within 60 s (planner recommendation) or 15 s (the owner asked to reconsider; final value to confirm). Owner (2026-12-04): 20 s of loud time accumulated within 60 s.
- [x] Q6 Window choices 5, 10 (default), 20 and 30 minutes. Owner (2026-12-04): 5 / 10 (default) / 20 / 30 minutes.

### Seam

core (window, the cumulative loud time, fake clock, `SoftWindow` events) and store (setting). Not caught: whether the explanation text is understood.

## Rule: Output and readiness — output follows the system route, the state line names a non-phone output, the fallback is the phone speaker, readiness covers the alert path

### Examples

- confirmed: "Headphones are the output" — wired headset connected, output "System default": state line "Alerts on headphones".
- confirmed: "Bluetooth speaker is named, not called headphones" — "Alerts on Bluetooth: {device name}"; Bluetooth cannot be told apart from a speaker, so the device class is never used. The name is shown on screen only, never logged or sent.
- confirmed: "USB audio is the output" — "Alerts on USB audio".
- confirmed: "Headphones disconnect" — fallback to the phone speaker, hint "Headphones disconnected, alerts now on the phone speaker".
- confirmed: "Bluetooth disconnects" — hint "Bluetooth disconnected, alerts now on the phone speaker".
- confirmed: "Device name stays out of logs and messages" (AGENTS section 7.6; canary scan extended).
- confirmed: "Web makes no route claim" — the browser does not expose the route reliably.
- confirmed: "Low alarm volume" — alarm volume 20 %: readiness names it and offers to raise it.
- confirmed: "Silent mode and Do Not Disturb" — both listed by readiness.

### Questions

- [x] Q2 Confirm the output proposal. Owner (2026-12-04): confirmed; route wording per type, Bluetooth never called headphones.
- [x] Q3 "Speaker only" stays as an explicit parent choice (the app never forces it by itself). Owner (2026-12-04): yes, the setting stays, named "Always on the phone speaker".
- [x] Q9 "Low alarm volume" means at or below 30 %. Owner (2026-12-04): at or below 30 %.

### Seam

DSL (`TestPhones` route and volume fakes) and store; the core knows nothing about routing. Not caught: real Bluetooth behaviour (hardware tests). A reliable web route signal was not found; if one appears, ask the owner before specifying it.

## Rule: Missed alert notification and test alert — an unreacted event leaves a notification; the test compresses the delays

### Examples

- confirmed: "Unreacted event leaves a notification" — an event at 03:02 ends without Pause or Listen: "Noise 03:02, no reaction".
- confirmed: "Reacted event leaves none".
- confirmed: "Test compresses the delays" — "Vibrate first" tests with the tone 3 s after the start and ends within 30 s (value: Q11).
- confirmed: "Test in discreet style" — "Vibrate only" test names the setting, vibrates, no tone, no audio.

### Questions

- [x] Q11 The test compresses every delay and step interval to 3 s. Owner (2026-12-04): 3 s per step or delay.

### Seam

core (event end without reaction; the test as a normal event with compressed constants) and DSL.

## Rule: Screen flash — an optional flash accompanies alerts and fault alerts

### Examples

- confirmed: "Flash on an alert" — flash on, a noise alert starts: the screen flashes while the alert runs.

### Questions

None.

### Seam

DSL and UI (the flash is presentation; the core only sends the same events).

## Rule: Fault alerts stay on — connection loss, baby unit stopped and battery warnings ignore settings, pause and the soft window, and use all channels

### Examples

- confirmed: "Connection lost during a pause" (failure) — a pause runs and the connection reaches level 3: the alarm sounds as without a pause.
- confirmed: "Connection lost with a screen-only setting" (failure) — "Screen only" and level 3: the audible alarm with Do Not Disturb bypass starts, and the phone vibrates.
- confirmed: "Baby battery critical during a pause" (failure) — below 5 %: the battery alert shows and sounds.

### Questions

None.

### Seam

DSL (link loss and battery on `TestPhones`) with the core for the pause scope. Not caught: Do Not Disturb bypass on a real device (emulator gate).
