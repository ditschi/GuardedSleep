# Tasks

Seams and values: `example-map.md`. Every acceptance test carries `spec: <capability>/<slug>` with the scenario slugs of the delta specs. The planner reads each red test's failure output before its green step. Implementation tasks are briefs for the `implementer` sub-agent: goal, files, layer rules, acceptance check. Layer rules: the level-to-step mapping and the 1 500 ms timer live only in `crates/guardedsleep-core`; platforms measure and answer; the UI renders contract models; no copy outside `locales/en.json`.

## 0. Coordination

- [ ] 0.1 Apply after `rework-noise-alerting` (this change builds on its presets and Custom, safety net, warning tone, transmitted audio and volume steps; "step", "minimum step" and "maximum step" are its terms). Rebase on it first and adapt the task text to the names it built.
- [ ] 0.2 The owner confirms the proposed examples and numbers of `example-map.md` (design "Open questions for the owner", including Q15 on soft starts); no slice starts before the examples of its rule are confirmed.
- [ ] 0.3 Security Architect review of design "Review" items 1 to 5; Critical Review Gate answers recorded in design.md.
- [ ] 0.4 Glossary entries "ambient level" and "start step" in `openspec/glossary.md`.

## 1. Slice: Silent bedroom, Party, Band edges, Very loud surroundings, Single bang (core)

- [ ] 1.1 Red: Rust test in `crates/guardedsleep-core/tests/` (and unit tests of the new pure function) that feeds `ambient_frames` into a core whose alert starts and asserts the start step: 0.002 gives the minimum step, 0.08 gives minimum plus 2, the six band-edge values, 0.5 with highest step 2 gives step 1, nine frames at 0.002 plus one at 0.9 gives the minimum. Markers `parent-alerts/silent-bedroom`, `party`, `band-edges`, `very-loud-surroundings-stay-below-the-maximum`, `single-bang`. Fails on the missing input and action.
- [ ] 1.2 Green: `start_step` in a new module of `guardedsleep-core` (validation, 20th percentile of 10 frames, bands, floor, cap), input `ambient_frames`, action `measure_ambient`, setting input `adapt_start_volume`; vectors; `just api-snapshot`; compile the Android and web call sites (ignore the action for now).
- [ ] 1.3 Commit with the test green

## 2. Slice: Fixed start level without a usable measurement (core)

- [ ] 2.1 Red: tests with the timer: permission denied input gives an immediate start at the fixed level; ten exact zeros; frames with NaN, a negative, above 1.0, and 4 frames; an answer at 1 499 ms counts, an alert with no answer at 1 500 ms starts at the fixed level and an answer at 1 501 ms changes nothing; fixed level step 2. Markers `microphone-permission-denied-failure`, `capture-silenced-by-the-system-failure`, `measurement-too-late-failure`, `invalid-frames-failure`, `manual-start-level`.
- [ ] 2.2 Green: `ambient_unavailable`, the 1 500 ms timer, `fixed_start_level` setting (clamped to at least the minimum step), mutation-ready boundaries (1 499 / 1 500 / 1 501, 9 / 10 frames, 0.0 and 1.0).
- [ ] 2.3 Commit with the test green

## 3. Slice: Measure before the tone, Sound after a delay, Sound is off, Already listening, Headphones connected, Event continues (core, simulation)

- [ ] 3.1 Red: `gs-scenario` simulation: the action order at an alert start (measure first, then the warning tone and audio; vibration and screen at once); no measurement while audio plays, with a non-speaker output, or on a continuing event. Also: preset "Vibrate first" measures at 60 s, not at the start; sound off never measures. Markers `measure-before-the-tone`, `sound-after-a-delay`, `sound-is-off`, `already-listening`, `headphones-connected`, `event-continues`. Needs the platform status input for the output kind; real signature, behaviour missing.
- [ ] 3.2 Green: sequencing in the core; the `ParentAlerts` status carries the output kind.
- [ ] 3.3 Commit with the test green

## 4. Slice: Adapted start reaches full volume sooner, Tone repeats at the step level (core, simulation)

