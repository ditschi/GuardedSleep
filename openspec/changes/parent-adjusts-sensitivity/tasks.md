# Tasks

These are briefs for the `implementer` sub-agent. **Blocked** until (a) the owner has confirmed the examples in `example-map.md` and the open questions are answered, and (b) `noise-hold-and-audio-tail` is built (it sets the hold choices this change offers). The Security Architect and Critical Reviewer reviews are done; the answers are in `design.md`, "Review responses".

- **Slice workflow:** every slice starts with a red acceptance test carrying `spec: <capability>/<scenario-slug>` at the seam named in the example map. The implementer stops after the red test; the planner confirms solid red (AGENTS.md §10). A slice ends with a commit with the test green; run `just test-affected` and `just code-health --changed` after each. A red simulation step runs one scenario with `gs-sim run <id> --seed N`.
- **Layer rules:**
  - Safety logic lives once in the Rust core: validation, trust, rate limit, pending window, undo precondition and risk classification. Neither platform re-implements them.
  - The remote path ends in the same function as the local `SetNoiseGate` (`on_set_noise_gate`); do not add a second range check.
  - `ui-contract` models carry the state; UI never imports UniFFI or WASM types. Copy only in `locales/*.json`. Stable `testTag` ids (snake_case, shared with the web), never copy text. Safety colours only from `SafetyColors` / `--safety-*`.
  - Regenerate API snapshots with `just api-snapshot` after the intended core change; bless vectors and traces and review the diff by hand. Never hand-edit screenshot baselines.
- **Glossary:** add `remote gate change`, `applied`, `risky value` to `openspec/glossary/audio-monitoring.md` and the verbs to `AcceptanceAudioMonitoring.kt`.

## 0. Gate

- [ ] 0.1 Owner has confirmed the examples and answered the questions in `example-map.md`; specs and tasks revised to match.
- [ ] 0.2 `noise-hold-and-audio-tail` is built.

## 1. Slice: the hub takes a remote change (core, red first)

Scenarios: `link-supervision/hub-gate-follows-a-remote-change`, `audio-monitoring/writing-links-values-win`, `audio-monitoring/two-parents-change-at-once`

- [ ] 1.1 Red: a simulation scenario with a baby hub and two pinned parents; the second link sends `set_noise_gate` (−25 dBFS) while the first is active; the shared gate and both statuses must show the second link's values.
- [ ] 1.2 Green: the message (parse, encode), the link action to the hub, the hub sets the shared gate with the writing link's parameters, the status flush to every trusted parent; expose through `ffi` and `wasm`; update `api.txt` and generated TS.
- [ ] 1.3 Commit with the test green.

## 2. Slice: a valid change applies (core)

Scenarios: `audio-monitoring/parent-makes-the-baby-less-sensitive`, `audio-monitoring/parent-makes-the-baby-more-sensitive`, `audio-monitoring/only-the-threshold-is-sent`, `audio-monitoring/web-baby-takes-the-same-change`, `link-supervision/message-shape-and-golden-vectors`, `link-supervision/status-carries-the-hold-time`

- [ ] 2.1 Red: unit and sim tests for both-field, threshold-only and hold-only requests and the status (`noise_hold_ms`, counter, `gate_changed_by`).
- [ ] 2.2 Green: optional fields, `DeviceStatus` fields in `protocol/device_status.rs`, `NoiseGateChanged` with `source` and old values, golden vectors through core, `ffi` (`remote_types.rs`) and `wasm`.
- [ ] 2.3 Commit with the tests green.

## 3. Slice: trust (core)

Scenarios: `link-supervision/untrusted-link-is-ignored-attack`, `link-supervision/mailbox-never-carries-it-attack`, `link-supervision/forgotten-parent-with-an-open-link-attack`, `link-supervision/message-from-a-superseded-attempt-attack`, `link-supervision/per-link-in-a-hub-attack`, `link-supervision/new-attempt-after-a-drop`

