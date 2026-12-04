# Tasks

Values and seams: `example-map.md` (rules 1 to 9). Slice order: 0, 1, 4 (core), 2, 3, 5, 6, 7 to 11, 12. Every test that proves a scenario carries `spec: parent-alerts/<slug>`. A guard test that passes at once is reported as a guard; a guard that fails is a new divergence and goes to the owner before any code change. Each slice: the implementer writes the red test and stops, the planner confirms solid red, then green and a commit. Web parts are their own slices after the Android part.

Verify per seam (each with a timeout): core `scripts/cargo.sh test -p guardedsleep-core` and `-p guardedsleep-sim`; Android `just test-affected` (JVM tests of `:platform`), `just verify-android` at the end; web `just test-web`; binding changes additionally `just api-snapshot` then `just api-check`; always `just spec-check`.

## 0. Coordination

- [x] 0.1 Owner confirmation of the example map: decisions 1 to 9 of 2026-12-04 (rules 1 to 7 and 9).
- [x] 0.2 Owner answers of 2026-12-04 (A to K) folded in: rule 8's two examples confirmed (G), decision 6 applies to the pause end (F), Stop choice (A, D, E), Stop then pause ending in noise rings (B), loud heartbeat (K). Still open for the owner, recorded as planner assumptions: Q17 (10-minute pause preselected), Q18 ("permanent" = rest of the current event), and the decision 7 reading (service restart with the notification). Verify: example map shows rule 8 `confirmed`.
- [ ] 0.3 Before archiving: reconcile with `redesign-calm-ui` (its "Pause noise alerts" text must read 5, 10 or 30 minutes; its scenario "Pause survives a restart" carries the values 30-minute pause, restart at 5 min, 25 min remain, `set_snooze` sent, noise at 6 min silent, and the test under it takes that marker) and with `alpha-field-test-feedback` (it should rename its scenario "Headphones connected with "Speaker only"" to "Alert tones on the speaker with headphones"; this change must keep the title because MODIFIED cannot drop a scenario). Rebase the block of whichever change archives second on the archived text, keeping both sides. Verify: `openspec validate --all --strict`.
- [ ] 0.4 Critical Reviewer on design D1 (event flags, join window), D2 (core stop state) and D8 (dialog) and the open interpretations; answers recorded in design "Critical review". Verify: the section lists each finding with its answer. Blocks slice 4.
- [ ] 0.5 `059-design-atdd` review of map, specs, design and these tasks; outcome in design. Verify: outcome "ready".
- [ ] 0.6 Copy: add the 11 keys of design D8 (`alert.stopChoice.*`, `alert.stopEvent.*`) to `locales/en.json` and all 20 catalogues (non-English values marked `machineTranslated`; `stopEvent.warningBody`, `stopEvent.confirm`, `stopEvent.back`, `stopChoice.title` tagged `critical` in `locales/critical.json`), run `just gen`; Maestro and Playwright select by the test ids of D8, never by copy text. Verify: `just gen`, `just lint-text`, the literal lint. Needed before slices 2 and 3 turn green.

## 1. Slice: markers on existing tests

- [ ] 1.1 Add markers (no logic change) for the two scenarios whose tests already assert the values: "Baby fusses again after a minute" (`ParentModelTest` noise event tests, `DiscreetAlertTest`) and "Phone on silent" (channel and alarm-usage assertions). "Headphones connected with "Speaker only"" and "Snooze ends during crying" take no marker (owned by `alpha-field-test-feedback` and `redesign-calm-ui`, see 0.3). Where a test asserts weaker values, sharpen it; a sharpened assertion that fails moves to its requirement's slice. `just spec-check` today reports every scenario untested (no marker exists). Verify: it reports exactly these 31 untested after this slice: A loud heartbeat extends the event; A loud heartbeat during a talk does not extend the event (edge); Noise just before the event ends; Headphones connected with "Speaker only"; Gain zero; Gain outside the range; Alert channels bypass Do Not Disturb; Ringer mode untouched (failure); App killed by the system; No start after a reboot; Snooze ends during crying; Pause lengths; Stop sound opens a choice; Cancelling the choice changes nothing (edge); Stop vibration follows the same rules; Warning before the stop; Stop for this event lasts for the event; Stop for this event ends with the event; Pause during a running event; Pause runs out; Parent ends the pause during crying; Parent ends the pause after the crying stopped; Pause from Stop ends in noise; Expired pause after a restart (failure); Wall clock changes during a pause; Escalated sound at the chosen gain; Stop after an escalation; Pause after an escalation; Gain changed during an event; Output stays on the device; Noise after the event ended (failure).
- [ ] 1.2 Commit

