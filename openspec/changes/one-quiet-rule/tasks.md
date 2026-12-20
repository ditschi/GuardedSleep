# Tasks

These are briefs for the `implementer` sub-agent. **Blocked** until section 0 is done.

- **Slice workflow:** every slice starts with a red acceptance test carrying `spec: <capability>/<scenario-slug>` at the seam named in the example map. The implementer stops after the red test; the planner confirms solid red (AGENTS.md §10). A slice ends with a commit with the test green; run `just test-affected` and `just code-health --changed` after each. A red simulation step runs one scenario with `gs-sim run <id> --seed N`.
- **Layer rules:**
  - Safety logic lives once in the Rust core: Quiet and its two endings, the gentle start, the Listen timer, the child state lease and its questions, the loud-child rule and the connection alarm rule. No platform timer decides any of them; `LISTEN_MAX_MS` in `Policy.kt` goes.
  - The core keeps its `pause` identifiers (design D1); only copy, contract models and specs say Quiet.
  - The four child-state messages are parsed strictly, size-bounded and rate limited, and accepted only over a trusted, pinned link. No device name, pairing id or room id is on the wire or in a log; names come from the receiver's own saved pairings.
  - `ui-contract` models carry the state; UI never imports UniFFI or WASM types. Copy only in `locales/*.json`. Stable `testTag` ids. Never hand-edit screenshot baselines.
  - Regenerate API snapshots with `just api-snapshot`; bless vectors and traces and review the diff by hand.
- **Unchanged scenarios:** a MODIFIED requirement keeps its old scenario titles, so the existing markers stay valid. A slice lists only the scenarios whose behaviour it changes or adds; a carried-over scenario needs a test change only where its text changed.
- **Boundaries for mutation testing:** Quiet end at 599.9 s and 600.0 s; "+10 min" at 20 and 21 minutes remaining (cap 30); breakthrough at 59.9 s and 60.0 s of loud time and at a span of 120.0 s and 120.1 s; gentle start end at 600.0 s; gentle sound at 19.9 s and 20.0 s loud in 60 s; Listen end at 59.9 s and 60.0 s; talk hold at 499 ms and 500 ms; staying hold at 999 ms and 1 000 ms; questions at 15 and 30 minutes, the vibration repeat at 1 minute and the end at 2 minutes; holder lost at 59.9 s and 60.0 s; delivery timeout at 4.9 s and 5.0 s; loud-child question at 119.9 s and 120.0 s of the noise event, every 30 s, end at 5 minutes, cover of 15 minutes, 3 minutes of quiet.
- **Glossary:** the terms are in `openspec/glossary/parent-alerts.md`; add the verbs to `AcceptanceParentAlerts.kt` in the slice that first uses them and remove `pauses`, `seesPauseFor`, `seesUndoFor` and `seesNoPause` with their glossary rows in slice 7.

## 0. Gate

- [x] 0.1 Owner confirmed the examples and answered the open questions in `example-map.md` (2026-12-19); specs and tasks match.
- [ ] 0.2 Overlap check (AGENTS.md §10.3): no open PR touches `link/noise_event.rs`, `link/state.rs`, `hub/claim.rs`, `protocol/data/mod.rs`, `UiContract.kt` or `parent-model.ts`; the branch is rebased on `main`. `monitor-over-lock-screen` has the requirement "Pause and talk work without an unlock": whichever change archives second renames Pause to Quiet there.
- [ ] 0.3 Critical Review (mandatory, AGENTS.md §6: the change alters core safety rules); answered in `design.md` ("Review answers").
- [x] 0.4 `docs/backlog.md` "In progress" names this change.

## 1. Slice: Quiet with two endings (core)

Scenarios: `parent-alerts/quiet-during-a-running-alert`, `parent-alerts/quiet-with-no-alert-running`, `parent-alerts/extending-quiet-is-capped-at-30-minutes-remaining`, `parent-alerts/a-tap-on-the-quiet-chip-ends-quiet`, `parent-alerts/quiet-ends-at-its-time-in-a-quiet-room`, `parent-alerts/sustained-crying-breaks-through-quiet`, `parent-alerts/quiet-outlasts-a-short-noise-and-3-minutes-of-quiet`, `parent-alerts/a-weak-connection-does-not-end-quiet-failure`, `parent-alerts/the-other-parent-device-is-unchanged-by-quiet`, `parent-alerts/both-parents-tap-quiet`

- [ ] 1.1 Red: sim scenarios for Quiet started in an alert and without one, "+10 min" at 25 minutes remaining (end stays 30 minutes away), the chip tap, the end at its time, the breakthrough at 60 s loud in 120 s, a short noise followed by 3 minutes of quiet, a link loss during Quiet, and two parents who both tap Quiet (each breaks through by its own count).
- [ ] 1.2 Green: one Quiet input with the default length and "+10 min" (`link/noise_event.rs`, `link/state.rs`, `link/constants.rs`); remove Undo (`PAUSE_UNDO_MS`) and the rule that link loss ends the pause; the end by time emits the event the gentle start hangs on; the breakthrough emits its own event with the reason. Rewrite the six pause scenarios in `crates/guardedsleep-sim/scenarios/`; bless vectors and traces.
- [ ] 1.3 Commit with the tests green.