- [ ] 3.1 Red: unit tests and a sim scenario with unpinned, proof-less, forgotten and superseded links, and a sealed envelope from a PSK holder without a pin.
- [ ] 3.2 Green: the neutral trust predicate evaluated per message and link behind `proof_due`; the envelope decoder rejects the type structurally in core, `ffi` and `wasm`.
- [ ] 3.3 Guard: `link-supervision/parent-message-cannot-change-another-setting-attack` and `audio-monitoring/talk-back-settings-stay-baby-only-attack` (every other setting, talk budget, lease and chime unchanged; a talk in progress not extended).
- [ ] 3.4 Verify a web parent holds a pin and gets the control; `device-setup/legacy-unpinned-parent` shows the disabled button (core "remote gate allowed" flag).
- [ ] 3.5 Commit with the tests green.

## 4. Slice: range and parsing (core)

Scenarios: `audio-monitoring/threshold-boundaries`, `audio-monitoring/hold-boundaries`, `audio-monitoring/one-field-out-of-range-rejects-the-whole-request`, `audio-monitoring/empty-request-is-rejected`, `audio-monitoring/value-that-is-not-a-finite-number`, `audio-monitoring/oversized-message`, `link-supervision/subnormal-and-negative-zero`, `audio-monitoring/slider-end-converted-for-the-wire`

- [ ] 4.1 Red: boundary unit tests, negative vectors through all three bindings, an oversized-frame test, a proptest that the baby gate equals the local `SetNoiseGate` result for any message.
- [ ] 4.2 Green: strict typed parsing, size bound, all-or-nothing validation.
- [ ] 4.3 Commit with the tests green.

## 5. Slice: rate limit (core)

Scenarios: `link-supervision/baby-rate-limit-boundaries`, `link-supervision/legal-request-survives-jitter`, `link-supervision/parent-core-refuses-a-request-that-comes-too-soon`, `link-supervision/each-parent-link-has-its-own-limit`

- [ ] 5.1 Red: fake-clock tests at 749, 750 and 1 000 ms and the 800 ms jitter case.
- [ ] 5.2 Green: 750 ms per link on the baby (a dropped message starts no timer), 1 000 ms on the parent.
- [ ] 5.3 Commit with the tests green.

## 6. Slice: pending, applied, failed and the no-op flush (core)

Scenarios: `audio-monitoring/confirmed-by-the-status`, `audio-monitoring/same-values-are-confirmed`, `audio-monitoring/not-confirmed-failure`, `audio-monitoring/link-drops-during-a-change-failure`, `audio-monitoring/status-lost-after-a-successful-change`, `audio-monitoring/a-newer-request-replaces-a-pending-one`, `audio-monitoring/older-baby-unit-without-a-hold-time`, `audio-monitoring/slider-value-round-trip`

- [ ] 6.1 Red: sim scenarios with a link drop and a lost status; unit tests of the 11 s window (10 999 and 11 000 ms) and of the no-op flush.
- [ ] 6.2 Green: parent input `RequestNoiseGate` in `link/input.rs`, the pending state, exact match against the status, the flush at most once per clock value, no resend or queue; expose through `ffi` and `wasm`; update the snapshots.
- [ ] 6.3 Commit with the tests green.

## 7. Slice: other parents and visibility (core)

Scenarios: `audio-monitoring/the-other-parent-sees-the-change-without-acting`, `audio-monitoring/risky-result-notifies-the-other-parent`, `audio-monitoring/parent-that-caused-the-change-sees-no-banner`, `audio-monitoring/overwritten-by-the-other-parent`, `audio-monitoring/joining-later`, `audio-monitoring/older-parent-app`, `audio-monitoring/local-and-remote-change-meet`

- [ ] 7.1 Red: tests of the single banner rule on the counter, the risky notification flag and the chip from status.
- [ ] 7.2 Green: the parent core model fields; `is_risky_gate` and the constants, exposed through both bindings.
- [ ] 7.3 Commit with the tests green.

## 8. Slice: no alert and undo (core)

Scenarios: `audio-monitoring/change-in-a-quiet-room-fires-no-alert-failure-guard`, `audio-monitoring/change-during-an-active-alert`, `audio-monitoring/longer-hold-during-a-loud-gate`, `audio-monitoring/change-during-listen`, `audio-monitoring/change-during-a-talk`, `audio-monitoring/undo-after-a-change`, `audio-monitoring/undo-after-the-other-parent-changed`, `audio-monitoring/undo-is-one-step`, `audio-monitoring/undo-expires`, `audio-monitoring/undo-does-not-survive-leaving`

