# Tasks

These are briefs for the `implementer` sub-agent. **Blocked** until section 0 is done. This change starts after `parent-adjusts-sensitivity` is archived (see `design.md` D11).

- **Slice workflow:** every slice starts with a red acceptance test carrying `spec: <capability>/<scenario-slug>` at the seam named in the example map. The implementer stops after the red test; the planner confirms solid red (AGENTS.md §10). A slice ends with a commit with the test green; run `just test-affected` and `just code-health --changed` after each. A red simulation step runs one scenario with `gs-sim run <id> --seed N`.
- **Layer rules:**
  - Safety logic lives once in the Rust core: the window, the re-report, validation of W, the event window and the claim span. Neither platform re-implements them; no platform timers.
  - W is validated in the one `validate_gate_params`, for the local and the remote path; no second range check.
  - `ui-contract` models carry the state; UI never imports UniFFI or WASM types. Copy only in `locales/*.json` (no `critical` key). Stable `testTag` ids (`gate_window_*`). Never hand-edit screenshot baselines.
  - Regenerate API snapshots with `just api-snapshot`; bless vectors and traces and review the diff by hand.
- **Boundaries for mutation testing:** W at exactly twice the hold, 60 000 and 60 001 ms, 119.9 s and 120.0 s event window, 9.9 s and 10.0 s rate limit, 0.9 s and 1.0 s loud time, the window entry bound at 60 s with 100 ms samples.
- **Glossary:** add `window`, `loud time`, `event window`, `re-report` to `openspec/glossary/audio-monitoring.md` and the verbs to `AcceptanceAudioMonitoring.kt`.

## 0. Gate

- [ ] 0.1 Owner confirmed the examples and answered the open questions in `example-map.md`; specs and tasks match.
- [ ] 0.2 `parent-adjusts-sensitivity` is archived; this change is rebased on `main` (overlap check of AGENTS.md §10.3 for `link/config.rs`, `hub/gate.rs`, `protocol/device_status.rs`).
- [ ] 0.3 Critical Review (mandatory, AGENTS.md §6: the change alters a core safety rule); the originator answers every `CRITICAL` and `IMPORTANT` finding in `design.md` ("Review responses").
- [ ] 0.4 `docs/backlog.md` "In progress" names this change as started (the WIP place is free or the owner made an exception).

## 1. Slice: the window rule in the gate (core, red first)

Scenarios: `audio-monitoring/short-cries-with-pauses-add-up`, `audio-monitoring/window-of-twice-the-hold-time-keeps-the-old-coverage`, `audio-monitoring/sparse-cries-never-add-up-failure-guard`, `audio-monitoring/continuous-cry-opens-at-the-hold-time`, `audio-monitoring/background-loud-for-a-fifth-of-the-time-alerts`, `audio-monitoring/dense-sound-opens-as-today-union`, `audio-monitoring/loud-time-is-not-counted-again-after-the-gate-turns-quiet`, `audio-monitoring/gate-still-turns-quiet-after-2-seconds`, `audio-monitoring/gate-turns-loud-when-the-loud-time-reaches-the-hold-time`, `audio-monitoring/old-loud-time-leaves-the-window`, `audio-monitoring/coverage-counts-only-the-last-hold-time`, `audio-monitoring/talking-with-natural-pauses`, `audio-monitoring/crying-after-a-long-noisy-background-failure-guard`, `audio-monitoring/occasional-knocks`

- [ ] 1.1 Red: a gate test with W 30 s and hold 5 s: 2 s on / 3 s off opens at 10.9 s today never; the sim scenario for the same cry.
- [ ] 1.2 Green: `has_held` stays and a window rule is added (open on either; sums the loud time in the last W); the window clears at quiet and on `restart_hold`; the entry bound grows to cover 60 s at 100 ms samples (`MAX_WINDOW_ENTRIES`). `RELEASE_MS`, tail and claim span untouched. Bless existing vectors and traces, review the diff by hand.
- [ ] 1.3 Commit with the tests green.

## 2. Slice: W as a per-link value (core, message, status, vectors)

Scenarios: `audio-monitoring/fresh-baby-unit`, `audio-monitoring/window-of-twice-the-hold-is-accepted`, `audio-monitoring/window-below-twice-the-hold-time-is-rejected`, `audio-monitoring/window-range`, `audio-monitoring/hold-time-raised-above-half-the-window`, `audio-monitoring/two-parents-with-different-windows`, `audio-monitoring/window-beyond-the-sample-buffer`, `audio-monitoring/changing-the-window-fires-no-alert-failure-guard`, `link-supervision/request-without-a-window`, `link-supervision/request-with-a-window`, `link-supervision/invalid-window-rejected`, `link-supervision/old-baby-device`, `link-supervision/window-of-each-parent-is-separate`

