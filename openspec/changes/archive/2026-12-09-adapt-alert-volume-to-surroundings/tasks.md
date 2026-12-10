# Tasks

Seams and values: `example-map.md`. Every acceptance test carries `spec: <capability>/<slug>` with the scenario slugs of the delta specs. The planner reads each red test's failure output before its green step. Implementation tasks are briefs for the `implementer` sub-agent: goal, files, layer rules, acceptance check. Layer rules: the level-to-step mapping and the 1 500 ms timer live only in `crates/guardedsleep-core`; platforms measure and answer; the UI renders contract models; no copy outside `locales/en.json`.

## 0. Coordination

- [x] 0.1 Apply after `rework-noise-alerting` (archived 2026-12-06). Names checked against what it built (`specs/parent-alerts`): the presets "Sound and vibration", "Vibrate first", "Screen and sound", "Vibrate only", "Screen only" and Custom; the 2000 ms warning tone that repeats at every step; volume steps 0 to 4 every 20 s with the 90 s safety net. "Minimum step" here means step 0 and "maximum step" step 4 (glossary "start step"); the slices below already use these values.
- [x] 0.2 The owner confirmed (2026-12-04, all as recommended) the proposed examples and numbers of `example-map.md` (design "Open questions for the owner", including Q15 on soft starts); no slice starts before the examples of its rule are confirmed.
- [x] 0.3 Security Architect review of design "Review" items 1 to 5; Critical Review Gate answers recorded in design.md (security review 2026-12-04, gate 2026-12-06, close-out check of the built code 2026-12-08).
- [x] 0.4 Glossary entries "ambient level" and "start step" in `openspec/glossary.md`.

## 1. Slice: Silent bedroom, Party, Band edges, Very loud surroundings, Single bang (core)

- [x] 1.1 Red: Rust test in `crates/guardedsleep-core/tests/` (and unit tests of the new pure function) that feeds `ambient_frames` into a core whose alert starts and asserts the start step: 0.002 gives the minimum step, 0.08 gives minimum plus 2, the six band-edge values, 0.5 with highest step 2 gives step 1, nine frames at 0.002 plus one at 0.9 gives the minimum. Markers `parent-alerts/silent-bedroom`, `party`, `band-edges`, `very-loud-surroundings-stay-below-the-maximum`, `single-bang`. Fails on the missing input and action.
- [x] 1.2 Green: `start_step` in a new module of `guardedsleep-core` (validation, 20th percentile of 10 frames, bands, floor, cap), input `ambient_frames`, action `measure_ambient`, setting input `adapt_start_volume`; vectors; `just api-snapshot`; compile the Android and web call sites (ignore the action for now).
- [x] 1.3 Commit with the test green

## 2. Slice: Fixed start level without a usable measurement, silence detection (core)

- [x] 2.1 Red: tests with the timer: permission denied input gives an immediate start at the fixed level; ten frames of 0.0, of 1e-7 and of one constant value (silent: all below 1e-6 or variance 0), nine frames at 1e-6 plus one at 2e-6 (valid); frames with NaN, a negative, above 1.0, and 4 frames; an answer at 1 499 ms counts, an alert with no answer at 1 500 ms starts at the fixed level and an answer at 1 501 ms changes nothing; fixed level step 2. Markers `microphone-permission-denied-failure`, `capture-silenced-by-the-system-failure`, `constant-frames-failure`, `quiet-room-is-not-silence`, `measurement-too-late-failure`, `invalid-frames-failure`, `manual-start-level`.
- [x] 2.2 Green: `ambient_unavailable`, the 1 500 ms timer, `fixed_start_level` setting (clamped to at least the minimum step), mutation-ready boundaries (1 499 / 1 500 / 1 501, 9 / 10 frames, 0.0 and 1.0, 1e-6 and a variance of 0).
- [x] 2.3 Commit with the test green

## 3. Slice: Measure before the tone, Sound after a delay, Sound is off, Already listening, Headphones connected, Event continues (core, simulation)

- [x] 3.1 Red: `gs-scenario` simulation: the action order at an alert start (measure first, then the warning tone and audio; vibration and screen at once); no measurement while audio plays, with a non-speaker output, or on a continuing event. Also: preset "Vibrate first" measures at 60 s, not at the start; sound off never measures. Markers `measure-before-the-tone`, `sound-after-a-delay`, `sound-is-off`, `already-listening`, `headphones-connected`, `event-continues`. Needs the platform status input for the output kind; real signature, behaviour missing.
- [x] 3.2 Green: sequencing in the core; the `ParentAlerts` status carries the output kind.
- [x] 3.3 Commit with the test green

## 4. Slice: Adapted start reaches full volume sooner, Tone repeats at the step level (core, simulation)