- [ ] 8.1 Red/guard: the property "gate changes and `noise_alert` messages are identical for a local and a remote change with the same values"; undo precondition and expiry unit tests.
- [ ] 8.2 Green: the undo input with its precondition in the parent core; expose through the bindings.
- [ ] 8.3 Commit with the tests green.

## 9. Slice: Android baby line and persistence

Scenarios: `audio-monitoring/line-after-a-remote-change`, `audio-monitoring/line-survives-a-restart`, `audio-monitoring/touching-the-controls-ends-the-line`, `audio-monitoring/local-change-shows-no-line`, `audio-monitoring/store-write-lost`, `audio-monitoring/a-hold-value-without-a-choice`

- [ ] 9.1 Red: Kotlin acceptance DSL over `TestPhones`: the line and new slider values after a remote change; a restart keeps values and line until a touch; a local change shows no line; a debounced store write (and a lost write) test.
- [ ] 9.2 Green: `BabyMonitorState` fields, `platform` handling of `NoiseGateChanged{source=parent}` with the debounced store write of values, source and previous values, the kiosk line and risky chip with testTags.
- [ ] 9.3 Commit with the test green.

## 10. Slice: Android parent control

Scenarios: `audio-monitoring/hold-warning`, `audio-monitoring/no-warning-at-the-sensitive-end`, `audio-monitoring/warning-colours-do-not-follow-night-mode`, `audio-monitoring/least-sensitive-value-is-allowed-with-a-warning`, `device-setup/control-on-the-monitoring-screen`, `device-setup/not-while-disconnected`, `device-setup/parent-settings-list-has-no-sensitivity-row`, `audio-monitoring/legacy-unpinned-parent`

- [ ] 10.1 Red: Kotlin DSL: the "Sensitivity" button beside the meter, apply, pending, applied, failed, the warning chip, the banner, Undo; no sensitivity row in the parent Settings list; no button while disconnected; a disabled button with a reason for a legacy parent.
- [ ] 10.2 Green: `ParentMonitorState` fields from the core model, `AppController` method, the Compose control with testTags `parent_sensitivity_*`, `SafetyColors` for the chip, the ongoing notification text and the one ordinary notification.
- [ ] 10.3 Commit with the test green.

## 11. Slice: web parent, web baby, locales

Scenarios: `device-setup/web-parent-has-the-same-control`, `audio-monitoring/web-parent-on-an-android-baby`, `audio-monitoring/web-baby-keeps-nothing-after-closing`

- [ ] 11.1 Red: Vitest for `parent-model.ts` and `baby-model.ts`, a component test for `ParentMonitorScreen.svelte`, storage tests (`web-controller.test.ts`, e2e 21) with a remote change: nothing stored, also not in the remember-this-browser record.
- [ ] 11.2 Green: `contract/models.ts`, the stores, the Svelte control with the same testTags and `--safety-*` colours, the WASM calls.
- [ ] 11.3 Locales red: the literal lint or `just gen` fails on missing keys (button, labels, "Sensitivity set", failed, banner, "too soon", the warnings, Undo, the baby line, disabled reason); green: add keys to `locales/en.json` (failed, warnings, banner tagged `critical`), generate the other 19 locales with `machineTranslated`, run `just gen`.
- [ ] 11.4 Commit with the checks green.

## 12. Docs and close

- [ ] 12.1 Update `docs/concept/threat-model.md` in the same PR: section 1 asset "Alarm availability" (a paired parent can lower sensitivity), 3.6 (a stolen parent phone can desensitise), 3.8, 3.9 (web baby memory-only), 4, 5, 6 and the security-review-alpha row.
- [ ] 12.2 Update `AGENTS.md` §7 (guard text: the parent message sets only the listed gate fields) and §9 (a row for remote sensitivity; talk-back stays baby-only) and `docs/backlog.md`.
- [ ] 12.3 One remote change in a sim scenario so the log-canary test covers it.
- [ ] 12.4 `just mutants` once (background); zero survivors in changed core code unless listed with a proof.
- [ ] 12.5 `just spec-check`, the `059-design-atdd` alignment review, `just lint`, `just test`.
- [ ] 12.6 `refactor-scout` in diff mode against `origin/main` (AGENTS.md §10), then the PR; archive the change.
