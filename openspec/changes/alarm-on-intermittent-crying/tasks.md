# Tasks

These are briefs for the `implementer` sub-agent. **Blocked** until section 0 is done. This change starts after `parent-adjusts-sensitivity` is archived (see `design.md` D11).

- **Slice workflow:** every slice starts with a red acceptance test carrying `spec: <capability>/<scenario-slug>` at the seam named in the example map. The implementer stops after the red test; the planner confirms solid red (AGENTS.md §10). A slice ends with a commit with the test green; run `just test-affected` and `just code-health --changed` after each. A red simulation step runs one scenario with `gs-sim run <id> --seed N`.
- **Layer rules:**
  - Safety logic lives once in the Rust core: the window, the re-report, validation of W, the event window and the claim span. Neither platform re-implements them; no platform timers.
  - W is range-checked in the one pure `validate_gate_params`; the stored-hold rule lives in one `resolve_gate_change(stored, request)` for the local and the remote path; no second range check. A status value out of range is ignored (old baby), never rejected.
  - `ui-contract` models carry the state; UI never imports UniFFI or WASM types. Copy only in `locales/*.json` (no `critical` key). Stable `testTag` ids (`gate_window_*`). Never hand-edit screenshot baselines.
  - Regenerate API snapshots with `just api-snapshot`; bless vectors and traces and review the diff by hand.
- **Boundaries for mutation testing:** W at exactly twice the hold, 60 000 and 60 001 ms, 119.9 s and 120.0 s event window, 29.9 s and 30.0 s rate limit, 0.9 s and 1.0 s loud time, the window bound at 60 s with 100 ms and 50 ms samples, the upgrade of a re-report at exactly the hold time.
- **Glossary:** add `window`, `loud time`, `event window`, `re-report`, `full alarm` to `openspec/glossary/audio-monitoring.md` and the verbs to `AcceptanceAudioMonitoring.kt`.

## 0. Gate

- [ ] 0.1 Owner confirmed the examples and answered the open questions in `example-map.md`; specs and tasks match.
- [x] 0.2 `parent-adjusts-sensitivity` is archived; this change is rebased on `main` (overlap check of AGENTS.md §10.3 for `link/config.rs`, `hub/gate.rs`, `protocol/device_status.rs`).
- [x] 0.3 Critical Review (mandatory, AGENTS.md §6: the change alters a core safety rule); answered in `design.md` ("Review answers (2026-12-14)").
- [x] 0.4 `docs/backlog.md` "In progress" names this change as started (the WIP place is free or the owner made an exception).

## 1. Slice: the window rule in the gate (core, red first)

Scenarios: `audio-monitoring/short-cries-with-pauses-add-up`, `audio-monitoring/window-of-twice-the-hold-time-keeps-the-old-coverage`, `audio-monitoring/sparse-cries-never-add-up-failure-guard`, `audio-monitoring/continuous-cry-opens-at-the-hold-time`, `audio-monitoring/background-loud-for-a-quarter-of-the-time-alerts`, `audio-monitoring/dense-sound-opens-as-today-union`, `audio-monitoring/loud-time-is-not-counted-again-after-the-gate-turns-quiet`, `audio-monitoring/stretch-expiry-keeps-the-loud-time`, `audio-monitoring/old-rule-coverage-stays-within-the-last-hold-time`, `audio-monitoring/gate-still-turns-quiet-after-2-seconds`, `audio-monitoring/gate-turns-loud-after-hold-time-and-coverage`, `audio-monitoring/coverage-counts-only-the-last-hold-time`, `audio-monitoring/old-loud-time-leaves-the-window`, `audio-monitoring/talking-with-natural-pauses`, `audio-monitoring/crying-after-a-long-noisy-background-failure-guard`, `audio-monitoring/occasional-knocks`, `audio-monitoring/door-slams`, `audio-monitoring/baby-cries`, `audio-monitoring/sparse-samples`, `audio-monitoring/continuous-sound-shorter-than-the-hold-time`, `audio-monitoring/lone-knock-after-a-gap-in-the-samples`, `audio-monitoring/throttled-tab-alternating-loud-samples`

- [x] 1.1 Red: a gate test with W 30 s and hold 5 s: 2 s on / 3 s off opens at 10.9 s (today never); the sim scenario for the same cry; an explicit test that the stretch expiry keeps the loud time and one that the old rule's coverage stays over the last hold (0.5 s on / 1.5 s off opens at 18.4 s, not 8.4 s); a test that a continuous cry opens at 4.9 s.
- [x] 1.2 Green: `has_held` stays and a window rule is added (open on either; sums the loud time in the last W). Remove the window clear at stretch expiry (`gate.rs` lines 98 to 104: the expiry ends the stretch only); the old rule keeps coverage over the last hold only. The window clears at quiet and on `restart_hold`. The loud time is stored as coalesced runs bounded by time, not by an entry count (replaces `MAX_WINDOW_ENTRIES`), so a 60 s window works with 100 ms and with 50 ms samples. `RELEASE_MS`, tail and claim span untouched. Bless existing vectors and traces (the 4.9 s opening changes the golden traces), review the diff by hand.
- [x] 1.3 Commit with the tests green.

