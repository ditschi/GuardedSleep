# Tasks

These are briefs for the `implementer` sub-agent. **Blocked** until (a) the owner has confirmed the examples in `example-map.md` and answered its open questions, (b) a second Critical Review round on the way A rework (hub gates, calm-parent risk) is answered, and (c) `noise-hold-and-audio-tail` is built (one baby hold and tail; this change splits them per link).

- **Slice workflow:** every slice starts with a red acceptance test carrying `spec: <capability>/<scenario-slug>` at the seam named in the example map. The implementer stops after the red test; the planner confirms solid red (AGENTS.md §10). A slice ends with a commit with the test green; run `just test-affected` and `just code-health --changed` after each. A red simulation step runs one scenario with `gs-sim run <id> --seed N`.
- **Layer rules:**
  - Safety logic lives once in the Rust core: validation, trust, per-link gates, event correlation, rate limit, pending window, undo precondition and risk classification. Neither platform re-implements them.
  - The remote path ends in the same function as the local `SetNoiseGate` (`on_set_noise_gate`); no second range check.
  - `ui-contract` models carry the state; UI never imports UniFFI or WASM types. Copy only in `locales/*.json`. Stable `testTag` ids, never copy text. Safety colours only from `SafetyColors` / `--safety-*`.
  - Regenerate API snapshots with `just api-snapshot`; bless vectors and traces and review the diff by hand. Never hand-edit screenshot baselines.
- **Glossary:** add `own gate`, `remote gate change`, `applied`, `risky value`, `default` to `openspec/glossary/audio-monitoring.md` and the verbs to `AcceptanceAudioMonitoring.kt`.

## 0. Gate

- [ ] 0.1 Owner has confirmed the examples and answered the questions in `example-map.md`; specs and tasks revised to match.
- [ ] 0.2 Second Critical Review round (way A) answered; `noise-hold-and-audio-tail` is built.

## 1. Slice: per-link gates in the hub (core, red first)

Scenarios: `audio-monitoring/sensitive-parent-does-not-wake-the-calm-one`, `link-supervision/two-links-two-gates`, `link-supervision/one-level-two-decisions`, `link-supervision/microphone-path-per-link`

- [ ] 1.1 Red: a simulation scenario with a baby hub and two pinned parents with different params; a sound between the thresholds alerts and streams audio to one parent only.
- [ ] 1.2 Green: one `NoiseGate` per link on the shared samples (`hub/gate.rs`, `hub/mod.rs`), `apply_gate` per link, `SetMic{link}` from the link's own gate, `follow_gate_settings` stops copying params; a single link behaves as before (existing sim traces unchanged).
- [ ] 1.3 Commit with the tests green.

## 2. Slice: event correlation across gates (core)

Scenarios: `audio-monitoring/both-gates-open`, `audio-monitoring/different-hold-times`, `audio-monitoring/acknowledging-ends-the-others-open-alert`, `audio-monitoring/a-later-gate-joins-the-event`, `audio-monitoring/a-gate-opens-after-the-acknowledgement`, `audio-monitoring/a-new-sound-after-silence-is-a-new-event`, `audio-monitoring/only-one-parents-gate-opened`, `link-supervision/link-leaves-the-hub`

- [ ] 2.1 Red: sim scenarios with overlapping and sequential gates and an acknowledgement; the missed-events log records one event.
- [ ] 2.2 Green: hub event number allocated by the first opening gate and reused while any gate is loud; `NoiseAckedElsewhere` and the missed-events log on that id; restart, hold and talk-end per gate; grace, probe and places adjusted.
- [ ] 2.3 Commit with the tests green.

## 3. Slice: a valid change applies to the own link (core)

Scenarios: `audio-monitoring/parent-makes-its-own-gate-less-sensitive`, `audio-monitoring/parent-makes-its-own-gate-more-sensitive`, `audio-monitoring/only-the-threshold-is-sent`, `audio-monitoring/the-other-parent-is-unchanged`, `audio-monitoring/web-baby-takes-the-same-change`, `link-supervision/message-shape-and-golden-vectors`, `link-supervision/status-carries-the-hold-time`

- [ ] 3.1 Red: unit and sim tests for both-field, threshold-only and hold-only requests; the status of that link only.
- [ ] 3.2 Green: optional fields, `noise_hold_ms` in `protocol/device_status.rs`, `NoiseGateChanged` with a link id and `source`, golden vectors through core, `ffi` (`remote_types.rs`) and `wasm`.
- [ ] 3.3 Commit with the tests green.

## 4. Slice: trust (core)

