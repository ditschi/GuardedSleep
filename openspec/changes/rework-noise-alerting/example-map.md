# Example map

Source: owner decision record of 2026-12-04 (product owner; binding). `confirmed` marks an example the owner stated with those values; where only the rule is the owner's and the clock times are the planner's, the example is `proposed`. Every example or value that the planner added is `proposed`: the planner takes the open questions to the owner before the specs are final. Questions are numbered Q1 to Q21 and repeated in `design.md` ("Open questions for the owner"). Times are seconds from the start of the alert (the moment the threshold is crossed) unless a clock time is given. Wording: the app hears noise only; examples say "noise", never what causes it.

Seams: core = Rust unit tests in `crates/guardedsleep-core/src/link` and `gs-scenario` simulation files (`crates/guardedsleep-sim/scenarios`); DSL = the Kotlin acceptance DSL over `TestPhones`; store = Android `SettingsRepository` JVM tests and web Vitest; UI = Robolectric/Compose and Vitest/Playwright as extra evidence only.

## Rule: Alert sequence — a noise alert shows the screen for as long as it lasts, plays one short warning tone, and then the live audio from the baby device is the alarm

### Examples

- confirmed: "Tone, then the nursery" — default profile, threshold crossed at 0 s, no pause: the screen is on and shows the alert at 0 s; one warning tone plays for about 2 s; right after the tone the live audio starts. (the 2 s value is "about 2 s" in the decision; exact `2000 ms` is Q1)
- confirmed: "Screen stays on for the whole alert" — the alert screen stays on and visible until the event ends or the parent pauses; it does not time out while noise continues.
- proposed: tone length `2000 ms`, audio starts at 2 s at volume step 0 (see the volume rule); there is no separate alarm ringtone.

### Questions

- OPEN Q1 Exact tone length: 2000 ms? Recommendation: yes, a core constant, so the audio start time (2 s) is testable.

### Seam

core (`AlertChannelDue`, `AlertVolumeStep` at 2000 ms); DSL for what the parent device does. Not caught: that the tone is audible on a real device (emulator gate, later).

## Rule: Volume steps — the audio never starts at zero, starts at an audible minimum and rises in steps up to the maximum

### Examples

- confirmed: "Never silent at the start" (failure) — step 0 is greater than zero and audible in a quiet bedroom at night; an alert never starts with the audio muted.
- proposed: "Volume rises every 30 s" — default profile, alert at 0 s: audio at 2 s step 0, 32 s step 1, 62 s step 2, 92 s step 3, 122 s step 4 (maximum), then it stays at step 4. (owner left the timing open; planner proposal is 30 s per step up to the maximum)
- proposed: "Continued event resumes at its step" — noise stops at 70 s (step 2 reached), returns at 130 s (within 2 minutes of quiet): the same event continues, the audio resumes at step 2 with one short vibration and no new full-screen alert.

### Questions

- OPEN Q2 Number of steps and their levels. Recommendation: 5 steps, 30 / 45 / 60 / 80 / 100 % of the parent's alert playback gain (the system alarm volume stays the ceiling); the core knows only the index 0 to 4, the platform maps it. How the start level adapts to the surroundings is `adapt-alert-volume-to-surroundings`.
- OPEN Q3 Step interval 30 s, measured from the previous step; the ramp restarts per event and a continued event keeps its step. Recommendation: yes.
- OPEN Q4 Does Listen (manual) end the ramp? Recommendation: yes, Listen plays at the parent's normal listen level and is a reaction (see "Listen").

### Seam

core (the step index at each time, unit test with a fake clock); DSL for the gain applied on the platform. Not caught: the real loudness of step 0 on a device.

## Rule: Channels and delays — display, vibration and sound each have an on/off switch and a start delay after the alert begins; the default is all three immediately

### Examples

