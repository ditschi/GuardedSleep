# Tasks

Values and seams: `example-map.md` (rules 1 to 9). Every test that proves a scenario carries `spec: parent-alerts/<slug>`. A guard test that passes at once is reported as a guard; a guard that fails is a new divergence and goes to the owner before any code change. Each slice: the implementer writes the red test and stops, the planner confirms solid red, then green and a commit. Web parts are their own slices after the Android part.

Verify per seam (each with a timeout): core `scripts/cargo.sh test -p guardedsleep-core` and `-p guardedsleep-sim`; Android `just test-affected` (JVM tests of `:platform`), `just verify-android` at the end; web `just test-web`; binding changes additionally `just api-snapshot` then `just api-check`; always `just spec-check`.

## 0. Coordination

- [x] 0.1 Owner confirmation of the example map: decisions 1 to 9 of 2026-12-04 (rules 1 to 7 and 9).
- [ ] 0.2 Owner says yes to the two `proposed` examples of rule 8 (Alert channels bypass Do Not Disturb, Ringer mode untouched) and to the two readings under design "Left out" (decision 6 applies to the snooze end; decision 7 means service restart with the notification). Verify: example map shows them `confirmed`.
- [ ] 0.3 Before archiving: reconcile with `redesign-calm-ui` (rename "Snooze" requirements here to its "pause" vocabulary or merge them with "Pause end time and expiry"; keep "Pause survives a restart" and "Remaining snooze after a restart" consistent) and with `alpha-field-test-feedback` (the duplicate scenario title "Headphones connected with "Speaker only""). Rebase the block of whichever change archives second on the archived text, keeping both sides. Verify: `openspec validate --all --strict`.
- [ ] 0.4 Critical Reviewer on design D1 (event flags, join window) and the open interpretations; answers recorded in design "Critical review". Verify: the section lists each finding with its answer. Blocks slice 3.
- [ ] 0.5 `059-design-atdd` review of map, specs, design and these tasks; outcome in design. Verify: outcome "ready".

## 1. Slice: markers on existing tests

- [ ] 1.1 Add markers (no logic change) for the existing scenarios whose tests already assert the values: "Baby fusses again after a minute" (`ParentModelTest` noise event tests, `DiscreetAlertTest`), "Phone on silent" (channel and alarm-usage assertions, as far as they exist), "Headphones connected with "Speaker only"" only if `alpha-field-test-feedback` 6.8 has not taken it. Where a test asserts weaker values, sharpen it; a sharpened assertion that fails moves to its requirement's slice. Verify: `just spec-check` lists only the scenarios of slices 2 to 11 as untested.
- [ ] 1.2 Commit

## 2. Slice: Stop sound holds for the event (Android)

- [ ] 2.1 Red (`ParentModelTest`, `DiscreetAlertTest`): Stop sound lasts for the event (t = 10 s stop, reports at 40 s and 70 s: no audio, no vibration, no full-screen alert, visual state stays; today the next alert unmutes); Stop sound ends with the event; Stop sound after an escalation (Discreet, escalation at 120 s, stop at 130 s, noise at 160 s).
- [ ] 2.2 Green: `ParentModel.onNoise` no longer clears `soundStopped`; it is cleared by the event's end and by a new event only (design D2). Verify: `just test-affected`.
- [ ] 2.3 Commit

## 3. Slice: Stop sound holds for the event (web)

- [ ] 3.1 Red (`apps/web/src/lib/platform/parent-model.test.ts`): the same three scenarios against the web parent model, with the same markers.
- [ ] 3.2 Green: the web `parent-model.ts` follows; `just test-web`; commit.

## 4. Slice: the core owns the end of the event (core, then platforms)

Blocked by 0.4 (design D1).

- [ ] 4.1 Red (core, `crates/guardedsleep-core/src/link/tests`, plus one `gs-scenario` run): Noise just before the event ends (alert at 119 999 ms is flagged as continuing, one event); Noise after the event ended (failure) (alerts at 120 000 ms and 239 000 ms are flagged as starting a new event, `NoiseEnded` emitted at 120 000 ms, a new escalation count); Baby fusses again after a minute (alert at 60 s continues). Report each as red or guard.
- [ ] 4.2 Green: `continued` on `LinkEvent::NoiseAlert`, `NoiseEnded` event (design D1-A); `just api-snapshot`; vectors and traces regenerated and reviewed by hand; every binding's tests. Verify: `scripts/cargo.sh test -p guardedsleep-core`, `just api-check`.
- [ ] 4.3 Commit