Scenarios: `link-supervision/untrusted-link-is-ignored-attack`, `link-supervision/mailbox-never-carries-it-attack`, `link-supervision/forgotten-parent-with-an-open-link-attack`, `link-supervision/message-from-a-superseded-attempt-attack`, `link-supervision/per-link-in-a-hub-attack`, `link-supervision/new-attempt-after-a-drop`

- [ ] 4.1 Red: tests with unpinned, proof-less, forgotten and superseded links and a sealed envelope from a PSK holder without a pin.
- [ ] 4.2 Green: the neutral trust predicate per message and link behind `proof_due`; the envelope decoder rejects the type structurally in core, `ffi` and `wasm`.
- [ ] 4.3 Guard: `link-supervision/parent-message-cannot-change-another-setting-attack` and `audio-monitoring/talk-back-settings-stay-baby-only-attack`.
- [ ] 4.4 Verify a web parent holds a pin and gets the control; the core "remote gate allowed" flag drives `audio-monitoring/legacy-unpinned-parent`.
- [ ] 4.5 Commit with the tests green.

## 5. Slice: range and parsing (core)

Scenarios: `audio-monitoring/threshold-boundaries`, `audio-monitoring/hold-boundaries`, `audio-monitoring/one-field-out-of-range-rejects-the-whole-request`, `audio-monitoring/empty-request-is-rejected`, `audio-monitoring/value-that-is-not-a-finite-number`, `audio-monitoring/oversized-message`, `link-supervision/subnormal-and-negative-zero`, `audio-monitoring/slider-end-converted-for-the-wire`

- [ ] 5.1 Red: boundary tests, negative vectors through all three bindings, an oversized-frame test, a proptest that the link's gate equals the local `SetNoiseGate` result for any message.
- [ ] 5.2 Green: strict typed parsing, size bound, all-or-nothing validation.
- [ ] 5.3 Commit with the tests green.

## 6. Slice: rate limit (core)

Scenarios: `link-supervision/baby-rate-limit-boundaries`, `link-supervision/legal-request-survives-jitter`, `link-supervision/parent-core-refuses-a-request-that-comes-too-soon`, `link-supervision/each-parent-link-has-its-own-limit`

- [ ] 6.1 Red: fake-clock tests at 749, 750 and 1 000 ms and the 800 ms jitter case.
- [ ] 6.2 Green: 750 ms per link on the baby (a dropped message starts no timer), 1 000 ms on the parent.
- [ ] 6.3 Commit with the tests green.

## 7. Slice: pending, applied, failed and the no-op flush (core)

Scenarios: `audio-monitoring/confirmed-by-the-status`, `audio-monitoring/same-values-are-confirmed`, `audio-monitoring/not-confirmed-failure`, `audio-monitoring/link-drops-during-a-change-failure`, `audio-monitoring/status-lost-after-a-successful-change`, `audio-monitoring/a-newer-request-replaces-a-pending-one`, `audio-monitoring/older-baby-unit-without-a-hold-time`, `audio-monitoring/slider-value-round-trip`

- [ ] 7.1 Red: sim scenarios with a link drop and a lost status; unit tests of the 11 s window (10 999 and 11 000 ms) and the no-op flush.
- [ ] 7.2 Green: parent input `RequestNoiseGate` in `link/input.rs`, the pending state, exact match against the status, flush at most once per clock value, no resend or queue; expose through `ffi` and `wasm`; update the snapshots.
- [ ] 7.3 Commit with the tests green.

## 8. Slice: default, reset, other parent's relation, risk (core)

Scenarios: `audio-monitoring/baby-default-reaches-parents-without-their-own-setting`, `audio-monitoring/newly-paired-parent-gets-the-default`, `audio-monitoring/reset-all-parents`, `audio-monitoring/other-parent-is-less-sensitive`, `audio-monitoring/single-parent-shows-no-relation`, `audio-monitoring/older-parent-app`, `audio-monitoring/least-sensitive-value-is-allowed-with-a-warning`

- [ ] 8.1 Red: tests of the default, the reset, the relation derived in the core and `is_risky_gate` at −25 dBFS and 10 s.
- [ ] 8.2 Green: default and "own values" per link, `ResetAllParents` baby input, the relation in the status, `is_risky_gate` through both bindings.
- [ ] 8.3 Commit with the tests green.

## 9. Slice: no alert and undo (core)

