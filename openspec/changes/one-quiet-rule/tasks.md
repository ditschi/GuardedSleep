# Tasks

These are briefs for the `implementer` sub-agent. **Blocked** until section 0 is done.

- **Slice workflow:** every slice starts with a red acceptance test carrying `spec: <capability>/<scenario-slug>` at the seam named in the example map. The implementer stops after the red test; the planner confirms solid red (AGENTS.md §10). A slice ends with a commit with the test green; run `just test-affected` and `just code-health --changed` after each. A red simulation step runs one scenario with `gs-sim run <id> --seed N`.
- **Layer rules:**
  - Safety logic lives once in the Rust core: Quiet and its two endings, the gentle start, the Listen timer, the child state lease and its questions, the loud-child rule and the connection alarm rule. No platform timer decides any of them; `LISTEN_MAX_MS` in `Policy.kt` goes.
  - The core keeps its `pause` identifiers (design D1); only copy, contract models and specs say Quiet.
  - The four child-state messages are parsed strictly (512 bytes, 1 per second per link) and accepted only over a trusted, pinned link; `child_state` only from a parent and without a name field, the rest only from the hub. The hub adds the stored, cleaned parent-supplied device name (`name` in `child_state_other`, `other_name` in `child_state_result`, at most 64 characters); a device keeps it in memory only, never in a log or on a lock screen (private notification visibility). No pairing id, room id, `id`, lease or mode is in a log.
  - `ui-contract` models carry the state; UI never imports UniFFI or WASM types. Copy only in `locales/*.json`. Stable `testTag` ids. Never hand-edit screenshot baselines.
  - Regenerate API snapshots with `just api-snapshot`; bless vectors and traces and review the diff by hand.
- **Unchanged scenarios:** a MODIFIED requirement keeps its old scenario titles, so the existing markers stay valid. A slice lists only the scenarios whose behaviour it changes or adds; a carried-over scenario needs a test change only where its text changed.
- **Boundaries for mutation testing:** Quiet end at 599.9 s and 600.0 s; "+10 min" at 20 and 21 minutes remaining (cap 30); breakthrough at 59.9 s and 60.0 s of loud time and at a span of 120.0 s and 120.1 s; gentle start end at 600.0 s; gentle sound at 19.9 s and 20.0 s loud in 60 s; running noise at 13 s and 14 s old; Listen end at 59.9 s and 60.0 s; talk hold at 499 ms and 500 ms; staying hold at 999 ms and 1 000 ms; arm window at 4.9 s and 5.0 s; questions at 15 and 30 minutes, the vibration repeat at 1 minute and the end at 2 minutes; refresh every 20 s, stale end at 89.9 s and 90.0 s, link down at 59.9 s and 60.0 s; ceilings at 32 min and 8 h 2 min; delivery timeout at 4.9 s and 5.0 s; message size 512 and 513 bytes, 1 per second; name 64 and 65 characters; loud-child question at 119.9 s and 120.0 s of the noise event, every 30 s, end at 5 minutes, cover of 15 minutes, 3 minutes of quiet.
- **Glossary:** the terms are in `openspec/glossary/parent-alerts.md`; add the verbs to `AcceptanceParentAlerts.kt` in the slice that first uses them and remove `pauses`, `seesPauseFor`, `seesUndoFor` and `seesNoPause` with their glossary rows in slice 6.

## 0. Gate

- [x] 0.1 Owner confirmed the examples and answered the open questions in `example-map.md` (2026-12-19); specs and tasks match.
- [x] 0.2 Overlap check (AGENTS.md §10.3): no open PR touches `link/noise_event.rs`, `link/state.rs`, `hub/claim.rs`, `protocol/data/mod.rs`, `UiContract.kt` or `parent-model.ts`; the branch is rebased on `main`. `monitor-over-lock-screen` has the requirement "Pause and talk work without an unlock": whichever change archives second renames Pause to Quiet there. Checked 2026-12-20: the one open PR, #369, touches `UiContract.kt`, locales and screenshots but none of the core files; it is not stacked, conflicts are resolved row by row.
- [x] 0.3 Critical Review (mandatory, AGENTS.md §6: the change alters core safety rules); answered in `design.md` ("Review answers"), 2026-12-20.
- [x] 0.4 `docs/backlog.md` "In progress" names this change.

