# Tasks

These are briefs for the `implementer` sub-agent. **Blocked** until (a) the Security Architect and Critical Reviewer reviews are done and every `CRITICAL`/`IMPORTANT` finding is answered, (b) the owner has confirmed the examples in `example-map.md` and the open questions are answered, and (c) `noise-hold-and-audio-tail` is built (it sets the hold choices this change offers).

- **Slice workflow:** every slice starts with a red acceptance test carrying `spec: <capability>/<scenario-slug>` at the seam named in the example map. The implementer stops after the red test; the planner confirms solid red (AGENTS.md §10). A slice ends with a commit with the test green; run `just test-affected` and `just code-health --changed` after each. A red simulation step runs one scenario with `gs-sim run <id> --seed N`.
- **Layer rules:**
  - Safety logic lives once in the Rust core: validation, trust, rate limit, pending window and risk classification. Neither platform re-implements them.
  - The remote path ends in the same function as the local `SetNoiseGate` (`on_set_noise_gate`); do not add a second range check.
  - `ui-contract` models carry the state; UI never imports UniFFI or WASM types. Copy only in `locales/*.json`. Stable `testTag` ids (snake_case, shared with the web), never copy text. Safety colours only from `SafetyColors` / `--safety-*`.
  - Regenerate API snapshots with `just api-snapshot` after the intended core change; bless vectors and traces and review the diff by hand. Never hand-edit screenshot baselines.
- **Glossary:** add `remote gate change`, `applied`, `risky value` to `openspec/glossary/audio-monitoring.md` and the verbs to `AcceptanceAudioMonitoring.kt`.

## 0. Gate

- [ ] 0.1 Security Architect review and Critical Reviewer review of `design.md`, recorded in the PR description; every `CRITICAL`/`IMPORTANT` finding answered.
- [ ] 0.2 Owner has confirmed the examples and answered the questions in `example-map.md`; specs and tasks revised to match.

## 1. Slice: the baby applies a valid remote change (core)

Scenarios: `audio-monitoring/parent-makes-the-baby-less-sensitive`, `audio-monitoring/parent-makes-the-baby-more-sensitive`, `audio-monitoring/only-one-field-changed`, `link-supervision/message-shape-and-golden-vectors`, `link-supervision/status-carries-the-hold-time`

- [ ] 1.1 Red: a simulation scenario with a pinned parent sending `set_noise_gate` (−30 dBFS, 10 s over −40 dBFS, 5 s); the baby's status shows both values in the same tick.
- [ ] 1.2 Green: the `set_noise_gate` message (parse, encode, golden and negative vectors), the handler in `on_message_for_baby` calling the shared gate input, `noise_hold_ms` in `DeviceStatus`, `NoiseGateChanged` gaining `source` and the old values; expose through `ffi` and `wasm`, update the `api.txt` snapshots and generated TS types.
- [ ] 1.3 Commit with the tests green.

## 2. Slice: trust, range and rate limit (core)

Scenarios: `audio-monitoring/untrusted-link-is-ignored-attack`, `audio-monitoring/mailbox-never-carries-it-attack`, `audio-monitoring/talk-back-settings-stay-baby-only-attack`, `link-supervision/parent-message-cannot-change-another-setting-attack`, `link-supervision/new-attempt-after-a-drop`, `audio-monitoring/threshold-boundaries`, `audio-monitoring/hold-boundaries`, `audio-monitoring/one-field-out-of-range-rejects-the-whole-request`, `audio-monitoring/message-that-is-not-a-number`, `audio-monitoring/rate-limit-per-link`, `audio-monitoring/each-parent-link-has-its-own-limit`

- [ ] 2.1 Red: unit tests and a sim scenario for an unpinned parent (ignored), a mailbox envelope (dropped), the boundaries 999/1 000 and 0.0014/0.0015 and the 1 s rate limit at 999 and 1 000 ms; a proptest property that the baby gate equals the local `SetNoiseGate` result for any message.
- [ ] 2.2 Green: the trust predicate shared with talk-back, the rate limit per link (a dropped message starts no timer), rejection of the whole request.
- [ ] 2.3 Red/guard: the talk-back and "no other setting changes" assertions (a test of every other baby setting before and after).
- [ ] 2.4 Commit with the tests green.

## 3. Slice: the parent's pending, applied and failed states (core)

Scenarios: `audio-monitoring/confirmed-by-the-status`, `audio-monitoring/not-confirmed-failure`, `audio-monitoring/link-drops-during-a-change-failure`, `audio-monitoring/status-lost-after-a-successful-change`, `audio-monitoring/a-newer-request-replaces-a-pending-one`, `audio-monitoring/parent-core-refuses-a-request-that-comes-too-soon`

- [ ] 3.1 Red: sim scenarios with a link drop and a lost status; unit tests of the 11 s window (10 999 and 11 000 ms) like `QuietRequest`.
- [ ] 3.2 Green: the parent input `RequestNoiseGate`, the pending state, the match against the status, no resend or queue; expose through `ffi` and `wasm`; update the snapshots.
- [ ] 3.3 Commit with the tests green.

