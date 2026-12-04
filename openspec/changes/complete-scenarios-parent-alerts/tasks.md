# Tasks

Values and seams: `example-map.md` (rules 2, 6, 8 and 9). Slice order: 0, 1, 2 (core), 3, 4, 5, 6, 7. Every test that proves a scenario carries `spec: parent-alerts/<slug>`. A guard test that passes at once is reported as a guard; a guard that fails is a new divergence and goes to the owner before any code change. Each slice: the implementer writes the red test and stops, the planner confirms solid red, then green and a commit. The web part is its own slice after the Android part.

Verify per seam (each with a timeout): core `scripts/cargo.sh test -p guardedsleep-core` and `-p guardedsleep-sim`; Android `just test-affected` (JVM tests of `:platform`), `just verify-android` at the end; web `just test-web`; binding changes additionally `just api-snapshot` then `just api-check`; always `just spec-check`.

## 0. Coordination

- [x] 0.1 Owner confirmation of the example map: decisions 3, 4, 7, 8 (no change of volume) and 9 of 2026-12-04 (rules 2, 6 and 9).
- [x] 0.2 Owner answers of 2026-12-04 folded in: rule 8's two examples confirmed (G), loud heartbeat (K). Still open for the owner, recorded as a planner assumption: the decision 7 reading (service restart with the notification). Verify: example map shows rule 8 `confirmed`.
- [ ] 0.3 Before archiving: reconcile with `alpha-field-test-feedback` (it should rename its scenario "Headphones connected with "Speaker only"" to "Alert tones on the speaker with headphones"; this change must keep the title because MODIFIED cannot drop a scenario) and with `rework-noise-alerting` (it takes the stop, pause, alert style and escalation requirements that this change left out). Rebase the block of whichever change archives second on the archived text, keeping both sides. Verify: `openspec validate --all --strict`.
- [ ] 0.4 Critical Reviewer on design D1 (event flag, join window) and the open interpretations; answers recorded in design "Critical review". Verify: the section lists each finding with its answer. Blocks slice 2.
- [ ] 0.5 `059-design-atdd` review of map, specs, design and these tasks; outcome in design. Verify: outcome "ready".

## 1. Slice: markers on existing tests

- [ ] 1.1 Add markers (no logic change) for the two scenarios whose tests already assert the values: "Baby fusses again after a minute" (`ParentModelTest` noise event tests, `DiscreetAlertTest`) and "Phone on silent" (channel and alarm-usage assertions). "Headphones connected with "Speaker only"" takes no marker (owned by `alpha-field-test-feedback`, see 0.3). Where a test asserts weaker values, sharpen it; a sharpened assertion that fails moves to its requirement's slice. `just spec-check` today reports every scenario untested (no marker exists). Verify: it reports exactly these 13 untested after this slice: A loud heartbeat extends the event; A loud heartbeat during a talk does not extend the event (edge); Noise just before the event ends; Noise after the event ended (failure); Headphones connected with "Speaker only"; Gain zero; Gain outside the range; Gain changed during an event; Output stays on the device; Alert channels bypass Do Not Disturb; Ringer mode untouched (failure); App killed by the system; No start after a reboot.
- [ ] 1.2 Commit

## 2. Slice: the core owns the end of the event (core, then platforms)

Blocked by 0.4 (design D1). Runs before slices 3 and 4.

- [ ] 2.1 Red (core, `crates/guardedsleep-core/src/link/tests`, plus one `gs-scenario` run). Guards, expected to pass at once because the core already ends events at 120 000 ms: Noise just before the event ends (119 999 ms), Baby fusses again after a minute (60 s), A loud heartbeat extends the event (loud heartbeat at 100 s, noise at 200 s continues; the core already does this and the test pins it). New cases, red because the flag and the event do not exist yet: `continued` flag on every alert; `NoiseEnded { last_loud_ms }` at the end of a quiet event; a talk's noise pause ignores a loud heartbeat (A loud heartbeat during a talk does not extend the event (edge), guard if built). The real red of the platform behaviour is Noise after the event ended (failure) at 239 000 ms (slice 3); in the core the 120 000 ms and 239 000 ms alerts must carry `continued == false` and a new escalation count. Report each as red or guard.
- [ ] 2.2 Green: `continued` on `LinkEvent::NoiseAlert` and `NoiseEnded { last_loud_ms }` (design D1); one `just api-snapshot`; vectors and traces regenerated and reviewed by hand; every binding's tests. Verify: `scripts/cargo.sh test -p guardedsleep-core`, `just api-check`.
- [ ] 2.3 Commit

## 3. Slice: Android follows the core

- [ ] 3.1 Red (DSL over `TestPhones`, `ParentModelTest`): Noise after the event ended (failure) on the phone (noise at 120 s and 239 s: full-screen alert, audio, repeating vibration; today the second continues); Noise just before the event ends (one short vibration, no full-screen alert). New DSL verbs need `openspec/glossary.md` entries.
- [ ] 3.2 Green: replace `NoiseTracker` (delete it, `NOISE_EVENT_JOIN_MS` and `NOISE_QUIET_AFTER_MS`) by an event-driven `eventActive` flag that `ParentModel` sets from `continued == false`, `onTest`, `onEscalated`, `playsBackToSound` and `restartsQuietAfterTalk` and clears on `NoiseEnded`; the probe path stays out of it. Verify: `just test-affected`; commit.

## 4. Slice: web follows the core

- [ ] 4.1 Red (Vitest): the two scenarios against `parent-model.ts` with the regenerated WASM types.
- [ ] 4.2 Green: delete `noise-tracker.ts`; `just test-web`, `just api-check`; commit.

## 5. Slice: gain and output

- [ ] 5.1 Red (`MediaEngineSeamTest` with a fake track, `SettingsRepository`/pairing tests): Gain zero (factor 0.0, haptics and notification stay); Gain outside the range (250 % to 2.0, -10 % to 0.0, 100 % to 1.0); Gain changed during an event (0.5 at once, event not restarted); Output stays on the device (not in the pairing record, not sent). The web client has no gain or output setting; no web part.
- [ ] 5.2 Green where red, after owner confirmation for any guard that fails; commit.

## 6. Slice: Do Not Disturb, ringer and process kill

- [ ] 6.1 Red or guard (Robolectric, after 0.2): Alert channels bypass Do Not Disturb (HIGH, bypass, no sound, alarm usage); Ringer mode untouched (failure) (fake AudioManager, silent stays silent through a noise event and a connection alarm); App killed by the system (`MonitorServiceTest`: a start without an intent returns `START_STICKY`, `ensureRun` resumes from the stored pairing, the notification is posted again); No start after a reboot (merged manifest has no boot receiver and no `RECEIVE_BOOT_COMPLETED`).
- [ ] 6.2 Green where red; commit.

## 7. Close

- [ ] 7.1 `just spec-check` green for this change; `just mutants` on the changed core code (zero survivors unless listed in `tools/mutants/equivalent.toml` with a proof).
- [ ] 7.2 refactor-scout in diff mode if the diff exceeds ~50 code lines; accepted findings fixed.
- [ ] 7.3 `just lint`, `just test`; PR (ask the owner before merging).