- [ ] 4.1 Red: simulation with the sibling's step timer: start step 2 gives step 3 at 30 s and full volume at 60 s; from the minimum step full volume at 90 s (the bound); the warning tone repeats at each step with no `measure_ambient`. Markers `adapted-start-reaches-full-volume-sooner`, `tone-repeats-at-the-step-level`.
- [ ] 4.2 Green: the start step enters the sibling's step schedule as its initial index; the 90 s bound and the tone repeat stay in that schedule.
- [ ] 4.3 Commit with the test green

## 5. Slice: Level never leaves the device, Level is dropped with the event (core, simulation)

- [ ] 5.1 Red: extend the log canary in `crates/guardedsleep-sim/src/canary.rs` with a known ambient level (several encodings) across a whole scenario, plus a test that the value is gone when the event ends and the next alert asks again. Markers `level-never-leaves-the-device-failure`, `level-is-dropped-with-the-event`.
- [ ] 5.2 Green: no level or band in any log, message or event except the test alert band output; the core clears the value at event end.
- [ ] 5.3 Commit with the test green

## 6. Slice: Setting, disclosure and permission on Android (Turn on without permission, Turn off, Permission revoked later)

- [ ] 6.1 Red: acceptance DSL test over `TestPhones` (`apps/android/app/src/test/.../acceptance/AcceptanceTest.kt`): turning the setting on without the permission shows the disclosure and requests it, a refusal leaves it off; with the setting off no capture starts for an alert; a revoked permission gives the fixed level and the setting shows "microphone not allowed". New DSL actions get glossary entries. Markers `turn-on-without-permission`, `turn-off`, `permission-revoked-later-failure`.
- [ ] 6.2 Green: `platform` measurer (`AudioRecord`, `UNPROCESSED` then `MIC`, 16 kHz mono, ten 100 ms frames, buffers dropped), permission flow in `app`, `MonitorService` foreground-service type `microphone` only while the setting is on and the permission granted (after task 0.3), settings and disclosure in the catalogue (`locales/en.json` and the other locales, `machineTranslated`, not critical), setting stored on the device only, never in pairing material, a preset, Custom or the quick switch; JVM test that no stored file or notification holds a level.
- [ ] 6.3 Commit with the test green

## 7. Slice: Test alert names the start volume (Android)

- [ ] 7.1 Red: acceptance DSL test: with the setting on and an ambient level of 0.08 the test sheet says "loud"; with the setting off it says the start volume is fixed. Markers `test-shows-the-start-volume`, `test-with-the-setting-off`.
- [ ] 7.2 Green: core band name output for the test alert, contract model field, sheet line, catalogue keys.
- [ ] 7.3 Commit with the test green

## 8. Slice: The web parent (Web parent measures, Web permission refused, Permission asked at the switch)

- [ ] 8.1 Red: Vitest on the browser link driver with a fake stream (tracks stopped, processing flags off, frames to the core) and a Playwright test with a fake media device for the prompt at the switch and none at an alert. Markers `web-client/web-parent-measures`, `web-permission-refused-failure`, `permission-asked-at-the-switch`.
- [ ] 8.2 Green: measurer in `apps/web/src/lib/platform/`, setting and disclosure in the web settings, store mirroring the contract; memory-only for any state (no storage of the setting's permission result).
- [ ] 8.3 Commit with the test green

## 9. Hardware and gate check

- [ ] 9.1 Emulator gate: a locked parent with the setting on, an alert arrives, the measurement either answers or falls back within 1 500 ms and the alert audio plays (`just gate`; records the result in design.md). The silenced-capture case on real Android 14 and 15 phones is checked by hand.
- [ ] 9.2 Calibration on at least two real phones (quiet bedroom, running tap, loud room); adjust the band edges in the core vectors if needed and record the values in design.md "Calibration".

## 10. Close

- [ ] 10.1 `just spec-check`
- [ ] 10.2 `just mutants` (zero survivors in changed core code: boundaries 1 499 / 1 500 / 1 501, 9 / 10 frames, band edges)
- [ ] 10.3 `059-design-atdd` alignment review
- [ ] 10.4 `just lint`
- [ ] 10.5 `just test`