## 2. Slice: gentle start (core)

Scenarios: `parent-alerts/gentle-start-after-quiet-ended-at-its-time`, `parent-alerts/normal-alert-after-the-gentle-time`, `parent-alerts/short-noise-in-the-gentle-time-failure`

- [ ] 2.1 Red: sim scenarios: Quiet ends at 03:12, a cry at 03:15 gives screen and vibration and the sound at 30 % after 20 s loud in 60 s; a cry at 03:23 alerts normally; a noise of 5 s in the gentle time gives no sound.
- [ ] 2.2 Green: the gentle time is the fixed `SOFT_WINDOW_MS`; remove `SOFT_WINDOW_CHOICES_MS`, the setting in the core config and both façades (`just api-snapshot`); no gentle start after a chip tap or a breakthrough.
- [ ] 2.3 Commit with the tests green.

## 3. Slice: Listen in the core and after a talk

Scenarios: `audio-monitoring/forgotten-open-microphone`, `audio-monitoring/one-tap-at-3-am`, `audio-monitoring/extending-listen`, `audio-monitoring/listen-does-not-hide-the-connection-alarm-failure`, `parent-alerts/noise-during-listen-alerts-at-once`, `parent-alerts/media-connection-fails-during-listen-failure`, `talk-back/hold-12-s-during-an-alert`, `talk-back/hold-5-s-without-an-alert`, `talk-back/refused-talk-starts-no-listen-failure`, `talk-back/alert-is-silent-only-while-the-talk-is-held`, `talk-back/alert-audio-after-a-talk-failure`, `talk-back/reaction-after-the-talk`

- [ ] 3.1 Red: sim scenarios: Listen ends silently at 60 s; "+1 min" three times; noise during Listen gives screen and vibration at once and skips the tone; the connection alarm during Listen; a talk of 12 s in an alert is silent only while held and a 60 s Listen follows the release; a refused talk starts nothing.
- [ ] 3.2 Green: `LISTEN_MS` and the Listen inputs (start, "+1 min", Stop) in the core; Listen sets no acknowledge; `link/talk_flow.rs` starts the same Listen at the release and the after-talk state goes. Rewrite `talk-noise-pause-quiet` and `talk-claim-during-the-after-listen`.
- [ ] 3.3 Commit with the tests green.

## 4. Slice: "With the child" (hub lease and messages)

Scenarios: `parent-alerts/the-other-parent-goes-to-the-child`, `parent-alerts/with-the-child-while-no-alert-runs`, `parent-alerts/the-state-suspends-the-other-parent-s-quiet`, `parent-alerts/still-with-the-child-is-confirmed`, `parent-alerts/no-answer-ends-with-the-child`, `parent-alerts/no-longer-with-the-child-ends-the-state`, `parent-alerts/the-other-parent-device-is-not-reached-failure`, `parent-alerts/the-device-with-the-child-is-lost-failure`, `parent-alerts/other-parent-claimed`, `parent-alerts/full-alarm-rings-the-silenced-parent`, `link-supervision/holder-s-connection-lost-during-a-visit-failure`, `link-supervision/active-ending`, `link-supervision/message-does-not-reach-the-other-device-failure`, `link-supervision/only-one-parent-device-connected`

- [ ] 4.1 Red: sim scenarios with two parents: Anna goes to the child in an alert (question after 15 minutes) and without one (30 minutes); Ben's device is silent for noise and shows the state; Ben's Quiet no longer breaks through; a confirmed question; no answer (vibration, again after 1 minute, end after 2 minutes with a gentle start); "No longer with the child"; Ben's device not reached within 5 s; Anna's link lost for 60 s. Negative vectors for the four messages (unknown reason, oversize, wrong types, untrusted link).
- [ ] 4.2 Green: `hub/claim.rs` becomes `hub/child_state.rs` with one lease, `CHILD_STATE_LOST_MS` and the delivery timeout; messages `child_state`, `child_state_result`, `child_state_other`, `child_state_seen` replace the four claim messages in `protocol/data`; the parent core keeps the questions and their timers. Façades, `just api-snapshot`, vectors through every binding. Rewrite the nine `multi-parent-claim-*` scenarios.
- [ ] 4.3 Commit with the tests green.

## 5. Slice: "Staying with the child" and the loud-child rule (core)