## 5. Slice: Android follows the core

- [ ] 5.1 Red (DSL over `TestPhones`, `ParentModelTest`): Noise after the event ended (failure) on the phone (noise at 120 s and 239 s: full-screen alert, audio, repeating vibration; today the second continues); Noise just before the event ends (one short vibration, no full-screen alert). New DSL verbs need `openspec/glossary.md` entries.
- [ ] 5.2 Green: delete `NoiseTracker`, `NOISE_EVENT_JOIN_MS` and `NOISE_QUIET_AFTER_MS`; `ParentModel` follows `continued` and `NoiseEnded`. Verify: `just test-affected`; commit.

## 6. Slice: web follows the core

- [ ] 6.1 Red (Vitest): the two scenarios against `parent-model.ts` with the regenerated WASM types.
- [ ] 6.2 Green: delete `noise-tracker.ts`; `just test-web`, `just api-check`; commit.

## 7. Slice: snooze stops a running alert, and its end

- [ ] 7.1 Red (`ParentModelTest`, core `snooze_that_ends_in_noise_starts_the_count_over`): Snooze during a running event (audio, vibration and full-screen alert stop in the same call; report at 30 s stays silent); Snooze runs out (29 min 59 s snoozed, 30 min ends); Parent ends the snooze during crying (13 000 ms: alert within 13 s); Parent ends the snooze after the crying stopped (13 001 ms: no alert).
- [ ] 7.2 Green: `ParentModel.snooze` stops sound, vibration and full-screen alert (design D3); the platform's snooze-end alert follows the core's `NoiseRestarted` event and `STILL_LOUD_MS` is deleted (design D4, after slice 4); core `NoiseRestarted` with `api-snapshot`. Verify: core and `just test-affected`.
- [ ] 7.3 Commit

## 8. Slice: snooze in the web parent model

- [ ] 8.1 Red (`parent-model.test.ts`, `snooze-state.ts`): Snooze during a running event; Snooze runs out; Parent ends the snooze during crying and after the crying stopped.
- [ ] 8.2 Green; `just test-web`; commit.

## 9. Slice: snooze survives a restart (Android)

- [ ] 9.1 Red (`LinkControllerTest`, `SnoozeState` tests with a fake clock that separates wall and elapsed time): Remaining snooze after a restart (25 min remain, `set_snooze` sent); Expired snooze after a restart (failure) (no snooze, stored value removed); Wall clock changes during a snooze (back and forward by 1 h, ends at 10 min elapsed). The web client stores no pairing material and no snooze on disk; confirm with the storage tests before skipping a web part.
- [ ] 9.2 Green: `SnoozeState.restore` and `LinkController.restoreSnooze` clear the stored value of an expired end (design D5). Verify: `just test-affected`.
- [ ] 9.3 Commit

## 10. Slice: gain, output and escalated volume

- [ ] 10.1 Red (`MediaEngineSeamTest` with a fake track, `SettingsRepository`/pairing tests, `DiscreetAlertTest`): Gain zero (factor 0.0, haptics and notification stay); Gain outside the range (250 % to 2.0, -10 % to 0.0, 100 % to 1.0); Gain changed during an event (0.5 at once, event not restarted); Output stays on the device (not in the pairing record, not sent); Escalated sound at the chosen gain (Discreet, 150 %, Speaker only, factor 1.5 on the alarm stream). The web client has no gain or output setting; no web part.
- [ ] 10.2 Green where red, after owner confirmation for any guard that fails; commit.

## 11. Slice: Do Not Disturb, ringer and process kill

- [ ] 11.1 Red or guard (Robolectric, after 0.2): Alert channels bypass Do Not Disturb (HIGH, bypass, no sound, alarm usage); Ringer mode untouched (failure) (fake AudioManager, silent stays silent through a noise event and a connection alarm); App killed by the system (`MonitorServiceTest`: a start without an intent returns `START_STICKY`, `ensureRun` resumes from the stored pairing, the notification is posted again); No start after a reboot (merged manifest has no boot receiver and no `RECEIVE_BOOT_COMPLETED`).
- [ ] 11.2 Green where red; commit.

## 12. Close

- [ ] 12.1 `just spec-check` green for this change; `just mutants` on the changed core code (zero survivors unless listed in `tools/mutants/equivalent.toml` with a proof).
- [ ] 12.2 refactor-scout in diff mode if the diff exceeds ~50 code lines; accepted findings fixed.
- [ ] 12.3 `just lint`, `just test`; PR (ask the owner before merging).