- [ ] 2.1 Red: unit tests for `validate_gate_params` at the boundaries and a sim scenario with two parents with different windows.
- [ ] 2.2 Green: `GateParams.window`, `LinkConfig.window_ms`, per-parent gates, optional `window_ms` in `set_noise_gate`, optional `noise_window_ms` in `DeviceStatus`, "applied" on carried fields only, raise rule on a hold-only change, 30 s default for an absent field. `ffi`/`wasm` façades, `just api-snapshot`, generated TS types, golden and negative vectors through every binding.
- [ ] 2.3 Commit with the tests green.

## 3. Slice: re-report in the gate (core)

Scenarios: `audio-monitoring/short-sound-after-an-alert-is-re-reported`, `audio-monitoring/event-window-boundary`, `audio-monitoring/cough-inside-the-event-window-failure-guard`, `audio-monitoring/no-alert-before-failure-guard`, `audio-monitoring/loud-time-of-the-first-cry-does-not-count`, `audio-monitoring/re-report-at-most-once-per-10-seconds`, `audio-monitoring/crying-all-night-buzzes-at-most-every-10-seconds-failure-guard`, `link-supervision/re-report-carries-the-marker`, `link-supervision/normal-alert-has-no-marker`, `link-supervision/wrong-marker-type-rejected`

- [ ] 3.1 Red: sim scenario: alert at 4.9 s, quiet at 9.9 s, a sound of 1.2 s at 50 s; expect a `noise_alert` with the marker and the same event number at 50.9 s.
- [ ] 3.2 Green: event window per link (`NOISE_EVENT_QUIET_MS`), early opening at 1 s of loud time, a named 10 s constant, held-back sound keeps counting, no new `seq` and no missed-events entry, `reopen` on `noise_alert` and in `protocol/data`. Vectors and traces blessed.
- [ ] 3.3 Commit with the tests green.

## 4. Slice: claim span and the parent's short vibration (core)

Scenarios: `audio-monitoring/re-report-keeps-the-claim-calm`, `parent-alerts/short-vibration-in-the-running-event`, `parent-alerts/unknown-event-falls-back-to-a-normal-alert`, `parent-alerts/silenced-parent-stays-calm`, `parent-alerts/old-parent-device`

- [ ] 4.1 Red: sim scenario with two parents: A acknowledges, the sound returns at 50.9 s, B gets nothing.
- [ ] 4.2 Green: the hub sound span lasts until every event window has run out (`hub/claim.rs`, `hub/gate.rs`); the parent core (`link/noise_event.rs`) emits one short vibration effect for a re-report of the running event, falls back to a normal alert for an unknown event.
- [ ] 4.3 Add the qualifier ("inside the event window") to the scenario "A new sound after silence rings" of `audio-monitoring` (after `parent-adjusts-sensitivity` is archived).
- [ ] 4.4 Commit with the tests green.

## 5. Slice: Android

Scenarios: `device-setup/default-shown`, `device-setup/choices-limited-by-the-hold-time`, `device-setup/hold-raised-moves-the-window`, `device-setup/parent-changes-the-window`, `parent-alerts/short-vibration-in-the-running-event`

- [ ] 5.1 Red: a Robolectric test for the baby Advanced row and the parent's "More" row by `gate_window_*` ids, and a JVM test for one short vibration without sound.
- [ ] 5.2 Green: `ui-contract` models, `platform` per-pairing store field (default 30 000 ms), `app` rows and the vibration effect.
- [ ] 5.3 Commit with the tests green.

## 6. Slice: web

Scenarios: `device-setup/default-shown`, `device-setup/choices-limited-by-the-hold-time`, `device-setup/parent-changes-the-window`

- [ ] 6.1 Red: Vitest on the model and a Playwright check by `gate_window_*` ids.
- [ ] 6.2 Green: `contract/models.ts`, the models, `ParentMonitorScreen.svelte` and the Advanced settings; the web baby stores nothing; a short vibration where the browser allows it.
- [ ] 6.3 Commit with the tests green.

## 7. Slice: copy and documents

- [ ] 7.1 `locales/*.json`: the row label and the hint, en master and the AI-translated locales, none `critical`; `just gen`.
- [ ] 7.2 `docs/concept/threat-model.md`: alarm availability and the false-alarm cost (about 17 % duty at the defaults); glossary and DSL verbs.

## 8. Close

- [ ] 8.1 `just mutants` on the changed Rust with zero survivors (boundaries listed above).
- [ ] 8.2 `just spec-check`, `just lint`, `openspec validate --all --strict`, `just test-affected` once after the last edit; the emulator gate if the sim traces changed Android behaviour.
- [ ] 8.3 Archive with `/openspec-archive-change`; update `docs/backlog.md`.