## 1. Slice: Quiet with two endings and the fixed gentle start

Mergeable on its own, before slice 3. Core, then the Android and web Quiet UI and the removal of the stored settings keys.

Scenarios: `parent-alerts/quiet-during-a-running-alert`, `parent-alerts/quiet-with-no-alert-running`, `parent-alerts/extending-quiet-is-capped-at-30-minutes-remaining`, `parent-alerts/a-tap-on-the-quiet-chip-ends-quiet`, `parent-alerts/quiet-ends-at-its-time-in-a-quiet-room`, `parent-alerts/sustained-crying-breaks-through-quiet`, `parent-alerts/quiet-outlasts-a-short-noise-and-3-minutes-of-quiet`, `parent-alerts/a-weak-connection-does-not-end-quiet-failure`, `parent-alerts/link-loss-ends-the-pause-failure`, `parent-alerts/quiet-survives-a-restart`, `parent-alerts/expired-quiet-after-a-restart-failure`, `parent-alerts/wall-clock-changes-during-quiet`, `parent-alerts/a-restored-quiet-end-far-in-the-future-is-capped`, `parent-alerts/an-extreme-value-does-not-overflow-quiet`, `parent-alerts/quiet-ends-while-noise-continues`, `parent-alerts/noise-stopped-14-s-before-quiet-ends`, `parent-alerts/gentle-start-after-quiet-ended-at-its-time`, `parent-alerts/normal-alert-after-the-gentle-time`, `parent-alerts/short-noise-in-the-gentle-time-failure`, `parent-alerts/bursts-count-together`, `parent-alerts/delays-never-add-up`, `parent-alerts/gentle-time-survives-a-restart`, `parent-alerts/the-other-parent-device-is-unchanged-by-quiet`, `parent-alerts/both-parents-tap-quiet`, `parent-alerts/tap-starts-quiet-for-10-minutes`, `parent-alerts/tap-during-quiet`, `parent-alerts/tap-on-the-lock-screen-starts-nothing`, `parent-alerts/tap-without-a-parent-session-starts-nothing`, `parent-alerts/tile-during-a-pause`, `parent-alerts/pause-from-the-watch-failure`

- [x] 1.1 Red: sim scenarios for Quiet started in an alert and without one, "+10 min" at 25 minutes remaining, the chip tap, the end at its time, the breakthrough at 60 s loud in 120 s (a full alert, no gentle start), a short noise followed by 3 minutes of quiet, a link loss during Quiet, two parents who both tap Quiet, a restart with the stored end, an expired end, a clock change, the 30 min cap and the overflow guard; Quiet ending while a noise event of 13 s age runs gives a gentle alert at once, 14 s gives none; gentle start after a time end, normal alert after 10 min, bursts and delays; Android and web acceptance tests for the Quiet chip, banner, tile and notification action.
- [x] 1.2 Green: one Quiet input with the default length and "+10 min" (`link/noise_event.rs`, `link/state.rs`, `link/constants.rs`); remove Undo (`PAUSE_UNDO_MS`), the quiet ending and the link-loss ending; the time end emits no vibration effect and opens the fixed gentle start (`SOFT_WINDOW_MS`, no 2 s tone step); remove `SOFT_WINDOW_CHOICES_MS` and `SetSoftAlert` in the core and both façades (`just api-snapshot`); the end by time or breakthrough restarts a running noise event (`restart_paused_noise_event`). `ui-contract`, `platform` and web models and screens for Quiet; delete the stored soft-window length and `pauseNoiseSeen` keys; remove `SoftAlertSetting.kt`, `PauseBanner.kt` as needed; rewrite the pause sim scenarios, `QuickTileAcceptanceTest`, `PauseJourneyTest`, `LockScreenActionsAcceptanceTest` and the Maestro flows that tap the pause; bless vectors and traces. Record Roborazzi baselines in the build image only.
- [x] 1.3 Commit with the tests green.

## 2. Slice: Listen as a core timer and after a talk

Mergeable on its own, before slice 3.