## 2. Slice: W as a per-link value (core, message, status, vectors)

Scenarios: `audio-monitoring/fresh-baby-unit`, `audio-monitoring/window-of-twice-the-hold-time-is-accepted`, `audio-monitoring/window-below-twice-the-hold-time-is-rejected`, `audio-monitoring/window-range`, `audio-monitoring/hold-time-raised-above-half-the-window`, `audio-monitoring/two-parents-with-different-windows`, `audio-monitoring/window-below-twice-the-stored-hold-time-is-rejected`, `audio-monitoring/setting-stored-before-this-change`, `audio-monitoring/window-beyond-the-sample-buffer`, `audio-monitoring/changing-the-window-fires-no-alert-failure-guard`, `link-supervision/request-without-a-window`, `link-supervision/request-with-a-window`, `link-supervision/invalid-window-rejected`, `link-supervision/odd-window-values-rejected`, `link-supervision/old-baby-device`, `link-supervision/status-window-out-of-range-is-ignored`, `link-supervision/window-of-each-parent-is-separate`

- [x] 2.1 Red: unit tests for `validate_gate_params` (range, the pair rule) at the boundaries, for `resolve_gate_change` (window against the stored hold, hold-only raise), for the status parse (2 000 to 60 000 accepted, 70 000 and a string ignored as an old baby) and a sim scenario with two parents with different windows; negative vectors for NaN, 1e400, -0.0, a subnormal, a string and 60 001.
- [x] 2.2 Green: `GateParams.window`, `LinkConfig.window_ms`, per-parent gates, optional `window_ms` in `set_noise_gate`, optional `noise_window_ms` in `DeviceStatus`, "applied" on carried fields only, `resolve_gate_change`, raise rule on a hold-only change, 20 s default for a stored setting without the field and none for an old baby (no row, no `window_ms` sent). `ffi`/`wasm` façades, `just api-snapshot`, generated TS types, golden and negative vectors through every binding.
- [x] 2.3 Commit with the tests green.

## 3. Slice: re-report in the gate (core)

Scenarios: `audio-monitoring/short-sound-after-an-alert-is-re-reported`, `audio-monitoring/first-re-report-after-the-alert-is-not-delayed`, `audio-monitoring/event-window-boundary`, `audio-monitoring/re-report-does-not-extend-the-event-window`, `audio-monitoring/cough-inside-the-event-window-failure-guard`, `audio-monitoring/no-alert-before-failure-guard`, `audio-monitoring/loud-time-of-the-first-cry-does-not-count`, `audio-monitoring/sustained-cry-after-an-alert-gives-a-re-report-and-then-a-full-alarm`, `audio-monitoring/dense-sound-after-an-alert-upgrades-as-today`, `audio-monitoring/a-cry-of-minutes-inside-the-event-window-always-reaches-a-full-alarm-failure-guard`, `audio-monitoring/re-report-at-most-once-per-30-seconds`, `audio-monitoring/crying-all-night-gives-at-most-four-re-reports-per-event-window-failure-guard`, `audio-monitoring/re-report-during-an-outage-is-a-missed-sound`, `link-supervision/re-report-carries-the-marker`, `link-supervision/normal-alert-has-no-marker`, `link-supervision/full-alarm-inside-the-event-window-has-no-marker`, `link-supervision/wrong-marker-type-rejected`

- [ ] 3.1 Red: sim scenario: alert at 4.9 s, quiet at 9.9 s, a sound of 1.2 s at 50 s; expect a `noise_alert` with the marker and the same event number at 50.9 s; a second: a cry of 6 s at 50 s gives the marker at 50.9 s and an unmarked alert at 54.9 s; boundaries at 127.8/127.9 s and 80.8/80.9 s.
- [ ] 3.2 Green: event window per link (`NOISE_EVENT_QUIET_MS`, extended only by the loud samples of a full alarm), early opening at 1 s of loud time, the named `REREPORT_MIN_GAP_MS` of 30 000 ms, held-back sound keeps counting, upgrade to an unmarked full alarm at the hold (never held back by the gap), no new `seq` and no missed-events entry on a trusted link, a re-report without a trusted link counted in the missed-events report (count, maximum level, offset), `reopen` and the event number on `noise_alert` and in `protocol/data`. Vectors and traces blessed.
- [ ] 3.2a Red then green: sim scenario, alert, gate quiet, a sound of 2 s on / 1.5 s off from t0: re-report at t0+0.9 s, unmarked full alarm at t0+5.0 s (the old `has_held` rule), not at t0+7.9 s. The upgrade is the union of `has_held` and loud time >= hold. Mutation boundary: test both sides of the `has_held` boundary for the upgrade (stretch of 4.9 s and 5.0 s; coverage just below and at half of the last hold).
- [ ] 3.3 Commit with the tests green.