- [x] 4.1 Red: simulation with the sibling's step timer: start step 2 gives step 3 at 20 s and full volume at 40 s; from the minimum step full volume at 80 s (inside the 90 s bound); the warning tone repeats at each step with no `measure_ambient`. Markers `adapted-start-reaches-full-volume-sooner`, `tone-repeats-at-the-step-level`.
- [x] 4.2 Green: the start step enters the sibling's step schedule as its initial index; the 90 s bound and the tone repeat stay in that schedule.
- [x] 4.3 Commit with the test green

## 5. Slice: One request per event, Sixty seconds between requests, Replayed noise message, Soft start never measures (core, simulation)

- [x] 5.1 Red: core and simulation tests: a second noise message of the same event emits no second `measure_ambient`; a new event at 59 s emits none, at 60 s one (a test alert counts); a captured noise message resent in the run (replay state of `signaling-mailboxes` "Replay state per run") starts no event and emits no request, as a negative vector in `crates/guardedsleep-core/tests/vectors`; soft re-arm, breakthrough and a pause ending with noise start at the minimum step with no request. Markers `one-request-per-event`, `sixty-seconds-between-requests`, `replayed-noise-message-failure`, `soft-start-never-measures`. Depends on the sibling's soft phases.
- [x] 5.2 Green: per-event flag and a 60 s limiter in the core (boundaries 59 999 / 60 000 ms); soft starts bypass the request.
- [x] 5.3 Commit with the test green

## 6. Slice: Level never leaves the device, Level is dropped with the event, Acknowledgement not delayed by the measurement (core, simulation)

- [x] 6.1 Red: extend the log canary in `crates/guardedsleep-sim/src/canary.rs` with a known ambient level and known raw frame values (several encodings) across a whole scenario, none going to the baby; a test that the value is gone when the event ends and the next alert asks again; the acknowledgement leaves at receipt, with the same timing as without the setting. Markers `level-never-leaves-the-device-failure`, `level-is-dropped-with-the-event`, `acknowledgement-not-delayed-by-the-measurement`.
- [x] 6.2 Green: no level, frame value or band in any log, message or event except the test alert band output; the core clears the value at event end; the acknowledgement is sent before the request is emitted.
- [x] 6.3 Commit with the test green

## 7. Slice: Platform measurer limits and leak proof (Android: Request without an alert, Second request while one is open, Window is fixed, Route checked first, Measurer holds ten values, Test alert from outside)

- [x] 7.1 Red: JVM tests in `apps/android/platform/src/test`: no capture without alert-in-flight; a second request during a measurement is dropped; `window_ms` of 60 000 captures 1 000 ms; a Bluetooth route opens no capture; a source and manifest check (lint script, wired into `just lint-code`) that the measurer is the only `AudioRecord` user, has no Log, file or MediaRecorder use, holds ten floats and no exported component can start it; frame values are never logged; a test event from the baby unit never measures, only the local test action does. Markers `request-without-an-alert-failure`, `second-request-while-one-is-open-failure`, `window-is-fixed`, `route-checked-first`, `measurer-holds-ten-values`, `test-alert-from-outside-failure`.
- [x] 7.2 Green: `platform` measurer (`AudioRecord`, `UNPROCESSED` then `MIC`, 16 kHz mono, ten 100 ms frames, buffers dropped after each frame), route check before opening, fixed window, request gate on the core's alert-in-flight state.
- [x] 7.3 Commit with the test green

## 8. Slice: Setting, disclosure, permission and service type on Android (Turn on without permission, Do not ask again, Offered once, Turn off, Permission revoked later, Service type follows setting and permission, Permission granted later, Setting turned off while running, Restart deferred during alert, Type refused monitoring continues)

- [x] 8.1 Red: acceptance DSL test over `TestPhones` (`apps/android/app/src/test/.../acceptance/AcceptanceTest.kt`) and a JVM test of the service start: turning the setting on without the permission shows the disclosure (indicator for about 1 s, privacy dashboard) and requests it; "Don't ask again" leaves it off with a note and a link to the system settings; the offer on the test sheet comes once; with the setting off no capture starts; a revoked permission gives the fixed level and the setting shows "microphone not allowed"; the service has type `microphone` only with setting and permission at the start, starts without it and without a `SecurityException` otherwise, restarts after a grant and after the setting is turned off, defers that restart while an alert is in flight, and falls back to no type when the typed start throws. New DSL actions get glossary entries. Markers `turn-on-without-permission`, `do-not-ask-again`, `offered-once`, `turn-off`, `permission-revoked-later-failure`, `service-type-follows-setting-and-permission`, `permission-granted-later`, `setting-turned-off-while-running`, `restart-deferred-during-alert`, `type-refused-monitoring-continues-failure`.
- [x] 8.2 Green: permission flow in `app`, `MonitorService` re-evaluates the type at every start and restarts on a grant or when the setting changes (after task 0.3), settings and disclosure in the catalogue (`locales/en.json` and the other locales, `machineTranslated`, not critical), setting stored on the device only, never in pairing material, a preset, Custom or the quick switch; JVM test that no stored file or notification holds a level. Screenshots to re-record in one batched run (none recorded here; baselines are not hand-edited): `settings/parent_alerts` (new setting rows), `locale_layout/settings_alerts` in every locale of `LocaleLayoutShots`, `parent_monitor/sheet_probe` and `sheet_probe_offline` (offer text and its button), and any `alert/*` shot that renders the test sheet with a start volume.
- [x] 8.3 Commit with the test green

