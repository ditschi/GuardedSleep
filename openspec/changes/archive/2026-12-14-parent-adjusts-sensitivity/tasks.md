# Tasks

These are briefs for the `implementer` sub-agent. **Blocked** until the checks in section 0 are done and `noise-hold-and-audio-tail` is built or at least its branches exist to stack on.

- **Stacking:** this change **stacks on the branches of `noise-hold-and-audio-tail`** (`docs/noise-hold-and-audio-tail`, PR #339, and `feat/noise-hold-and-audio-tail`), not on `main`, because both touch `link/config.rs` (its slice 1 sets the default hold to 5 000 ms and re-blesses the sim traces) and `hub/mod.rs` (`hub/mod.rs` builds the initial gate params from the first link). Name these two files in the overlap check of AGENTS.md §10.3; merge strictly in stack order. Its tail rules (range 2 to 60 s, cap 3 minutes after quiet, a loud gate never cut, path open until the last loud sample plus max(tail, 2 s)) apply here per link.
- **Slice workflow:** every slice starts with a red acceptance test carrying `spec: <capability>/<scenario-slug>` at the seam named in the example map. The implementer stops after the red test; the planner confirms solid red (AGENTS.md §10). A "guard" item needs no red stop. A slice ends with a commit with the test green; run `just test-affected` and `just code-health --changed` after each. A red simulation step runs one scenario with `gs-sim run <id> --seed N`.
- **Layer rules:**
  - Safety logic lives once in the Rust core: validation, trust, per-link gates, claim, rate limit, pending window, undo precondition and risk classification. Neither platform re-implements them.
  - The remote path ends in one `validate_gate_params`; `on_set_noise_gate` takes a `source` (`Local` | `OwnLink`); no second range check.
  - `ui-contract` models carry the state; UI never imports UniFFI or WASM types. Copy only in `locales/*.json`. Stable `testTag` ids, never copy text. Safety colours only from `SafetyColors` / `--safety-*`.
  - Regenerate API snapshots with `just api-snapshot`; bless vectors and traces and review the diff by hand. Never hand-edit screenshot baselines.
- **Glossary:** add `own gate`, `remote gate change`, `applied`, `risky value`, `default` to `openspec/glossary/audio-monitoring.md` and the verbs to `AcceptanceAudioMonitoring.kt`.

## 0. Gate

- [x] 0.1 Owner confirmed the examples and decided the questions in `example-map.md` (2026-12-13); specs and tasks match.
- [x] 0.3 Check the −30 dBFS warning line against the reference phone's default threshold and a cry at 3 m; adjust the core constant only with the owner. Moved to backlog (owner 2026-12-14): hardware check of −30 dBFS on the reference phone.
- [x] 0.2 `noise-hold-and-audio-tail` branches exist and this change is rebased on them; the round 2 Critical Review is answered (design.md, "Review responses").

## 1. Slice: per-link gates in the hub (core, red first)

Scenarios: `audio-monitoring/sensitive-parent-does-not-wake-the-calm-one`, `link-supervision/two-links-two-gates`, `link-supervision/one-level-two-decisions`, `link-supervision/microphone-path-per-link`, `link-supervision/two-parents-with-different-values-from-the-start`, `link-supervision/a-talk-pauses-every-gate`, `link-supervision/local-change-before-any-own-setting`

- [x] 1.1 Red: a simulation scenario with a baby hub built from two link configurations with different thresholds (the sim world must be able to build a hub with two configs; extend it if not) and two pinned parents; a sound between the thresholds alerts and streams audio to one parent only. The alert times for hold 3 s and 10 s differ (the hold is the time to open).
- [x] 1.2 Green: one `NoiseGate` per link on the shared samples (`hub/gate.rs`, `hub/mod.rs`, initial params per link from `hub/mod.rs` build), `apply_gate` per link, `SetMic{link}` from the link's own gate, `follow_gate_settings` stops copying params; `HubGate::restart` resets every gate; a talk restarts every gate explicitly. The local `SetNoiseGate` keeps fanning to all links (no behaviour change before slice 8). A single link behaves as before: existing sim traces unchanged.
- [x] 1.3 Commit with the tests green.

## 2a. Slice: audio of a link and event numbers per link (core)

Scenarios: `audio-monitoring/audio-end-does-not-depend-on-the-hold-time`, `audio-monitoring/fading-sound-ends-the-higher-gate-first`, `audio-monitoring/tails-are-per-link`, `audio-monitoring/the-cap-is-per-link`, `audio-monitoring/both-gates-open`, `audio-monitoring/different-hold-times`, `audio-monitoring/event-numbers-are-per-link`, `audio-monitoring/a-reopens-after-its-own-quiet`, `link-supervision/link-leaves-the-hub`

- [x] 2a.1 Red: sim scenarios with a fading sound (B's higher threshold goes quiet first), different tails and "A quiet 3 s while B stays loud, A reopens: new alert, not silenced by A's earlier claim".
- [x] 2a.2 Green: the tail from the sibling per link on the link's own gate loudness (the one-sample lag of the mirrored `is_loud` is accepted and noted), the cap and "loud gate never cut" per link, a new event number per link per loud episode, no hub-wide event number. Restate the sibling's property per link: for any sample sequence the gate changes and `noise_alert` messages of a link are identical for every tail of that link.
- [x] 2a.3 Commit with the tests green.

## 2b. Slice: claim replay, `delivered` and the per-link log (core)

Scenarios: `audio-monitoring/acknowledging-ends-the-other-s-open-alert`, `audio-monitoring/a-gate-opens-after-the-acknowledgement`, `audio-monitoring/claim-ended-before-the-gate-opens`, `audio-monitoring/a-new-sound-after-silence-rings`, `audio-monitoring/only-one-parent-s-gate-opened`, `audio-monitoring/missed-events-log-per-link`

- [x] 2b.1 Red: sim scenarios and unit tests: a gate opening at 179 999 ms and 180 000 ms after the claim; the order `noise_alert` then the claim in one step over the ordered DataChannel; a new sound after every gate was quiet rings; the acknowledgement result for a single alerted parent.
- [x] 2b.2 Green: the hub stores the claim and the hub sound span (a marker, never an event number), suppresses the alert of a gate that opens while the claim lives and the span goes on (no `noise_alert`, no log entry; links alerted before the claim keep `NoiseAckedElsewhere`), ends it at the TTL (`lapse_claim`) without telling later joiners, answers `delivered` only if another link has the event open (else a distinct "nobody else alerted" result), and keeps the claim off the claimer's own later episodes. `hub/log.rs`: entries per (event, link) with a link mask, `since(link, …)` filters, gates of released or offline links keep running (hub-owned).
- [x] 2b.3 Commit with the tests green.

## 3. Slice: a valid change applies to the own link (core)

Scenarios: `audio-monitoring/parent-makes-its-own-gate-less-sensitive`, `audio-monitoring/parent-makes-its-own-gate-more-sensitive`, `audio-monitoring/only-the-threshold-is-sent`, `audio-monitoring/the-other-parent-is-unchanged`, `audio-monitoring/web-baby-takes-the-same-change`, `link-supervision/message-shape-and-golden-vectors`, `link-supervision/status-carries-the-hold-time`

- [x] 3.1 Red: unit and sim tests for both-field, threshold-only and hold-only requests; the status of that link only.
- [x] 3.2 Green: optional fields, `noise_hold_ms` in `protocol/device_status.rs`; the single `validate_gate_params`; `on_set_noise_gate` gains `source: Local | OwnLink` (OwnLink marks the link as having its own values); `NoiseGateChanged` with a link id and `source`; golden vectors through core, `ffi` (`remote_types.rs`) and `wasm`.
- [x] 3.3 Commit with the tests green.

## 4. Slice: trust (core)

Scenarios: `link-supervision/untrusted-link-is-ignored-attack`, `link-supervision/mailbox-never-carries-it-attack`, `link-supervision/forgotten-parent-with-an-open-link-attack`, `link-supervision/message-from-a-superseded-attempt-attack`, `link-supervision/per-link-in-a-hub-attack`, `link-supervision/new-attempt-after-a-drop`

- [x] 4.1 Red: tests with unpinned, proof-less, forgotten and superseded links and a sealed envelope from a PSK holder without a pin.
- [x] 4.2 Green: the neutral trust predicate per message and link behind `proof_due`; the envelope decoder rejects the type structurally in core, `ffi` and `wasm`; on an old baby the unknown type is still dropped silently (the parent's 11 s failed state is the only signal).
- [x] 4.3 Guard (not red-first): `link-supervision/parent-message-cannot-change-another-setting-attack` and `audio-monitoring/talk-back-settings-stay-baby-only-attack`.
- [x] 4.4 Verify a web parent holds a pin and gets the control; the core "remote gate allowed" flag drives `audio-monitoring/legacy-unpinned-parent`. Verified: web parent keeps and hands back its pin (`web-controller-pin.test.ts`). The "remote gate allowed" flag and the disabled-button UI move to slice 9 (the parent core already receives `pinned_parent` in `LinkConfig`).
- [x] 4.5 Commit with the tests green.

## 5. Slice: range and parsing (core)

Scenarios: `audio-monitoring/threshold-boundaries`, `audio-monitoring/hold-boundaries`, `audio-monitoring/one-field-out-of-range-rejects-the-whole-request`, `audio-monitoring/empty-request-is-rejected`, `audio-monitoring/value-that-is-not-a-finite-number`, `audio-monitoring/oversized-message`, `link-supervision/subnormal-and-negative-zero`, `audio-monitoring/slider-end-converted-for-the-wire`

- [x] 5.1 Red: boundary tests, negative vectors through all three bindings, an oversized-frame test, a proptest that the link's gate equals the local `SetNoiseGate` result for any message. The later `tail_ms` field adds boundary rows (2 s and 60 s) in its follow-up; the tail is not a risky value.
- [x] 5.2 Green: strict typed parsing, size bound, all-or-nothing validation.
- [x] 5.3 Commit with the tests green.

## 6. Slice: rate limit (core)

Scenarios: `link-supervision/baby-rate-limit-boundaries`, `link-supervision/legal-request-survives-jitter`, `link-supervision/parent-core-refuses-a-request-that-comes-too-soon`, `link-supervision/each-parent-link-has-its-own-limit`, `link-supervision/reconnecting-does-not-reset-the-limit`, `link-supervision/an-unproven-link-does-not-consume-the-limit`

- [x] 6.1 Red: fake-clock tests at 749, 750 and 1 000 ms, the 800 ms jitter case, a new attempt within 750 ms and a proof-due link sending first.
- [x] 6.2 Green: 750 ms per link across attempts on the baby (a dropped message starts no timer; the check runs after the trust predicate), 1 000 ms on the parent.
- [x] 6.3 Commit with the tests green.

## 7. Slice: pending, applied, failed and the no-op flush (core)

Scenarios: `audio-monitoring/confirmed-by-the-status`, `audio-monitoring/same-values-are-confirmed`, `audio-monitoring/not-confirmed-failure`, `audio-monitoring/link-drops-during-a-change-failure`, `audio-monitoring/status-lost-after-a-successful-change`, `audio-monitoring/a-newer-request-replaces-a-pending-one`, `audio-monitoring/older-baby-unit-without-a-hold-time`, `audio-monitoring/slider-value-round-trip`

- [x] 7.1 Red: sim scenarios with a link drop and a lost status; unit tests of the 11 s window (10 999 and 11 000 ms) and of the no-op request (an equal status is still sent).
- [x] 7.2 Green: parent input `RequestNoiseGate` in `link/input.rs`, the pending state; the baby answers an accepted request by clearing `last_sent_status` and flushing (the `answers_request` mechanism), no resend or queue; expose through `ffi` and `wasm`; update the snapshots.
- [x] 7.3 Commit with the tests green.

## 8. Slice: default, reset, other parent's relation, risk (core)

Scenarios: `audio-monitoring/baby-default-reaches-parents-without-their-own-setting`, `audio-monitoring/newly-paired-parent-gets-the-default`, `audio-monitoring/reset-all-parents`, `audio-monitoring/other-parent-is-less-sensitive`, `audio-monitoring/single-parent-shows-no-relation`, `audio-monitoring/older-parent-app`, `audio-monitoring/least-sensitive-value-is-allowed-with-a-warning`

- [x] 8.1 Red: tests of the default, the reset, the relation and `is_risky_gate` at −30 dBFS and 10 s.
- [x] 8.2 Green: the hub fans a `Local` change only to links without own values; `ResetAllParents` baby input clears the own-values flags; the hub computes the relation from the two links' params and pushes it with `on_set_other_parent`, refreshed on every change of either gate; `is_risky_gate` through both bindings.
- [x] 8.3 Commit with the tests green.

## 9. Slice: no alert and undo (core)

Scenarios: `audio-monitoring/legacy-unpinned-parent`, `audio-monitoring/change-in-a-quiet-room-fires-no-alert-failure-guard`, `audio-monitoring/change-during-an-active-alert`, `audio-monitoring/longer-hold-during-a-loud-gate`, `audio-monitoring/change-during-listen`, `audio-monitoring/change-during-a-talk`, `audio-monitoring/undo-after-a-change`, `audio-monitoring/undo-after-the-baby-was-reset`, `audio-monitoring/undo-is-one-step`, `audio-monitoring/undo-expires`, `audio-monitoring/undo-does-not-survive-leaving`

- [x] 9.1 Red/guard: the property "gate changes and `noise_alert` messages are identical for a local and a remote change"; undo precondition and expiry tests.
- [x] 9.2 Green: the undo input with its precondition in the parent core.
- [x] 9.3 Commit with the tests green.

## 10. Slice: Android baby (default, reset, lines, chips, persistence)

Scenarios: `audio-monitoring/line-after-a-parent-s-change`, `audio-monitoring/values-survive-a-restart`, `audio-monitoring/touching-the-controls-ends-the-lines`, `audio-monitoring/own-setting-chip-stays-after-a-touch`, `audio-monitoring/chip-ends-with-the-reset`, `audio-monitoring/store-write-lost`, `audio-monitoring/a-hold-value-without-a-choice`, `audio-monitoring/forgetting-a-parent-deletes-its-values`

- [x] 10.1 Red: Kotlin DSL over `TestPhones`: a line and an "Own setting" chip per parent after a remote change; a restart keeps values per pairing; touching the slider ends the lines but not the chips; "Reset all parents"; the debounced and lost store write; forgetting a parent deletes its stored values.
- [x] 10.2 Green: `BabyMonitorState` per-parent lines and chips, `platform` handling of `NoiseGateChanged{link,source}` and the debounced per-pairing store write (also deleted on forget), the reset action, the slider label "Default for new and unchanged parents", testTags. (Attribution goes through the run slot and a restart restores through the core input `RestoreOwnGate`, not a link id on the event. The parent control of slice 11 calls `AppController.requestNoiseGate(threshold, holdMs)`, already wired.)
- [x] 10.3 Commit with the test green.

## 11. Slice: Android parent control

Scenarios: `audio-monitoring/hold-warning`, `audio-monitoring/the-chip-stays-while-the-value-is-risky`, `audio-monitoring/no-warning-at-the-sensitive-end`, `audio-monitoring/warning-colours-do-not-follow-night-mode`, `audio-monitoring/own-setting-statement`, `device-setup/control-on-the-monitoring-screen`, `device-setup/not-while-disconnected`, `device-setup/parent-settings-list-has-no-sensitivity-row`

- [x] 11.1 Red: Kotlin DSL: the "Sensitivity" button for this device, apply, pending, applied, failed, the warning chip (still shown after a parent app restart with a risky stored status), the own-setting statement and the other parent's relation, Undo, and the "nobody else was alerted" result in the Going-to-the-baby UI; no sensitivity row in the parent Settings list; no button while disconnected; a disabled button with a reason for a legacy parent.
- [x] 11.2 Green: `ParentMonitorState` fields from the core model, `AppController` method, the Compose control with testTags `parent_sensitivity_*`, `SafetyColors` for the chip.
- [x] 11.3 Commit with the test green.

## 12. Slice: web parent, web baby, locales, docs

Scenarios: `device-setup/web-parent-has-the-same-control`, `audio-monitoring/web-parent-on-an-android-baby`, `audio-monitoring/web-baby-keeps-nothing-after-closing`

- [x] 12.1 Docs first: update `docs/concept/threat-model.md` in the same PR: section 1 asset "Alarm availability" (a parent can lower its own sensitivity), 3.6 (a stolen parent phone can blind its own link), 3.8, 3.9 (web baby memory-only), 4, 5, 6, the security-review-alpha row, and the new residual risk: the calm parent is protected only by its own setting, with the mitigations (persistent chips, "nobody else was alerted", the own-setting statement).
- [x] 12.2 Update `AGENTS.md` §7 (guard text: the parent message sets only the listed gate fields of its own link) and §9 (a row for per-parent sensitivity; talk-back stays baby-only) and `docs/backlog.md`; record the deliberate exception to `parent-manager` (a parent without the manager permission may change its own gate, if the owner confirms).
- [x] 12.3 Red: Vitest for `parent-model.ts` and `baby-model.ts`, a component test for `ParentMonitorScreen.svelte`, storage tests (`web-controller.test.ts`, e2e 21) with a remote change: nothing stored, also not in the remember-this-browser record. Green: `contract/models.ts`, the stores, the Svelte control with the same testTags and `--safety-*` colours.
- [x] 12.4 Locales: red on the literal lint or `just gen` for missing keys (button, labels, "Sensitivity set", failed, the relation lines, the own-setting statement, "nobody else was alerted", "too soon", the warnings, Undo, "Reset all parents", the baby line, "Own setting", the default label, the disabled reason); green: add keys to `locales/en.json` (failed, warnings, statement, "Own setting" and "nobody else was alerted" tagged `critical`), generate the other 19 locales with `machineTranslated`, run `just gen`.
- [x] 12.5 One remote change in a sim scenario so the log-canary test covers it. (Covered by the existing `two-parents-own-gate-request` scenario, which runs the canary.)
- [x] 12.6 Commit with the checks green.

## 13. Close

- [x] 13.1 `just mutants` once (background); zero survivors in changed core code unless listed with a proof. (22 mutants: 4 survived, `GateWarning::key` x2 in core and `gate_warning` x2 in wasm, all killed by new tests; PIT for `:platform` was stopped after 50 minutes of minion timeouts, no report.)
- [x] 13.2 `just spec-check`, the `059-design-atdd` alignment review, `just lint`, `just test`. (All green; review findings F-1 and F-2 are traceability notes only.)
- [x] 13.3 `refactor-scout` in diff mode against `origin/main` (AGENTS.md §10), then the PR; archive the change.