- confirmed: "Default profile starts everything at once" — all three channels on, delay 0: at 0 s the screen is on with the alert, the phone vibrates, the warning tone plays; audio at 2 s.
- confirmed: "Vibration only" — sound off: at 0 s screen and vibration, no tone and no audio at any time.
- confirmed: "Display only" — vibration and sound off: at 0 s the screen shows the alert; nothing vibrates, nothing plays.
- confirmed: "Vibration now, sound after 60 s" — display 0 s, vibration 0 s, sound 60 s: vibration and screen at 0 s, tone at 60 s, audio at 62 s step 0.
- proposed: "Delayed channel skipped after the noise stopped" (failure) — sound after 60 s, the noise stops at 20 s: at 60 s the last loud report is 40 s old, so the tone does not play and the audio does not start.
- proposed: delay choices 0, 15, 30, 60, 120 and 300 s per channel.
- proposed: with the display channel off, the app still posts the alert notification (it carries the Pause action) but does not turn the screen on or show full screen.

### Questions

- OPEN Q5 Delay choices: 0, 15, 30, 60, 120, 300 s. Recommendation: yes (a picker, not free input).
- OPEN Q6 A delayed channel starts only if a loud report is at most 13 s old when it is due (the same "still loud" window as the pause end). Recommendation: yes, otherwise a delayed sound blasts into a quiet room.
- OPEN Q7 Display off: keep the notification with the Pause action. Recommendation: yes (the foreground service rules and the Pause control need it).
- OPEN Q8 Delays count from the start of the event, not from the end of the previous channel's delay. Recommendation: yes (simple, matches "when it starts after the alert begins").

### Seam

core (channel start times and skipped channels, `gs-scenario` with fake clock); DSL for what each channel does on the parent device.

## Rule: Risky profile warnings — a profile that may not wake the parent warns when it is configured and hints during monitoring

### Examples

- confirmed: "Display only warns when saved" — vibration and sound off: the editor shows the warning that the parent must be awake to notice; saving is still possible.
- confirmed: "Everything delayed warns" — display, vibration and sound each start after 60 s: warning shown, saving possible.
- confirmed: "Hint on the monitor, one tap to switch" — a risky profile is active while monitoring: the monitor shows the hint; one tap on "Switch to {name}" makes a normal profile with sound or vibration immediately active, and the hint disappears.
- proposed: "Sound off warns" — vibration immediate, sound off: warning shown (planner addition).
- proposed: "Safe profile shows nothing" — the default profile (all immediate) shows no warning and no hint.

### Questions

- OPEN Q9 Is "sound off" risky (warning and hint)? Recommendation: yes; it is the typical forgotten party profile and the owner's hint exists for exactly that case.
- OPEN Q10 Which "normal profile" does the hint switch to: the default profile if it is not risky, else the built-in "Default". Recommendation: yes.
- OPEN Q11 A one-line reminder on Home next to Start while the default profile is risky (as `redesign-calm-ui` has for "Vibrate only"). Recommendation: yes, no confirmation and no blocking.

### Seam

store (the risk test is a pure function, Rust or Kotlin plus mirror test; recommendation: in the core so both clients agree) and UI for the text. Not caught: whether a parent reads it.

## Rule: Named profiles and quick switch — each parent device saves named profiles, one is the default at start, the active one is switched during monitoring in at most 2 taps, and profiles never leave the device

### Examples

- confirmed: "Profile saved, default chosen" — the parent saves "Party" (vibration only) and "Home" (default settings) and marks "Home" as default; after an app restart a new monitoring start uses "Home".
- confirmed: "Two taps to Party" — monitoring with "Home": tap the alert chip (1), tap "Party" (2): "Party" is active.
- confirmed: "Profiles never leave the device" (failure) — saving, switching or forgetting a pairing never writes a profile into the invite or pairing material; the invite and the stored pairing carry no profile field.
- proposed: "Back to normal during an event" — "Party" active, event at 0 s, the parent switches to "Home" at 40 s: the tone plays at once and audio starts at 42 s at step 0 (the new profile applies to the running event, delays counted from 0 s).
- proposed: limits: at most 5 profiles, names up to 20 characters, the built-in "Default" cannot be deleted; deleting the default profile makes "Default" the default.
- proposed: migration: a stored style "Sound" becomes the default profile "Default"; a stored "Vibrate only" becomes "Default" as default plus a saved profile "Vibrate only" that is not the default.

