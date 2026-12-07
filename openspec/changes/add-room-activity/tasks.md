# Tasks

Seams and values: `example-map.md`. Every acceptance test carries `spec: audio-monitoring/<slug>`. The planner reads each red test's failure output before the green step.

## 1. Slice: Child walks around, Activity reaches the parent (core, end to end)

- [x] 1.1 Red: `crates/guardedsleep-core/tests/link_pair.rs`: a paired, connected world; the baby is fed samples so that 6 000 ms of the last 60 000 ms are loud in short bursts (below the hold time, so no noise alert); after the next heartbeat the parent emits `PeerHeartbeat{active: true}`. Markers `child-walks-around`, `activity-reaches-the-parent`. Fails on the missing field.
- [x] 1.2 Green: activity window in `crates/guardedsleep-core/src/noise/` (bounded, sample cover ≤ `MAX_SAMPLE_COVER`), fed from `link/audio.rs` with the gate threshold; `DataMessage::Heartbeat.active` encoded only when true and parsed with absent = false; protocol vectors for a heartbeat with and without `active`; `LinkEvent::PeerHeartbeat.active`; regenerate the binding snapshots (`just api-snapshot`); adapt the Android and web call sites so they compile (ignore the field for now).
- [x] 1.3 Commit with the test green

## 2. Slice: Two knocks, 5 900 ms boundary, Room quiet again, Threshold changed, Sample gap (core)

- [x] 2.1 Red: unit tests in `noise/` for the window and a `link_pair.rs` test for the heartbeat flag: 2 × 300 ms → not active, no `active` field on the wire; 5 900 ms → not active; last loud at L → inactive by L + 60 000 at the latest (and still active just before the loud time drops under 6 000 ms); threshold raised mid-way → evaluated from the next sample, no event from the change; a 10 s gap between samples covers 1 000 ms only. Markers `two-knocks-against-the-cot`, `child-walks-around`, `room-quiet-again`, `threshold-changed`, `sample-gap-counts-as-quiet-failure`.
- [x] 2.2 Green: whatever the boundaries need. (All five were guards: no code change.)
- [x] 2.3 Commit with the test green

## 3. Slice: Activity ends with the link, Parent heartbeat ignored, Activity is no alarm (core)

- [x] 3.1 Red: `link_pair.rs`: (a) the link is lost while active → no `PeerHeartbeat{active: true}` until recovery, and the first heartbeat after recovery reflects the baby's current state; (b) a parent heartbeat with `active: true` changes nothing on the baby; (c) 10 minutes active without a noise alert, with a noise escalation delay set → no `noise_escalated`, no noise event, no alarm action, missed-events count unchanged. Markers `activity-ends-with-the-link`, `parent-heartbeat-with-active-is-ignored-failure`, `activity-is-no-alarm`. Guard tests that pass at once are reported as such, not counted as red.
- [x] 3.2 Green: as needed. (All four were guards: no code change.)
- [x] 3.3 Commit with the test green

## 4. Slice: Parent sees room activity, Noise alert takes precedence, Baby shows nothing (Android)

- [x] 4.1 Red: acceptance DSL test (`apps/android/app/src/test/.../acceptance/AcceptanceTest.kt`) over `TestPhones`: new DSL action for short repeated sounds (glossary entry "room activity" in `openspec/glossary.md`) and an assertion `seesRoomActivity()` on the parent model; noise alert precedence; the baby model shows nothing; while active the parent posts no notification and raises no sound or vibration (`activity-is-no-alarm`); the line disappears when the link is lost (`activity-ends-with-the-link`). Compose test finds test id `room_activity`. Markers `parent-sees-room-activity`, `noise-alert-takes-precedence`, `baby-shows-nothing`.
- [x] 4.2 Green: `roomActiveSinceWallMs` in `UiContract.kt` (parent model), set and cleared in `platform/.../link/ParentModel.kt` from `PeerHeartbeat.active` and the link state; status line in `app/.../ui/common/StatusModel.kt` with precedence alert > activity > all quiet; catalogue key `roomActiveSince` ("Activity in the room since {time}") in `locales/en.json` and the 19 other locales (`machineTranslated`), not critical; normal colours.
- [x] 4.3 Backfill the marker `reconnected-after-the-baby-process-restarted` on the existing test that proves it (MODIFIED requirement carries it into this change), or add the test
- [x] 4.4 Commit with the test green

## 5. Slice: the same three scenarios on the web

- [x] 5.1 Red: Vitest in `apps/web/src/lib/platform/parent-model.test.ts` and `apps/web/src/lib/ui/parent-view.test.ts` (and a monitoring screen test by test id `room_activity`): line shown, alert precedence, no line on the baby, no alert sound while active, line gone when disconnected. Same markers plus `activity-is-no-alarm`, `activity-ends-with-the-link`.
- [x] 5.2 Green: `models.ts`, `parent-model.ts`, `parent-view.ts`, monitoring screen.
- [x] 5.3 Commit with the test green

## 6. Close

- [x] 6.1 `just spec-check`, `just mutants` (zero survivors in the changed core code), `059-design-atdd` review
- [x] 6.2 refactor-scout in diff mode, accepted findings fixed
- [x] 6.3 `just lint`, `just test`; PR (ask the owner before merging) Done 2026-12-07: merged to `main` with a green `ci-ok`.
