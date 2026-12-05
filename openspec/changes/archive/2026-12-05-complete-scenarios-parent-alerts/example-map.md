# Example map

Source: gap report of 2026-12-03 (parent-alerts audit, divergences D-PA-1 to D-PA-11) and the owner decisions of 2026-12-04, numbered 1 to 9 (decisions 1, 2, 5, 6 and 8, and answers A, B, E and F, moved to `rework-noise-alerting` on 2026-12-04; the rule numbers below keep their original numbers, so rules 1, 3, 4, 5 and 7 are absent). Vocabulary follows `redesign-calm-ui`. Every example here follows from one decision plus a value already in the main spec or the code; the owner confirmed the decision, so the example is `confirmed`. Seams: core = Rust tests in `crates/guardedsleep-core` and `gs-scenario`; DSL = Kotlin acceptance DSL over `TestPhones`; K-plat = JUnit/Robolectric in `apps/android/platform/src/test`; web = Vitest in `apps/web`.

Requirements that another open change modifies are not mapped here (see the proposal). Things the owner did not decide are not in this map: they are listed in `design.md` under "Left out".

## Rule 2: One end-of-event rule in the core; no join window

Owner decision 3 (2026-12-04): one end-of-event rule lives in the Rust core; drop the Android-only 120 s join window (`NOISE_EVENT_JOIN_MS` in `NoiseTracker`). The core ends an event at 120 000 ms after the last loud report (`NOISE_EVENT_QUIET_MS`). Behaviour change for noise 120 s to 240 s after the last loud report: it used to continue silently, now it is a new event.

### Examples

- confirmed: "Noise just before the event ends" — last loud report at t = 0, nothing loud until a report at t = 119 999 ms: the event continues; audio resumes (unless stopped), exactly one short vibration, no full-screen alert. (core: the alert is flagged as continuing; K-plat: the feedback plan)
- confirmed: "Noise after the event ended (failure)" — last loud report at t = 0; the core ends the event at t = 120 000 ms. Noise at t = 120 000 ms and, in a second case, at t = 239 000 ms: both start a new event with a full-screen alert, audio and the repeating vibration (today the second case continued silently). (core + DSL)
- confirmed: "A loud heartbeat extends the event" (surfaced by the Critical Review, confirmed by the owner, answer K) — last loud report at t = 0, the baby's heartbeat says loud at t = 100 s (every 10 s; not while a talk's noise pause is active), noise at t = 200 s: still one event, because only 100 s passed since the last loud heartbeat. Today the platform ended events from remote audio levels against its threshold; the core ends them from heartbeat `loud`, so the end can move later. (core test)
- confirmed: "A loud heartbeat during a talk does not extend the event" (edge, answer K) — last loud report at t = 0, a talk's noise pause is active, the heartbeat says loud at t = 100 s, noise at t = 130 s: the heartbeat is ignored, 130 s passed since the last loud report, a new event starts with a full alert. (core test)
- confirmed: "Baby fusses again after a minute" (existing scenario) — quiet for 60 s, then noise at t = 60 s: the same event continues, one short vibration, no new full-screen alert. Marker only.

### Questions

- [x] Q3 One rule in the core, drop the Android join window? Owner: yes (decision 3).
- [x] Q4 Does the core get a join window of its own, and how long? Owner decision 3 names it an open question for the Critical Reviewer; this map assumes none (`design.md` D1: options and recommendation). The examples hold for "no join window"; a reviewer decision for a window rewrites examples 1 and 2 before the slice starts.

### Seam

core (`crates/guardedsleep-core/src/link/tests`, `NoiseAlert` flag and `NoiseEnded` event); K-plat and web follow the core's flag. Does not catch: nothing the platform decides itself, because it decides nothing after this change.

## Rule 6: Alert gain is 0 to 200 % on top of the system alarm volume, and the output is per device

Owner decisions 4 and 9 (2026-12-04): reword the spec to "system volume as base plus 0 to 200 %"; add a gain-0 scenario; "Alert output" applies per device (the owner left the setting as it is).

### Examples

- confirmed: "Gain zero" — gain 0 %, a noise event: the audio track plays at factor 0.0 (nothing audible); vibration, notification and full-screen alert occur as usual. (new test at the media-engine seam)
- confirmed: "Gain outside the range" (edge) — a stored gain of 250 % plays at factor 2.0, a stored gain of −10 % at factor 0.0; 100 % at 1.0. (new test)
- confirmed: "Gain changed during an event" — an event runs at 100 %; the parent sets 50 %: the playing audio changes to factor 0.5 at once, the event is not restarted. (new test; `RunSettingsSync` pushes it live)
- confirmed: "Output stays on the device" — the parent sets "Speaker only": the choice is stored on this parent device, is not in the pairing record and not sent to the baby unit. (new test)

### Questions

- [x] Q8 Gain above 100 %? Owner: allowed, up to 200 % (decision 4).
- [x] Q9 Scope of the output setting? Owner: per device, leave as it is (decision 9). The speaker-only route itself is `alpha-field-test-feedback` 6.8.

### Seam

K-plat (`MediaEngine` fake, `SettingsRepository`). Does not catch: the loudness a speaker produces at 200 %.

## Rule 8: Silent mode and Do Not Disturb are respected without touching the ringer

Existing spec text ("channels bypass Do Not Disturb", "alarm stream", "SHALL NOT change the ringer mode"). The owner confirmed on 2026-12-04 (answer G) that alert channels bypass Do Not Disturb and that the app never changes the ringer mode; the examples pin built behaviour (`AlertChannels.kt`).

### Examples

- confirmed: "Alert channels bypass Do Not Disturb" — the noise and the connection alert channels are created with importance HIGH, `setBypassDnd(true)`, no channel sound and the alarm audio usage. (new Robolectric test)
- confirmed: "Ringer mode untouched (failure)" — the ringer is on silent; a noise event and a connection alarm run; afterwards the ringer mode is still silent. (new test with a fake AudioManager)
- confirmed: "Phone on silent" (existing scenario) — marker only.

### Questions

- [x] Q11 Values of the two examples? Owner: confirmed (answer G).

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