## 4. Slice: claim and the parent's short vibration (core)

Scenarios: `audio-monitoring/re-report-keeps-the-claim-calm`, `audio-monitoring/sustained-cry-after-an-alert-rings-the-silenced-parent`, `parent-alerts/short-vibration-in-the-running-event`, `parent-alerts/unknown-event-falls-back-to-a-normal-alert`, `parent-alerts/silenced-parent-stays-calm`, `parent-alerts/full-alarm-rings-the-silenced-parent`, `parent-alerts/paused-parent-gets-nothing-and-no-breakthrough`, `parent-alerts/no-vibration-while-talking-or-listening`, `parent-alerts/old-parent-device`

- [ ] 4.1 Red: sim scenario with two parents: A acknowledges, a short sound returns at 50.9 s and B gets nothing; a cry of 6 s: B stays calm at 50.9 s and rings at 54.9 s.
- [ ] 4.2 Green: only a marked re-report raises no effect for a link a live claim has silenced; the hub's sound span is not stretched; a full alarm is a new sound for the claim (`hub/claim.rs`, `hub/gate.rs`). The parent core (`link/noise_event.rs`) trusts the marker and the baby's event number, emits one short vibration effect for the latest full alarm's number, runs no event window of its own, falls back to a normal alert for an unknown number, does not call `note_pause_loud` for a re-report and emits no vibration while the parent talks or listens live.
- [ ] 4.3 The scenario "A new sound after silence rings" of `audio-monitoring` stays as it is (guard, not a change; after `parent-adjusts-sensitivity` is archived).
- [ ] 4.4 Commit with the tests green.

## 5. Slice: Android

Scenarios: `device-setup/default-shown`, `device-setup/choices-limited-by-the-hold-time`, `device-setup/hold-raised-moves-the-window`, `device-setup/parent-changes-the-window`, `device-setup/old-baby-shows-no-window-row`, `device-setup/reset-all-parents-returns-the-window`, `device-setup/own-setting-chip-for-a-window`

- [x] 5.1 Red: a Robolectric test for the baby Advanced row and the parent's "More" row by `gate_window_*` ids (also: no row for an old baby, Reset all parents, the "Own setting" chip), and a JVM test for the store. The JVM test for one short vibration without sound is open (a later slice).
- [x] 5.2 Green: `ui-contract` models, `platform` store field (default 20 000 ms for a stored setting without it), `app` rows. The baby's own window lives in `SettingsRepository` like threshold and hold; a parent's own window is kept per pairing in `StoredOwnGate` and restored through `RestoreOwnGate` (`NoiseGateChanged` carries it too). The vibration effect is open (a later slice).
- [ ] 5.3 Commit with the tests green.

## 6. Slice: web

Scenarios: `device-setup/web-baby-stores-nothing`, `device-setup/plain-copy`, `parent-alerts/web-parent-sees-a-cue`

- [x] 6.1 Red: Vitest on the model and the cue, and a Playwright check by `gate_window_*` ids. (Window part done; the re-report cue test is still open and waits for slices 3/4.)
- [ ] 6.2 Green (window part done: models, Advanced settings, parent control, local `window_ms` in the core; the re-report cue and the vibration are still open, they wait for slices 3/4): `contract/models.ts`, the models, `ParentMonitorScreen.svelte` and the Advanced settings; the web baby stores nothing; the web parent shows a visible cue for a re-report (copy key `webScreens.monitor.rereportCue`, added to `locales/*.json` in this task, because the i18n check fails on a key that nothing uses) and vibrates where the browser has the Vibration API.
- [ ] 6.3 Commit with the tests green.

## 7. Slice: copy and documents

- [x] 7.1 `locales/*.json`: the Advanced row label and hint, the "More" row label (own key); en master and the AI-translated locales, none `critical`; the copy asks "within how many seconds" and never says window or hold; `just gen`.
- [x] 7.2 `docs/concept/threat-model.md`: alarm availability and the false-alarm cost (about 25 % duty at the defaults); release notes mention that an old parent in a household with a new one gets every re-report as a full alarm; glossary and DSL verbs.

## 8. Close

- [ ] 8.1 `just mutants` on the changed Rust with zero survivors (boundaries listed above).
- [ ] 8.2 `just spec-check`, `just lint`, `openspec validate --all --strict`, `just test-affected` once after the last edit; the emulator gate if the sim traces changed Android behaviour.
- [ ] 8.3 Archive with `/openspec-archive-change`; update `docs/backlog.md`.