Scenarios: `audio-monitoring/forgotten-open-microphone`, `parent-alerts/noise-during-listen-alerts-at-once`, `parent-alerts/media-connection-fails-during-listen-failure`, `parent-alerts/no-vibration-while-talking-or-listening`, `parent-alerts/parent-talks-to-the-crying-child`, `talk-back/hold-12-s-during-an-alert`, `talk-back/hold-5-s-without-an-alert`, `talk-back/refused-talk-starts-no-listen-failure`, `talk-back/locked-phone-keeps-listening`, `talk-back/parent-was-listening`, `talk-back/release-near-the-end-of-a-listen`, `talk-back/release-far-from-the-end-of-a-listen`, `parent-alerts/listen-counts-as-a-reaction`

- [x] 2.1 Red: sim scenarios: Listen ends silently at 60 s and the core sends listen-off; "+1 min"; a resume after a reconnect uses the remaining time; noise during Listen gives screen and vibration at once and skips the tone (new core behaviour); Listen counts as a reaction for the missed-alert notification and the output `reacted` flag but sets no acknowledge; a talk of 12 s in an alert is silent only while held and the alert goes on after the release; a refused talk starts nothing; a release while a Listen runs ends it at the later of its current end and the release plus 60 s (20 s left becomes 60 s after the release; 4 min left stays).
- [x] 2.2 Green: `LISTEN_MS` and the Listen inputs (start, "+1 min", Stop) in the core; remove `LISTEN_MAX_MS` in `Policy.kt` and `LISTEN_RESUME_MS`; `link/talk_flow.rs` starts the same Listen at the release and the after-talk state, tile and end vibration go; Android and web follow. Rewrite `talk-noise-pause-quiet` and `talk-claim-during-the-after-listen`.
- [x] 2.3 Commit with the tests green.

## 3. Slice: child-state messages and the hub lease (no UI)

Needs slices 1 and 2 merged.

Scenarios: `link-supervision/holder-s-connection-lost-during-a-visit-failure`, `link-supervision/holder-s-connection-lost-while-staying-failure`, `link-supervision/active-ending`, `link-supervision/stopping-the-monitoring-while-staying-failure`, `link-supervision/refreshes-stop-while-the-link-stays-up-failure`, `link-supervision/the-hub-restarts-failure`, `link-supervision/a-second-start-is-refused-failure`, `link-supervision/no-confirmation-for-32-minutes-failure`, `link-supervision/no-confirmation-for-8-hours-and-2-minutes-failure`, `link-supervision/a-parent-sends-a-hub-only-reason-failure`, `link-supervision/an-oversize-or-too-frequent-message-is-dropped-failure`, `link-supervision/message-does-not-reach-the-other-device-failure`, `link-supervision/only-one-parent-device-connected`, `link-supervision/relayed-refreshes-stop-failure`, `link-supervision/a-parent-joins-during-a-state`, `link-supervision/the-hub-adds-the-holder-s-name`, `link-supervision/the-hub-answers-with-the-other-parent-s-name`, `link-supervision/an-empty-name-falls-back`, `link-supervision/a-long-name-is-cut`, `link-supervision/a-parent-sends-a-name-failure`, `link-supervision/a-late-answer-is-not-delivered-failure`, `link-supervision/an-old-noise-acknowledgment-is-ignored-failure`, `link-supervision/an-app-restart-restores-no-child-state-failure`, `audio-monitoring/event-numbers-are-per-link`, `audio-monitoring/missed-events-log-per-link`, `audio-monitoring/re-report-during-an-outage-is-a-missed-sound`, `audio-monitoring/sustained-cry-after-an-alert-gives-a-re-report-and-then-a-full-alarm`, `audio-monitoring/dense-sound-after-an-alert-upgrades-as-today`, `audio-monitoring/a-cry-of-minutes-inside-the-event-window-always-reaches-a-full-alarm-failure-guard`

- [x] 3.1 Red: hub and relay tests plus sim scenarios: lease refresh every 20 s, the 90 s stale end, link down 60 s, explicit "none" on every link open, a restart with no state, `held` for a second start, the 32 min and 8 h 2 min ceilings, `child_state_seen` missing after 5 s sends an end and "not reached"; negative vectors (hub-only reason from a parent, a `name` field in `child_state`, oversize, more than 1 per second, `child_state` from an unpinned link, an old `noise_ack`); the log canary over the new messages.
- [x] 3.2 Green: `hub/claim.rs` becomes `hub/child_state.rs` with one lease keyed by `LinkId`; messages `child_state`, `child_state_result` (with `held` and `ask`), `child_state_other`, `child_state_seen` replace the four claim messages in `protocol/data`; `hub/grace.rs` and `hub/log.rs` follow; event numbers per link in the gate (claim correlation removed). Façades, `just api-snapshot`, vectors through every binding. Rewrite the nine `multi-parent-claim-*` scenarios.
- [x] 3.3 Commit with the tests green.