## 9. Slice: Test alert names the start volume (Android: Test shows the start volume, Test shows capture not working, Test with the setting off, Band cleared with the sheet)

- [x] 9.1 Red: acceptance DSL test: with the setting on and an ambient level of 0.08 the test sheet says "loud"; with all frames 1e-7 it says the microphone is not working, not "quiet"; with the setting off it says the start volume is fixed; closing or rotating the sheet leaves the band in no saved state (not in `rememberSaveable`). Markers `test-shows-the-start-volume`, `test-shows-capture-not-working-failure`, `test-with-the-setting-off`, `band-cleared-with-the-sheet`. The 60 s limiter for a test alert is not built in the core slice (a test event gets no request there); it is left for this slice.
- [x] 9.2 Green: core band name output (and a "not working" result) for the test alert, contract model field cleared when the sheet closes, sheet line, catalogue keys.
- [x] 9.3 Commit with the test green

## 10. Slice: The web parent (Web parent measures, Web keeps nothing, Web permission refused, Permission asked at the switch, Refusal is final, Grant is disclosed)

- [x] 10.1 Red: Vitest on the browser link driver with a fake stream (tracks stopped, processing flags off, no MediaRecorder or ScriptProcessor, no retained buffer, no storage write of a level, frames to the core) and a Playwright test with a fake media device for the prompt at the switch, none at an alert, none after a refusal, the disclosure text, and a strict content security policy check. Markers `web-client/web-parent-measures`, `web-keeps-nothing`, `web-permission-refused-failure`, `permission-asked-at-the-switch`, `refusal-is-final`, `grant-is-disclosed`.
- [x] 10.2 Green: measurer in `apps/web/src/lib/platform/`, setting and disclosure in the web settings, store mirroring the contract; memory-only for any state (no storage of the setting's permission result); strict CSP without third-party scripts.
- [x] 10.3 Name "web parent microphone grant" as an asset in the threat model (`docs/technical/analysis.md`) with its revoke path.
- [x] 10.4 Commit with the test green

## 11. Hardware, gate and release checklist

- [x] 11.1 Emulator gate: a locked parent with the setting on, an alert arrives, the measurement either answers or falls back within 1 500 ms and the alert audio plays (`just gate`; records the result in design.md). The silenced-capture case on real Android 14 and 15 phones is checked by hand.
- [ ] 11.2 Calibration on at least two real phones (quiet bedroom, running tap, loud room); adjust the band edges in the core vectors if needed and record the values in design.md "Calibration". (moved to backlog Manual tests, 2026-12-09)
- [x] 11.3 Release checklist: the Play foreground-service declaration for type `microphone` (purpose: measuring the room for about 1 s at an alert start) and the Data Safety answer (the microphone is accessed, nothing is collected, shared or stored) are added to `docs/contributing/manual-release-testing.md` and `docs/legal/privacy-policy.md`.

## 12. Close

- [x] 12.1 `just spec-check` (2026-12-08, green)
- [x] 12.2 `just mutants` (zero survivors in changed core code: boundaries 1 499 / 1 500 / 1 501, 59 999 / 60 000 ms, 9 / 10 frames, 1e-6, band edges) (2026-12-08: `just mutants origin/main` 3 of 3 caught; the change's core code came with PR #160, so `cargo mutants -p guardedsleep-core` ran on `ambient.rs` and `alert_sequence.rs`: 170 tested, 160 caught, 5 unviable, 0 survivors in this change's code. The 5 survivors are in the claim code of PR #181 (`AlertProgress::resume`, `NoiseEvent::emit_held`) and are left to a separate fix)
- [x] 12.3 `059-design-atdd` alignment review (2026-12-08: F-1, F-2, F-4, F-5, F-7 to F-9, F-11 to F-13 fixed in the specs and tests; F-3 and F-6 are covered by tests without their own scenario (the task 8.2 JVM test, the redacted Debug test); F-10 stays open, see design.md "Close-out review")
- [x] 12.4 `just lint` (2026-12-08: lint-text, lint-code and fmt-check green after the fixes; lint-workflows left to CI, no workflow changed)
- [x] 12.5 `just test` (2026-12-08, green; `just test-affected` green after the cleanup commits)