### Questions

- OPEN Q12 Profile limits 5 profiles, 20 characters, built-in "Default" not deletable. Recommendation: yes.
- OPEN Q13 A switch during monitoring lasts until monitoring stops (including a restart of the service by the system); a new Start uses the default profile. Recommendation: yes. And a switch applies to the running event at once. Recommendation: yes (safer direction: louder profile acts immediately).
- OPEN Q14 Migration of the old stored style and escalation delay as above; the old escalation delay is dropped. Recommendation: yes.

### Seam

store (`SettingsRepository` JVM test, web Vitest, pairing material test) and core (running-event switch); DSL for the two taps.

## Rule: Pause — one tap pauses for 10 minutes from the alert screen or the notification, turns alert and automatic listening off, and counts as a reaction

### Examples

- confirmed: "One tap, 10 minutes" — noise alert running, the parent taps Pause at 00:00: audio and vibration stop, the alert screen closes into the monitor, the pause runs until 10:00.
- confirmed: "Pause from the notification" — the same from the notification action, with the phone locked.
- confirmed: "Pause counts as a reaction" — sound after 60 s, Pause tapped at 20 s: the sound channel never starts for that event.
- confirmed: "Paused by mistake" — no event runs, the parent taps Pause on the monitor, then Undo at 8 s: the pause ends and alerts are active again; at 9 s no Undo is offered. (8 s from the decision; the boundary second is Q15)
- confirmed: "Pause from a running alert" — no Undo is offered, because the pause acknowledged the event.
- confirmed: removed: "Stop sound", "Stop vibration", the choice dialog, "Stop for this event" with warning and confirmation.

### Questions

- OPEN Q15 Undo is available up to and including 8 s after the pause started; at 9 s it is gone. Recommendation: yes.
- OPEN Q16 Pause from the notification while the phone is locked needs no unlock. Recommendation: yes.

### Seam

core (pause start, acknowledgment, no further channel starts) and DSL; the notification action: JVM test of the intent plus emulator gate later.

## Rule: Pause banner and monitor during a pause — the banner offers 5 / 10 / 30 minutes and End; the monitor shows status, a quiet noise indicator and the banners

### Examples

- confirmed: "Monitor view during a pause" — after the pause the monitor shows the status, a quiet noise indicator with the level, the pause banner and the profile hint if the active profile is risky.
- proposed: "Banner ends the pause" — End in the banner ends the pause at once and alerts are active.
- proposed: "Banner changes the duration" — 10-minute pause started at 00:00, the parent picks 30 at 04:00: the pause now ends at 34:00 (counted from the tap).

### Questions

- OPEN Q17 A duration chosen in the banner counts from the tap, not from the original start. Recommendation: yes (what "change the duration" means to a parent).

### Seam

core (`ChangePause`, `PauseEnded` reasons) and UI (banner, test ids).

## Rule: Pause end — a pause ends at the first of 2 minutes of quiet or its duration; if noise is still present at the end of the duration the alert starts at once

### Examples