## 4. Slice: parent core, "With the child" (visit)

Scenarios: `parent-alerts/the-other-parent-goes-to-the-child`, `parent-alerts/with-the-child-while-no-alert-runs`, `parent-alerts/the-state-suspends-the-other-parent-s-quiet`, `parent-alerts/still-with-the-child-is-confirmed`, `parent-alerts/no-answer-ends-with-the-child`, `parent-alerts/no-longer-with-the-child-ends-the-state`, `parent-alerts/the-other-parent-device-is-not-reached-failure`, `parent-alerts/the-device-with-the-child-is-lost-failure`, `parent-alerts/alerts-on-ends-the-silence-on-one-device`, `parent-alerts/alerts-on-during-a-visit`, `parent-alerts/no-gentle-start-after-a-child-state`, `parent-alerts/a-child-state-ends-the-own-quiet`, `parent-alerts/other-parent-claimed`, `parent-alerts/silenced-parent-stays-calm`, `parent-alerts/full-alarm-does-not-ring-the-silenced-parent`, `parent-alerts/quiet-parent-gets-nothing-and-no-breakthrough`, `parent-alerts/connection-lost-while-with-the-child-failure`, `parent-alerts/the-holder-s-own-connection-stays-lost-failure`, `parent-alerts/connection-lost-on-the-silenced-device-failure`

- [x] 4.1 Red: sim scenarios with two parents (Ben's line shows Anna's name from the hub, and the fallback when it is empty): Anna goes to the child in an alert (question after 15 minutes) and without one (30); Ben's core holds `PeerChildState` and is silent for every event, re-report and full alarm; Ben's Quiet counter is frozen and starts fresh; a confirmed question; no answer (vibration, again after 1 minute, end after 2 minutes, no gentle start); "No longer with the child"; "not reached" within 5 s; Anna's link lost 60 s ends her own state and the connection alarm is the normal one with tone; the state ends with `lost`, `stopped`, `unconfirmed` and the alert is normal; a running noise event alerts at once and normally at an end, and no gentle start follows a child state, whatever its reason; "Alerts on", also for a visit. Starting a state ends the device's own Quiet.
- [x] 4.2 Green: the child-state module in the parent core (questions and their timers, the core input `PeerChildState` with an explicit `None` and `End`, the UI event `OtherChildState`, `mute_under_claim` gone); `link/escalation.rs` emits the toneless effect (`alert_mode = screen_vibration`) for levels 2 and 3 while this device holds a state.
- [x] 4.3 Commit with the tests green.

## 5. Slice: parent core, "Staying with the child", loud-child rule, 8 h question

Scenarios: `parent-alerts/staying-without-a-running-state`, `parent-alerts/staying-as-the-third-answer`, `parent-alerts/staying-with-one-parent-device`, `parent-alerts/no-longer-with-the-child-ends-staying`, `parent-alerts/the-8-hour-question`, `parent-alerts/the-staying-device-dies-failure`, `parent-alerts/monitoring-stopped-while-staying-failure`, `parent-alerts/the-staying-device-asks-during-long-noise`, `parent-alerts/no-answer-alerts-the-other-parent`, `parent-alerts/a-tap-covers-15-minutes`, `parent-alerts/quiet-ends-the-cover-early`, `parent-alerts/confirmations-have-no-upper-limit`, `parent-alerts/short-crying-wakes-nobody-failure`, `parent-alerts/a-noise-event-under-2-minutes-asks-nothing-failure`, `parent-alerts/the-silenced-parent-s-own-gate-counts`, `parent-alerts/no-loud-child-rule-with-one-parent-device`

