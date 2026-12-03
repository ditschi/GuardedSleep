# Example map

Source: gap report of 2026-12-03 (parent-alerts audit, divergences D-PA-1 to D-PA-11) and the owner decisions of 2026-12-04, numbered 1 to 9 below. Every example here follows from one of those decisions plus a value already in the main spec or the code; the owner confirmed the decision, so the example is `confirmed`. Seams: core = Rust tests in `crates/guardedsleep-core` and `gs-scenario`; DSL = Kotlin acceptance DSL over `TestPhones`; K-plat = JUnit/Robolectric in `apps/android/platform/src/test`; web = Vitest in `apps/web`.

Requirements that another open change modifies are not mapped here (see the proposal). Things the owner did not decide are not in this map: they are listed in `design.md` under "Left out".

## Rule 1: Stop sound lasts for the whole noise event, and ends with it

Owner decision 1 (2026-12-04): "Stop sound" holds for the whole noise event; today `ParentModel.onNoise` resets it on every alert (fix the code). The event ends at 2 minutes of quiet (spec); a later event is a new one.

### Examples

- confirmed: "Stop sound lasts for the event" — style "Sound", event starts at t = 0 (full-screen alert, audio, vibration every 4 s); the parent taps Stop sound at t = 10 s; loud noise reports arrive at t = 40 s and t = 70 s. After t = 10 s no audio plays, no vibration occurs and no new full-screen alert appears; the visual alert state stays. (new test, red today: the next alert unmutes)
- confirmed: "Stop sound ends with the event" — Stop sound at t = 10 s with the last loud report at t = 10 s; the event ends at t = 130 s; noise at t = 150 s starts a new event: full-screen alert, audio plays, vibration repeats every 4 s. (new test)
- confirmed: "Stop sound after an escalation" (edge) — style "Discreet", escalation delay 2 min, the event escalates to sound at t = 120 s, the parent taps Stop sound at t = 130 s, noise at t = 160 s in the same event: stays silent. (new test)

### Questions

- [x] Q1 Should Stop sound hold for the whole event? Owner: yes (decision 1).
- [x] Q2 Does a new event after the end play sound again? Owner: yes, it is a new event (follows decision 1 and 3).

### Seam

K-plat (`ParentModelTest`, `DiscreetAlertTest`); web (`parent-model.test.ts`). Does not catch: the real audio route.

## Rule 2: One end-of-event rule in the core; no join window

Owner decision 3 (2026-12-04): one end-of-event rule lives in the Rust core; drop the Android-only 120 s join window (`NOISE_EVENT_JOIN_MS` in `NoiseTracker`). The core ends an event at 120 000 ms after the last loud report (`NOISE_EVENT_QUIET_MS`). Behaviour change for noise 120 s to 240 s after the last loud report: it used to continue silently, now it is a new event.

### Examples

- confirmed: "Noise just before the event ends" — last loud report at t = 0, nothing loud until a report at t = 119 999 ms: the event continues; audio resumes (unless stopped), exactly one short vibration, no full-screen alert. (core: the alert is flagged as continuing; K-plat: the feedback plan)
- confirmed: "Noise after the event ended (failure)" — last loud report at t = 0; the core ends the event at t = 120 000 ms. Noise at t = 120 000 ms and, in a second case, at t = 239 000 ms: both start a new event with a full-screen alert, audio and the repeating vibration (today the second case continued silently). (core + DSL)
- proposed: "A loud heartbeat extends the event" (surfaced by the Critical Review) — last loud report at t = 0, the baby's heartbeat says loud at t = 100 s (every 10 s; not while a talk's noise pause is active), noise at t = 200 s: still one event, because only 100 s passed since the last loud heartbeat. Today the platform ended events from remote audio levels against its threshold; the core ends them from heartbeat `loud`, so the end can move later. (core test)
- confirmed: "Baby fusses again after a minute" (existing scenario) — quiet for 60 s, then noise at t = 60 s: the same event continues, one short vibration, no new full-screen alert. Marker only.

### Questions

- [x] Q3 One rule in the core, drop the Android join window? Owner: yes (decision 3).
- [x] Q4 Does the core get a join window of its own, and how long? Owner decision 3 names it an open question for the Critical Reviewer; this map assumes none (`design.md` D1: options and recommendation). The examples hold for "no join window"; a reviewer decision for a window rewrites examples 1 and 2 before the slice starts.