## 2. Slice: the Stop choice and the confirmed stop (Android, on the core inputs of slice 4)

Needs slice 4's core inputs (`stop_noise_event`, `snooze_for`, `stopped` flag); order: slice 4 first, then this slice. The platform holds no stopped flag and no timer (design D2).

- [ ] 2.1 Red (`ParentModelTest`, `DiscreetAlertTest`, a `StopChoiceState` test on the UI contract): Stop sound opens a choice (nothing stops, 10 preselected); Cancelling the choice changes nothing (edge) (cancel, back, tap beside; the escalation timer keeps running in "Vibrate only"); Warning before the stop; Stop for this event lasts for the event (reports at 40 s and 70 s, loud heartbeats to 110 s: silent; today the next alert unmutes); Stop for this event ends with the event; Stop vibration follows the same rules (pause 5 and confirmed stop, escalation at 120 s starts no audio); Stop after an escalation; Pause after an escalation; Pause from Stop ends in noise (pause 10 min, noise at 605 s, new event rings at 610 s).
- [ ] 2.2 Green: `UiContract.kt` gets `StopChoiceState` (design D8); `ParentModel` opens the dialog on Stop and calls the controller's `snoozeFor(minutes)` or `stopNoiseEvent()`; `onNoise` no longer clears any stop (the core's `stopped` flag is the only source). Compose dialog with the D8 test ids and keys. Verify: `just test-affected`.
- [ ] 2.3 Commit

## 3. Slice: the Stop choice on the web

- [ ] 3.1 Red (`apps/web/src/lib/platform/parent-model.test.ts`, component test for `NoiseAlertScreen.svelte`): the same scenarios of 2.1 against the web parent model and dialog, with the same markers and the D8 test ids (`data-testid`). The web needs fixing today: it follows the old per-alert rule.
- [ ] 3.2 Green: the web `parent-model.ts`, store and `NoiseAlertScreen.svelte` follow (same dialog, same core events through the WASM façade); `just test-web`; commit.

## 4. Slice: the core owns the end of the event (core, then platforms)

Blocked by 0.4 (design D1, D2). Runs before slices 2 and 3.

- [ ] 4.1 Red (core, `crates/guardedsleep-core/src/link/tests`, plus one `gs-scenario` run). Guards, expected to pass at once because the core already ends events at 120 000 ms: Noise just before the event ends (119 999 ms), Baby fusses again after a minute (60 s), A loud heartbeat extends the event (loud heartbeat at 100 s, noise at 200 s continues; the core already does this and the test pins it). New cases, red because the event does not exist yet: `continued` and `stopped` flags on every alert; `stop_noise_event()` holds for the rest of the event (reports, loud heartbeats and escalation timer do not clear it; `NoiseEnded` or a new event does; no re-arm); `snooze_for` accepts 5, 10 and 30 minutes only, sets the end from the core's `now` and acknowledges the event; a talk's noise pause ignores a loud heartbeat (A loud heartbeat during a talk does not extend the event (edge), guard if built); `NoiseEnded { last_loud_ms }` at the end of a quiet event; `NoiseRestarted` when a snooze ends within 13 000 ms of the last loud report (and no event, with `NoiseEnded`, at 13 001 ms); The real red of the platform behaviour is Noise after the event ended (failure) at 239 000 ms (slice 5); in the core the 120 000 ms and 239 000 ms alerts must carry `continued == false` and a new escalation count. Report each as red or guard.
- [ ] 4.2 Green: `continued` and `stopped` on `LinkEvent::NoiseAlert`, `NoiseEnded { last_loud_ms }`, `NoiseRestarted`, and the inputs `stop_noise_event` and `snooze_for` (design D1-A, D2; `restart_snoozed_noise_event` takes `out`); one `just api-snapshot`; vectors and traces regenerated and reviewed by hand; every binding's tests. Verify: `scripts/cargo.sh test -p guardedsleep-core`, `just api-check`.
- [ ] 4.3 Commit

## 5. Slice: Android follows the core