- [x] 5.1 Red: sim scenarios: staying started alone and as the third answer; one parent device only (no loud-child rule); the question after 8 h and the hub end at 8 h 2 min; the staying device lost for 60 s; monitoring stopped while staying; a noise event of 2 minutes asks every 30 s (the hub counts the silenced parent's own gate), 5 minutes without a tap alert Ben (`unconfirmed`, full alert), a tap covers 15 minutes, 3 minutes of quiet end the cover; crying of 90 s asks nothing.
- [x] 5.2 Green: the staying kind of the lease, its 8 h question, the local "Alerts on" for a stay with the `id` memory, the loud-child rule in the hub with the `ask` field, the status field `ask_loud_child` and the effect `AskLoudChild`.
- [x] 5.3 Commit with the tests green.

## 6. Slice: Android contract, platform, UI, hold gesture, notification actions, tile

Scenarios: `parent-alerts/staying-from-the-state-card`, `parent-alerts/a-short-tap-does-not-start-staying`, `parent-alerts/four-notices-at-once`, `parent-alerts/status-line-shows-the-first-that-applies`, `parent-alerts/staying-with-a-screen-reader`, `parent-alerts/the-lock-screen-shows-no-name`

- [x] 6.1 Red: acceptance tests with the new verbs (`goesToTheChild`, `staysWithTheChild`, `confirmsStillWithTheChild`, `leavesTheChild`, `turnsAlertsOn`, `armsStaying` and the observations of the glossary): the state card with the hold of 1 s and its screen-reader alternative (a first activation arms, a second within 5 s confirms), the question, the other parent's line with "Alerts on", the status line priority (connection alarm, alert, question, own state, other parent's state, Quiet, gentle start, Listen), the notification actions with private lock-screen visibility, the tile.
- [x] 6.2 Green: `ui-contract` models for the child state; `platform` maps the core events and sends none of its own timers; `app` screens (`MonitorWidgets.kt`, `DockWidgets.kt`, `AlertScreens.kt`), `AlertActionReceiver.kt`; `holdToTalk` generalised with a duration. Remove `pauses`, `seesPauseFor`, `seesUndoFor`, `seesNoPause` and their glossary rows. Record Roborazzi baselines in the build image.
- [x] 6.3 Commit with the tests green.

## 7. Slice: web

Scenarios: `parent-alerts/a-web-parent-follows-the-state`, and the scenarios of slices 1 to 5 that the web parent shows, proven by Vitest on `parent-model.ts` and one Playwright journey by stable ids (Quiet, Listen, the other parent's state with "Alerts on"). The web parent follows a child state but offers neither "I'm going to the child" nor staying (design D8a).

- [x] 7.1 Red: Vitest for the model states and a Playwright spec by stable ids; the hold control has the arm-and-confirm alternative on the keyboard.
- [x] 7.2 Green: `parent-model.ts`, `alert-sink.ts` and the monitor components; screen-only questions where the browser cannot vibrate.
- [x] 7.3 Commit with the tests green.

## 8. Slice: copy, glossary, DSL verbs

- [x] 8.0 Copy round with the owner (done 2026-12-21: every open point is settled in `design.md` "Open Questions" and marked in `example-map.md`) before the strings land: the 71-character Quiet line, the word "rings", the phone/device mix, the end texts on the silenced device, the clock time when staying, the "The other parent" fallback and the locale time formats (`design.md` "Open Questions").
- [x] 8.1 Copy keys for every string of the example map in `locales/en.json` and the 19 other locales (`machineTranslated`); alert, connection and child-state lines are `critical`; remove the keys of Undo, the soft-alert setting and the claim; the strings follow the copy round of 8.0. `just gen`.
- [x] 8.2 Add the glossary rows and the verbs in `AcceptanceParentAlerts.kt` for the new terms; keep existing rows.
- [x] 8.3 Commit.

## 9. Slice: documents

- [x] 9.1 Update `docs/concept/` and `docs/technical/` where they describe the pause, the claim or Listen. Note in `docs/concept/threat-model.md` that a modified paired client that keeps confirming can hold a stay.
- [x] 9.2 `docs/backlog.md`: IDEA child state from a web parent; the backlog IDEA to name the parent in the other phone's line is deleted, because this change shows the name from the hub. AGENTS.md needs no change unless a guardrail moved.
- [x] 9.3 Commit.

## 10. Close

- [x] 10.1 `just mutants` on the changed Rust with zero survivors (boundaries listed above).
- [x] 10.2 `just spec-check`, `just lint`, `openspec validate --all --strict`, `just test-affected` once after the last edit (all four done, green); the emulator gate, because the alert behaviour on Android changed (emulator gate passed in CI on PR #385 (2026-12-21)).
- [ ] 10.3 Archive with `/openspec-archive-change`; update `docs/backlog.md`.