Scenarios: `parent-alerts/staying-without-a-running-state`, `parent-alerts/staying-as-the-third-answer`, `parent-alerts/staying-with-one-parent-device`, `parent-alerts/no-longer-with-the-child-ends-staying`, `parent-alerts/alerts-on-ends-the-silence-on-one-device`, `parent-alerts/the-8-hour-question`, `parent-alerts/the-staying-device-dies-failure`, `parent-alerts/monitoring-stopped-while-staying-failure`, `parent-alerts/the-staying-device-asks-during-long-noise`, `parent-alerts/no-answer-alerts-the-other-parent`, `parent-alerts/a-tap-covers-15-minutes`, `parent-alerts/quiet-ends-the-cover-early`, `parent-alerts/confirmations-have-no-upper-limit`, `parent-alerts/short-crying-wakes-nobody-failure`, `parent-alerts/a-noise-event-under-2-minutes-asks-nothing-failure`, `link-supervision/holder-s-connection-lost-while-staying-failure`, `link-supervision/stopping-the-monitoring-while-staying-failure`

- [ ] 5.1 Red: sim scenarios: staying started alone and as the third answer; one parent device only; "Alerts on" on Ben's device; the question after 8 h; the staying device lost for 60 s; monitoring stopped while staying; a noise event of 2 minutes asks every 30 s, 5 minutes without a tap alert Ben, a tap covers 15 minutes, 3 minutes of quiet end the cover; crying of 90 s asks nothing.
- [ ] 5.2 Green: the staying kind of the lease, its 8 h question, the local "Alerts on" with the id memory, and the loud-child rule on the holder's own link event (`unconfirmed` end, no gentle start after it).
- [ ] 5.3 Commit with the tests green.

## 6. Slice: connection alarm on the device with the child (core)

Scenarios: `parent-alerts/connection-lost-while-with-the-child-failure`, `parent-alerts/connection-lost-on-the-silenced-device-failure`

- [ ] 6.1 Red: sim scenarios: the holder's connection alarm at levels 2 and 3 gives vibration and the screen and no tone; the silenced device's connection alarm rings as today.
- [ ] 6.2 Green: `link/escalation.rs` emits the toneless effect while this device holds a child state.
- [ ] 6.3 Commit with the tests green.

## 7. Slice: Android

Scenarios: `parent-alerts/staying-from-the-state-card`, `parent-alerts/a-short-tap-does-not-start-staying`, `parent-alerts/tap-starts-quiet-for-10-minutes`, `parent-alerts/tap-during-quiet`, `parent-alerts/tap-on-the-lock-screen-starts-nothing`, `parent-alerts/tap-without-a-parent-session-starts-nothing`, `parent-alerts/tile-during-a-pause`, `parent-alerts/four-notices-at-once`, `parent-alerts/pause-from-the-watch-failure`, `talk-back/locked-phone-keeps-listening`

- [ ] 7.1 Red: acceptance tests with the new verbs (`startsQuiet`, `extendsQuiet`, `endsQuiet`, `goesToTheChild`, `staysWithTheChild`, `confirmsStillWithTheChild`, `leavesTheChild`, `turnsAlertsOn` and the observations of the glossary): the Quiet chip and banner, the state card with the hold of 1 s, the question, the other parent's line with "Alerts on", the tile, the notification actions.
- [ ] 7.2 Green: `ui-contract` models for Quiet, gentle start, Listen and the child state; `platform` maps the core events, drops `LISTEN_MAX_MS`, the soft-alert setting and the Undo; `app` screens (`PauseBanner.kt`, `MonitorWidgets.kt`, `DockWidgets.kt`, `AlertScreens.kt`, `TalkTile.kt`, `SoftAlertSetting.kt` removed), `AlertActionReceiver.kt`, `PauseTileService.kt`. Rewrite `QuickTileAcceptanceTest`, `PauseJourneyTest`, `LockScreenActionsAcceptanceTest` and the Maestro flows that tap the pause; remove the old verbs and glossary rows. Record Roborazzi baselines in the build image.
- [ ] 7.3 Commit with the tests green.

## 8. Slice: web

Scenarios: the scenarios of slices 1 to 6 that the web parent shows, proven by Vitest on `parent-model.ts` and one Playwright journey (Quiet, Listen, "I'm going to the child", the question).

- [ ] 8.1 Red: Vitest for the model states and a Playwright spec by stable ids.
- [ ] 8.2 Green: `parent-model.ts`, `alert-sink.ts` and the monitor components; the hold of 1 s works with pointer and keyboard.
- [ ] 8.3 Commit with the tests green.

## 9. Slice: copy and documents

- [ ] 9.1 Copy keys for every string of the example map in `locales/en.json` and the 19 other locales (`machineTranslated`); alert, connection and child-state lines are `critical`; remove the keys of Undo, the soft-alert setting and the claim. `just gen`.
- [ ] 9.2 Update `docs/concept/` and `docs/technical/` where they describe the pause, the claim or Listen; reword the `noise_acked_elsewhere` idea in `docs/backlog.md`; AGENTS.md needs no change unless a guardrail moved.
- [ ] 9.3 Commit.

## 10. Close

- [ ] 10.1 `just mutants` on the changed Rust with zero survivors (boundaries listed above).
- [ ] 10.2 `just spec-check`, `just lint`, `openspec validate --all --strict`, `just test-affected` once after the last edit; the emulator gate, because the alert behaviour on Android changed.
- [ ] 10.3 Archive with `/openspec-archive-change`; update `docs/backlog.md`.