- [ ] 5.1 Red (DSL over `TestPhones`, `ParentModelTest`): Noise after the event ended (failure) on the phone (noise at 120 s and 239 s: full-screen alert, audio, repeating vibration; today the second continues); Noise just before the event ends (one short vibration, no full-screen alert). New DSL verbs need `openspec/glossary.md` entries.
- [ ] 5.2 Green: replace `NoiseTracker` (delete it, `NOISE_EVENT_JOIN_MS` and `NOISE_QUIET_AFTER_MS`) by an event-driven `eventActive` flag that `ParentModel` sets from `continued == false`, `onTest`, `onEscalated`, `playsBackToSound` and `restartsQuietAfterTalk` and clears on `NoiseEnded`; the probe path stays out of it. Verify: `just test-affected`; commit.

## 6. Slice: web follows the core

- [ ] 6.1 Red (Vitest): the two scenarios against `parent-model.ts` with the regenerated WASM types.
- [ ] 6.2 Green: delete `noise-tracker.ts`; `just test-web`, `just api-check`; commit.

## 7. Slice: a pause stops a running alert, and its end (Android)

- [ ] 7.1 Red (`ParentModelTest`): Pause during a running event (audio, vibration and full-screen alert stop in the same call; report at 30 s stays silent); Pause lengths (5, 10, 30 on the tile and in the dialog, no other); Pause runs out (loud report at 29 min 40 s paused, 30 min ends, no alert); Parent ends the pause during crying (13 000 ms: the alert starts at once, start time 0); Parent ends the pause after the crying stopped (13 001 ms: no alert).
- [ ] 7.2 Green: `ParentModel.snooze` (copy "Pause noise alerts") calls `snooze_for` and stops sound, vibration and full-screen alert (design D3); the platform's snooze-end alert follows the core's `NoiseRestarted` event (built in slice 4) and `STILL_LOUD_MS` is deleted (design D4). The core test `snooze_that_ends_in_noise_starts_the_count_over` is slice 4's. Verify: `just test-affected`.
- [ ] 7.3 Commit

## 8. Slice: pause in the web parent model

- [ ] 8.1 Red (`parent-model.test.ts`, `snooze-state.ts`): Pause during a running event; Pause lengths; Pause runs out; Parent ends the pause during crying and after the crying stopped.
- [ ] 8.2 Green; `just test-web`; commit.

## 9. Slice: pause after a restart (Android)

- [ ] 9.1 Red (`LinkControllerTest`, `SnoozeState` tests with a fake clock that separates wall and elapsed time): Expired pause after a restart (failure) (no pause, stored value removed); Wall clock changes during a pause (back and forward by 1 h, ends at 10 min elapsed). The remaining-time test (30-minute pause, restart at 5 min, 25 min remain, `set_snooze` sent) carries `redesign-calm-ui`'s marker for "Pause survives a restart" (0.3). The web client stores no pairing material and no snooze on disk; confirm with the storage tests before skipping a web part.
- [ ] 9.2 Green: `SnoozeState.restore` and `LinkController.restoreSnooze` clear the stored value of an expired end (design D5). Verify: `just test-affected`.
- [ ] 9.3 Commit

## 10. Slice: gain, output and escalated volume

- [ ] 10.1 Red (`MediaEngineSeamTest` with a fake track, `SettingsRepository`/pairing tests, `DiscreetAlertTest`): Gain zero (factor 0.0, haptics and notification stay); Gain outside the range (250 % to 2.0, -10 % to 0.0, 100 % to 1.0); Gain changed during an event (0.5 at once, event not restarted); Output stays on the device (not in the pairing record, not sent); Escalated sound at the chosen gain (Vibrate only, 150 %, Speaker only, factor 1.5 on the alarm stream). The web client has no gain or output setting; no web part.
- [ ] 10.2 Green where red, after owner confirmation for any guard that fails; commit.

## 11. Slice: Do Not Disturb, ringer and process kill

- [ ] 11.1 Red or guard (Robolectric, after 0.2): Alert channels bypass Do Not Disturb (HIGH, bypass, no sound, alarm usage); Ringer mode untouched (failure) (fake AudioManager, silent stays silent through a noise event and a connection alarm); App killed by the system (`MonitorServiceTest`: a start without an intent returns `START_STICKY`, `ensureRun` resumes from the stored pairing, the notification is posted again); No start after a reboot (merged manifest has no boot receiver and no `RECEIVE_BOOT_COMPLETED`).
- [ ] 11.2 Green where red; commit.

## 12. Close

- [ ] 12.1 `just spec-check` green for this change; `just mutants` on the changed core code (zero survivors unless listed in `tools/mutants/equivalent.toml` with a proof).
- [ ] 12.2 refactor-scout in diff mode if the diff exceeds ~50 code lines; accepted findings fixed.
- [ ] 12.3 `just lint`, `just test`; PR (ask the owner before merging).