## 4. Slice: two parents and the active alert (core)

Scenarios: `audio-monitoring/two-parents-change-at-once`, `audio-monitoring/the-other-parent-sees-the-change-without-acting`, `audio-monitoring/local-and-remote-change-meet`, `link-supervision/hub-gate-follows-a-remote-change`, `audio-monitoring/change-in-a-quiet-room-fires-no-alert-failure-guard`, `audio-monitoring/change-during-an-active-alert`, `audio-monitoring/longer-hold-during-a-loud-gate`, `audio-monitoring/change-during-listen`, `audio-monitoring/change-during-a-talk`

- [ ] 4.1 Red/guard, one test each: the two-parent sim scenario with a deterministic tick order; the property "gate changes and `noise_alert` messages are identical for a local and a remote change with the same values".
- [ ] 4.2 Green: only what is missing (the hub follows through `follow_gate_settings`; status goes to every trusted parent).
- [ ] 4.3 Commit with the tests green.

## 5. Slice: risk classification (core)

Scenarios: `audio-monitoring/least-sensitive-value-is-allowed-with-a-warning`, `audio-monitoring/hold-warning`, `audio-monitoring/no-warning-at-the-sensitive-end`

- [ ] 5.1 Red: unit test of `is_risky_gate` at −25 dBFS and 10 s boundaries; exposed through both bindings.
- [ ] 5.2 Green: the constants and the function; snapshots updated.
- [ ] 5.3 Commit with the test green.

## 6. Slice: Android baby line and persistence

Scenarios: `audio-monitoring/line-after-a-remote-change`, `audio-monitoring/persisting-across-a-restart`, `audio-monitoring/local-change-shows-no-line`, `audio-monitoring/a-hold-value-without-a-choice`

- [ ] 6.1 Red: Kotlin acceptance DSL over `TestPhones`: a remote change shows the line and the new slider and hold values; a restart keeps them and shows no line; a local change shows no line.
- [ ] 6.2 Green: `ui-contract` `BabyMonitorState` field, `platform` handling of `NoiseGateChanged{source=parent}` and the settings store write, the kiosk line in `app` with a testTag.
- [ ] 6.3 Commit with the test green.

## 7. Slice: Android parent control

Scenarios: `audio-monitoring/undo-after-a-change`, `audio-monitoring/undo-after-the-other-parent-changed`, `audio-monitoring/undo-is-one-step`, `audio-monitoring/undo-does-not-survive-leaving`, `audio-monitoring/warning-colours-do-not-follow-night-mode`, `device-setup/control-on-the-monitoring-screen`, `device-setup/not-while-disconnected`

- [ ] 7.1 Red: Kotlin DSL: the "Sensitivity" button beside the meter, apply, pending, applied, failed, the warning chip, Undo and its disappearance; no sensitivity row in the parent's Settings list; no button while disconnected.
- [ ] 7.2 Green: `ParentMonitorState` fields, `AppController` method, `ParentModel` pending and undo (memory only), the Compose control with testTags `parent_sensitivity_*`, `SafetyColors` for the chip.
- [ ] 7.3 Commit with the test green.

## 8. Slice: web parent and web baby

Scenarios: `audio-monitoring/the-web-baby-takes-the-same-change`, `audio-monitoring/web-baby-keeps-nothing-after-closing`, `device-setup/web-parent-has-the-same-control`

- [ ] 8.1 Red: Vitest for `parent-model.ts` (pending, applied, failed, undo) and `baby-model.ts` (the line, memory-only), the component test for `ParentMonitorScreen.svelte`; a Playwright step only if an existing monitoring spec already covers the meter.
- [ ] 8.2 Green: `contract/models.ts`, the stores, the Svelte control with the same testTags and `--safety-*` colours, the WASM calls.
- [ ] 8.3 Commit with the tests green.

## 9. Slice: locales

- [ ] 9.1 Red: `just gen` or the literal lint fails on the missing keys (button, control labels, "Sensitivity set", the failed line, "Changed on another parent device", "too soon", the two warnings, Undo, the baby line).
- [ ] 9.2 Green: add the keys to `locales/en.json` (the failed state and the warnings tagged `critical`), generate the other 19 locales with the `machineTranslated` marker, run `just gen` and the i18n checks.
- [ ] 9.3 Commit with the checks green.

## 10. Close

- [ ] 10.1 `just mutants` once (background); zero survivors in changed core code unless listed with a proof.
- [ ] 10.2 `just spec-check --all`, the `059-design-atdd` alignment review, `just lint`, `just test`.
- [ ] 10.3 `refactor-scout` in diff mode against `origin/main` (AGENTS.md §10), then the PR with the review notes of 0.1.
- [ ] 10.4 Update `AGENTS.md` §9 (a row for remote sensitivity: the parent may set threshold and hold only; talk-back stays baby-only) and `docs/backlog.md`; archive the change.