### Seam

core (`crates/guardedsleep-core/src/link/tests`, `NoiseAlert` flag and `NoiseEnded` event); K-plat and web follow the core's flag. Does not catch: nothing the platform decides itself, because it decides nothing after this change.

## Rule 3: Snooze stops a running alert at once

Owner decision 2 (2026-12-04): snooze stops sound, vibration and the full-screen alert at once; today `ParentModel.snooze` only sets state (fix the code).

### Examples

- confirmed: "Snooze during a running event" — style "Sound", event running since t = 0 with audio, vibration every 4 s and the full-screen alert showing; the parent starts a 10-minute snooze at t = 20 s. In that moment the audio stops, the vibration stops and the full-screen alert closes; a loud report at t = 30 s stays silent, without vibration or full-screen alert. (new test, red today)

### Questions

- [x] Q5 Stop all three at once? Owner: yes (decision 2).

### Seam

K-plat (`ParentModelTest`); web. Does not catch: whether the real notification disappears (unchanged by this change).

## Rule 4: A snooze ends with a defined delay, by time or by hand

Owner decision 6 (2026-12-04): "at once" means within 3 s plus one heartbeat interval. The core's `NOISE_RECENT_MS` is 3 000 ms and the default heartbeat interval 10 000 ms, so 13 000 ms.

### Examples

- confirmed: "Snooze runs out" — a 30-minute snooze starts at t = 0; a loud report at t = 29 min 40 s (more than 13 s before the end, so the end starts no alert) is snoozed (no sound, vibration or full-screen alert); at t = 30 min the snooze ends and the monitor shows no snooze. (new test, fake clock)
- confirmed: "Parent ends the snooze during crying" — a 30-minute snooze, the last loud report at t = 5 min − 2 s, the parent ends the snooze at t = 5 min: the full alert starts at once (start time 0; a last loud report exactly 13 000 ms old still counts as crying). (new test)
- confirmed: "Parent ends the snooze after the crying stopped" (edge) — the last loud report is 13 001 ms before the parent ends the snooze: no alert, the event is over. (new test)

### Questions

- [x] Q6 Value for "at once"? Owner: 3 s plus one heartbeat interval (decision 6). The owner's wording says "for the connection alarm"; this map applies it to the end of a snooze, the only "at once" in these requirements that lacks a value (`design.md`, "Left out").

### Seam

core (`snooze_that_ends_in_noise_starts_the_count_over`, the boundary at 13 000 / 13 001 ms); K-plat for the alert that follows.

## Rule 5: Snooze survives a restart on its remaining time

Owner decision 5 (2026-12-04): after a restart the remaining time applies, a stale (expired) value is cleared, and the elapsed (monotonic) clock runs the snooze while the app lives.

### Examples

- confirmed: "Remaining snooze after a restart" — a 30-minute snooze starts at t = 0; the app restarts at t = 5 min; 25 min remain, the core receives `set_snooze` for that end, a loud report at t = 6 min stays silent. (new test: `LinkController` restore)
- confirmed: "Expired snooze after a restart (failure)" — a 10-minute snooze; the app is dead for 40 min; after the start no snooze is shown, the stored end time is removed, and a loud report alerts fully. (new test; today the value stays stored)
- confirmed: "Wall clock changes during a snooze" — a 10-minute snooze starts at t = 0 on the elapsed clock; at t = 5 min the wall clock is set back 1 h, in a second case forward 1 h; the snooze still ends at t = 10 min elapsed. (new test, fake clock with separate wall and elapsed time)

### Questions

- [x] Q7 Which clock? Owner: elapsed while the app lives, wall time only to carry the end over a restart (decision 5).

### Seam