- proposed: "Pause ends after 2 minutes of quiet" — pause at 00:00 during an event, the last loud report at 01:00: the pause ends at 03:00 through quiet, alerts are active, soft re-arm starts.
- confirmed: "Pause ends while noise continues" (failure) — 10-minute pause, the last loud report at 09:47, 13 s before the end: the full alert starts at once at 10:00.
- proposed: "Noise stopped 14 s before the pause ends" — last loud report at 09:46: no alert at 10:00, the pause just ends (14 s is over the 13 s window; 13 s = 3 s still-loud window + 10 s heartbeat interval).
- proposed: "Quiet rule waits for noise" — pause started from the monitor at 00:00 with no event, 5 minutes of silence: the pause is not ended by quiet; noise at 02:00 to 03:00, then quiet: it ends through quiet at 05:00.
- proposed: "Duration ends in quiet" — 10-minute pause, no noise: it ends at 10:00 with no alert.
- confirmed: "Pause survives a restart" — the pause end time is stored; a restart during the pause keeps the end time.

### Questions

- OPEN Q18 Is a pause that ended by End, Undo or by duration without noise a soft re-arm start? (Owner: only after quiet.) Recommendation: no, exactly as decided.

### Seam

core (fake clock; boundary 13 s and 14 s; the quiet rule only after noise during the pause). Not caught: process restart persistence on a device (JVM store test).

## Rule: Soft re-arm — for 5 minutes after a pause ended through quiet, a new alert is display and vibration only; tone and audio start only if the noise lasts 20 s

### Examples

- proposed: "Leaving the room after a nap" — the pause ended through quiet at 00:00, noise starts at 02:00 and continues: screen and vibration at 02:00, tone at 02:20, audio at 02:22 at step 0 (with the default profile).
- proposed: "Short noise stays gentle" — noise lasts 15 s: screen and vibration only; no tone and no audio at any time.
- proposed: "Window over" — noise starts at 05:01: normal sequence, tone at once.
- proposed: "Only a quiet end arms it" — the pause ended by duration or End: a new alert is the normal sequence.
- proposed: "Switched off" — the setting is off: after a pause ended through quiet a new alert is the normal sequence.
- proposed: "Listen after delay changed" — the setting is 30 s: tone at 30 s into the noise, audio at 32 s.

### Questions

- OPEN Q19 "Noise lasts 20 s" means: the event is at least 20 s old and a loud report is at most 13 s old at that moment. The sound channel start becomes the later of its profile delay and the soft delay. Recommendation: yes.
- OPEN Q20 The 5-minute window is fixed; the 20 s is a setting with the choices 10, 20, 30, 60 s; the setting and the switch say clearly what soft re-arm does. Recommendation: yes.

### Seam

core (window and 20 s boundary, fake clock, `SoftRearmWindow`) and store (setting). Not caught: whether the explanation text is understood.

## Rule: Fault alerts stay on — connection loss, baby unit stopped and battery warnings ignore profiles, pause and soft re-arm

### Examples

- confirmed: "Connection lost during a pause" (failure) — a pause is running and the connection reaches level 3: the alarm sounds as without a pause.
- confirmed: "Connection lost with a display-only profile" (failure) — the active profile is display only and the connection reaches level 3: the audible alarm with Do Not Disturb bypass starts.
- confirmed: "Baby unit battery critical during a pause" (failure) — a pause is running and the baby battery falls below 5 %: the battery alert shows and sounds.

### Questions

None.

### Seam

DSL (link loss and battery on `TestPhones`) with the core for the pause scope. Not caught: Do Not Disturb bypass on a real device (emulator gate).

## Rule: Listen during a pause — manual Listen stays available with one tap

### Examples

- proposed: "Listening while paused" — pause from 00:00, the parent taps Listen at 02:00: the audio plays at the listen level, the pause banner stays and the pause still ends at 10:00 or through quiet; listening itself is not noise.
- proposed: "Listen acknowledges a running event" — sound after 60 s, Listen tapped at 30 s: the tone at 60 s does not play; the audio already plays at the listen level.

### Questions

- OPEN Q21 Does Listen during a pause end the quiet timer or the pause? Recommendation: no, neither (decision: "manual Listen stays available").

### Seam

core (pause unaffected, acknowledgment) and DSL (`listens`).