Scenarios: `audio-monitoring/change-in-a-quiet-room-fires-no-alert-failure-guard`, `audio-monitoring/change-during-an-active-alert`, `audio-monitoring/longer-hold-during-a-loud-gate`, `audio-monitoring/change-during-listen`, `audio-monitoring/change-during-a-talk`, `audio-monitoring/undo-after-a-change`, `audio-monitoring/undo-after-the-baby-was-reset`, `audio-monitoring/undo-is-one-step`, `audio-monitoring/undo-expires`, `audio-monitoring/undo-does-not-survive-leaving`

- [ ] 9.1 Red/guard: the property "gate changes and `noise_alert` messages are identical for a local and a remote change"; undo precondition and expiry tests.
- [ ] 9.2 Green: the undo input with its precondition in the parent core.
- [ ] 9.3 Commit with the tests green.

## 10. Slice: Android baby (default, reset, lines, persistence)

Scenarios: `audio-monitoring/line-after-a-parents-change`, `audio-monitoring/values-survive-a-restart`, `audio-monitoring/touching-the-controls-ends-the-lines`, `audio-monitoring/store-write-lost`, `audio-monitoring/a-hold-value-without-a-choice`

- [ ] 10.1 Red: Kotlin DSL over `TestPhones`: a line per parent after a remote change; a restart keeps values per pairing; touching the slider ends the lines; "Reset all parents"; the debounced and lost store write.
- [ ] 10.2 Green: `BabyMonitorState` per-parent lines, `platform` handling of `NoiseGateChanged{link,source}` and the debounced per-pairing store write, the reset action, kiosk lines and chips with testTags.
- [ ] 10.3 Commit with the test green.

## 11. Slice: Android parent control

Scenarios: `audio-monitoring/hold-warning`, `audio-monitoring/no-warning-at-the-sensitive-end`, `audio-monitoring/warning-colours-do-not-follow-night-mode`, `audio-monitoring/own-setting-statement`, `device-setup/control-on-the-monitoring-screen`, `device-setup/not-while-disconnected`, `device-setup/parent-settings-list-has-no-sensitivity-row`

- [ ] 11.1 Red: Kotlin DSL: the "Sensitivity" button for this device, apply, pending, applied, failed, the warning chip, the own-setting statement and the other parent's relation, Undo; no sensitivity row in the parent Settings list; no button while disconnected; a disabled button with a reason for a legacy parent.
- [ ] 11.2 Green: `ParentMonitorState` fields from the core model, `AppController` method, the Compose control with testTags `parent_sensitivity_*`, `SafetyColors` for the chip.
- [ ] 11.3 Commit with the test green.

## 12. Slice: web parent, web baby, locales, docs

Scenarios: `device-setup/web-parent-has-the-same-control`, `audio-monitoring/web-parent-on-an-android-baby`, `audio-monitoring/web-baby-keeps-nothing-after-closing`

- [ ] 12.1 Docs first: update `docs/concept/threat-model.md` in the same PR: section 1 asset "Alarm availability" (a parent can lower its own sensitivity), 3.6 (a stolen parent phone can blind its own link), 3.8, 3.9 (web baby memory-only), 4, 5, 6, the security-review-alpha row, and the new residual risk: the calm parent is protected only by its own setting.
- [ ] 12.2 Update `AGENTS.md` §7 (guard text: the parent message sets only the listed gate fields of its own link) and §9 (a row for per-parent sensitivity; talk-back stays baby-only) and `docs/backlog.md`.
- [ ] 12.3 Red: Vitest for `parent-model.ts` and `baby-model.ts`, a component test for `ParentMonitorScreen.svelte`, storage tests (`web-controller.test.ts`, e2e 21) with a remote change: nothing stored, also not in the remember-this-browser record. Green: `contract/models.ts`, the stores, the Svelte control with the same testTags and `--safety-*` colours.
- [ ] 12.4 Locales: red on the literal lint or `just gen` for missing keys (button, labels, "Sensitivity set", failed, the relation lines, the own-setting statement, "too soon", the warnings, Undo, "Reset all parents", the baby line, the disabled reason); green: add keys to `locales/en.json` (failed, warnings, statement tagged `critical`), generate the other 19 locales with `machineTranslated`, run `just gen`.
- [ ] 12.5 One remote change in a sim scenario so the log-canary test covers it.
- [ ] 12.6 Commit with the checks green.

## 13. Close

- [ ] 13.1 `just mutants` once (background); zero survivors in changed core code unless listed with a proof.
- [ ] 13.2 `just spec-check`, the `059-design-atdd` alignment review, `just lint`, `just test`.
- [ ] 13.3 `refactor-scout` in diff mode against `origin/main` (AGENTS.md §10), then the PR; archive the change.