K-plat (`SnoozeState`, `LinkController` restore, `RunEffects`). Does not catch: a restart across a real wall-clock change (a reboot's elapsed clock resets; wall time carries the end).

## Rule 6: Alert gain is 0 to 200 % on top of the system alarm volume, and the output is per device

Owner decisions 4 and 9 (2026-12-04): reword the spec to "system volume as base plus 0 to 200 %"; add a gain-0 scenario; "Alert output" applies per device (the owner left the setting as it is).

### Examples

- confirmed: "Gain zero" — gain 0 %, style "Sound", a noise event: the audio track plays at factor 0.0 (nothing audible); vibration, notification and full-screen alert occur as usual. (new test at the media-engine seam)
- confirmed: "Gain outside the range" (edge) — a stored gain of 250 % plays at factor 2.0, a stored gain of −10 % at factor 0.0; 100 % at 1.0. (new test)
- confirmed: "Gain changed during an event" — an event runs at 100 %; the parent sets 50 %: the playing audio changes to factor 0.5 at once, the event is not restarted. (new test; `RunSettingsSync` pushes it live)
- confirmed: "Output stays on the device" — the parent sets "Speaker only": the choice is stored on this parent device, is not in the pairing record and not sent to the baby unit. (new test)

### Questions

- [x] Q8 Gain above 100 %? Owner: allowed, up to 200 % (decision 4).
- [x] Q9 Scope of the output setting? Owner: per device, leave as it is (decision 9). The speaker-only route itself is `alpha-field-test-feedback` 6.8.

### Seam

K-plat (`MediaEngine` fake, `SettingsRepository`). Does not catch: the loudness a speaker produces at 200 %.

## Rule 7: Escalated sound uses the Sound style's volume

Owner decision 8 (2026-12-04): the escalated sound uses the Sound style's volume, output and gain, no separate volume.

### Examples

- confirmed: "Escalated sound at the chosen gain" — style "Discreet", gain 150 %, output "Speaker only", escalation delay 2 min; at t = 120 s the core raises `noise_escalated`; the audio plays on the alarm stream through the speaker at factor 1.5. (new test)

### Questions

- [x] Q10 Escalated volume? Owner: the Sound style's (decision 8).

### Seam

K-plat (`DiscreetAlertTest` with a media-engine fake). "Stop sound after an escalation" is in rule 1.

## Rule 8: Silent mode and Do Not Disturb are respected without touching the ringer

Existing spec text ("channels bypass Do Not Disturb", "alarm stream", "SHALL NOT change the ringer mode"). The owner decisions of 2026-12-04 do not cover this rule; the examples only pin built behaviour (`AlertChannels.kt`), so they stay `proposed` until the owner says yes (task 0.2).

### Examples

- proposed: "Alert channels bypass Do Not Disturb" — the noise and the connection alert channels are created with importance HIGH, `setBypassDnd(true)`, no channel sound and the alarm audio usage. (new Robolectric test)
- proposed: "Ringer mode untouched (failure)" — the ringer is on silent; a noise event and a connection alarm run; afterwards the ringer mode is still silent. (new test with a fake AudioManager)
- confirmed: "Phone on silent" (existing scenario) — marker only.

### Questions

- [x] Q11 Values of the two proposed examples: they restate built behaviour; the owner is asked in task 0.2 (not an owner decision of 2026-12-04).

### Seam

K-plat (Robolectric). Does not catch: a real device in Do Not Disturb (emulator gate or manual; left out, `design.md`).

## Rule 9: After a process kill the service restarts, and nothing starts after a reboot

Owner decision 7 (2026-12-04): after a process kill the app restarts via the notification; no auto-start after a reboot in alpha; add a test.

### Examples

- confirmed: "App killed by the system" (existing scenario, sharpened) — monitoring runs with a stored pairing; the system kills the process; the system restarts the service (sticky start without an intent); it resumes monitoring from the stored pairing and the persistent notification is shown again. (new test: `MonitorServiceTest`, `START_STICKY` and `ensureRun` outcome)
- confirmed: "No start after a reboot" (failure) — the merged manifest declares no boot receiver and no `RECEIVE_BOOT_COMPLETED` permission; after a simulated boot no service is started and no notification shown until the parent starts monitoring. (new manifest test)

### Questions

- [x] Q12 Restart after a kill? Owner: yes, with the notification (decision 7).
- [x] Q13 Reboot? Owner: no auto-start in alpha (decision 7).

### Seam

K-plat (Robolectric `MonitorService`, manifest assertion). Does not catch: a real OEM that refuses sticky restarts (emulator gate AC-4 covers the baby's kill, not the parent's).
