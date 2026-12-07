# Tasks

Values and seams: `example-map.md` (rules R-A, R-B1, R-B2, R-C; owner decisions 10 to 16 and answers H, I, J1 to J8, L of 2026-12-04). Every test that proves a scenario carries `spec: audio-monitoring/<slug>` (slug = scenario title in lowercase, other characters collapsed to `-`; the title is given per slice). Test names below are as of origin/main 07bd3cac.

Checks (owner rule 2026-12-06): while a slice is open run only the targeted command named in its Verify line (one crate test, `just test-android <module> <Class>`, one Vitest file), each with `GS_SLOT_WAIT=600 GS_RUN_TIMEOUT=480`. Lint, the full tests, `just spec-check`, `just api-check` (part of `just lint`), `just e2e`, `just verify-android` and `just mutants` run once, after the last edit (task 11), in the background; CI judges the push. Screenshot baselines are recorded only through `just build-android :app:recordRoborazziDebug` in the pinned image, never by hand. Red stop: a test that is expected to fail (a new behaviour) is written by the implementer, who stops; the planner reads the failure and confirms solid red, then the implementer makes it green and commits. A guard test for behaviour that is already built (reported as a guard when it passes at once) needs no red stop and goes straight on to the commit.

## 0. Coordination

- [x] 0.1 Owner decisions 10 to 16 of 2026-12-04 recorded as confirmed in `example-map.md` (Q10 to Q16, Q8, Q9, Q17). Verify: the map has no open question.
- [x] 0.2 Owner confirmed the `proposed` examples and the new English wording on 2026-12-04 (answers H, I, J1 to J8, L): "Noise stopped before the link comes up", "Hold time not over when the link comes up", "Snoozed parent", "Loud room on a trusted link", "Next alarm formats" (one key with a `{time}` placeholder), the parent variant of the baby line, "Rate limit across a recovery", "Request before the first platform status", "Two requests in one tick", "Failed request, answer, and a wait for the window"; the web baby line (former slice 11) was dropped. Slices 4, 8 and 10 are unblocked. Verify: no example in the map reads `proposed`.
- [x] 0.3 Critical Reviewer on `design.md` (list under "Critical review", items 1 to 11); the originator answered every CRITICAL and IMPORTANT finding of 2026-12-06 (C1, C2, I1 to I9). Verify: findings and answers recorded in the design.
- [x] 0.4 `059-design-atdd` review of map, specs, design and these tasks (2026-12-06): first pass `changes-requested`, answers applied; outcome **ready**, recorded in the design. Verify: the design section "ATDD alignment review" reads "ready".
- [x] 0.5 Rebase on main before slices 8 to 10. Merge hotspots: `locales/en.json`, `UiContract.kt` (keep both sides). `redesign-calm-ui`'s open tasks do not touch the silence sheet or the baby silence lines. Verify: `git log` shows the base; `openspec validate --all --strict`.
- [x] 0.6 Backlog: the `baby_trusted` hole (a native baby briefly read as a web client when a link becomes trusted before the platform's first status) is an `IDEA` in `docs/backlog.md` under audio-monitoring; a separate change decides it. Verify: the item exists.

## 1. Slice: silence mapping in the core, Android calls it (decision 15)

Scenarios: Baby phone on vibrate, Baby phone rings, Silent ringer without the rule, Own rule active, User's own Do Not Disturb, No Do Not Disturb access, Web baby, No status yet. Blocked by: 0.3.

- [x] 1.1 Red (`crates/guardedsleep-core/tests/silence_status.rs`, new): one table test per scenario over the public core functions `silence_status(Option<&DeviceStatus>)` and `is_web_client(&DeviceStatus)`, with the exact inputs of the example map (including ringer silent without access staying `screen_may_light`, and a status with any one of ringer, Do Not Disturb and access present never being a web client) plus the extra rows `Ringer::Unknown` with access present (`unknown`, not a web client), `Dnd::Priority` (follows the ringer) and a blocking Do Not Disturb with `dnd_access` false (`screen_may_light`). The functions get their real signatures and a body that returns `Unknown` / `false`; the tests fail on the assertions. Markers: `spec: audio-monitoring/baby-phone-on-vibrate` and the seven others.
- [x] 1.2 Green (core): `SilenceStatus` enum (with the optional `tsify` derive like `Ringer`) and the two pure functions next to `DeviceStatus` (`protocol/device_status.rs` or a sibling module), with unit tests; no binding attributes, no I/O. Layer rule: core stays sans-IO and cargo-deny clean.
- [x] 1.3 Green (bindings and Android): the core gets the public `peer_silence(Option<&DeviceStatus>) -> PeerSilence { status, web_client }` (composes the two functions; optional `tsify` derive on the types, no binding attributes) and the façades only wrap it; `crates/guardedsleep-ffi` exports it with the record and enum (remote types); `crates/guardedsleep-wasm` exports `peerSilence` (the TypeScript side is slice 2); `just api-snapshot`. Kotlin: `SilenceMapping.peerStatus` calls the ffi function and maps the binding enum to `ui-contract`'s own `SilenceStatus` with one exhaustive `when` (the UI never imports binding types, AGENTS.md section 5.1); delete `SilenceMapping.silence` and `SilenceMapping.isWebClient`; move the `MappingTest.silenceMapping` and `webBabyIsUnknown` cases to the core test and keep one delegation case per binding in `MappingTest`. The rendering half of the eight scenarios (copy and buttons) stays with the existing silence-sheet tests in `apps/android/app/src/test/kotlin/org/guardedsleep/app/ui/MonitorAlertTests.kt`, which get the markers where they already assert the state (add an assertion where one is missing). Verify: `scripts/cargo.sh test -p guardedsleep-core silence_status`, `just test-android platform MappingTest`; `just api-snapshot` is run here, `just api-check` runs in task 11.4.
- [x] 1.4 Commit.

## 2. Slice: web calls the core mapping (decision 15, web part)

Scenarios: the same eight, at the Vitest seam. Blocked by: 1.

- [x] 2.1 Red (`apps/web/src/lib/platform/status-mapping.test.ts`): `peerStatusOf` uses the wasm `peerSilence` (the test replaces the wasm module's function with one that returns `silent` for a status the old TypeScript rules map to `may_ring`, and expects `silent`); plus a table over the eight cases through the real wasm build. Markers as in slice 1.
- [x] 2.2 Green: `status-mapping.ts` calls the wasm `peerSilence`, `silenceOf`, `isWebClient`, `ringerSilence` and the local tables are deleted; the contract `SilenceStatus` type stays in `lib/contract` (the UI never imports WASM types, AGENTS.md section 5.1) and a compile-time exhaustiveness check ties its members to the generated wasm `SilenceStatus` type. Verify: `apps/web/src/lib/platform/status-mapping.test.ts` only (the same Vitest file; the markers on the existing `parent-view.test.ts` rendering cases carry the web half).
- [x] 2.3 Commit.

## 3. Slice: the baby answers every request, core window exported (decision 14)

Scenarios: Requests exactly 10 s apart, Request that is not accepted still gets an answer, Request while quiet mode is already on, Rate limit across a recovery, Request while the link is down (the dropped-without-attempt half), Request before the first platform status, Two requests in one tick. Blocked by: 0.3.

- [x] 3.1 Red (`crates/guardedsleep-core/tests/link_pair/noise.rs`; edits the existing `quiet_request_needs_a_verified_attempt_and_is_rate_limited`, which uses 5 s and 11 s, and adds new tests): requests at t0, t0 + 9 999 ms, t0 + 10 000 ms (2 `ApplyQuiet`, at t0 and t0 + 10 000); a request at t0 + 5 000 ms with quiet mode on gets no `ApplyQuiet` but a status with `quiet_active` true in the same tick; the same across a recovery (new `aid`); a repeated accepted request while quiet mode is on leaves it on; no request without a verified attempt (existing test, add marker). a request before the first platform status (no `DeviceStatus` or `QuietApplied` input yet) gets no answer; two requests at the same `now` value ("tick" means the same `now`) give at most one status answer; an accepted request on a baby whose platform state is unchanged still makes the parent receive a `PeerStatus` in that tick (`QuietApplied` clears `last_sent_status`, review C1), and a repeated identical status reaches the parent as a `PeerStatus` event; a parent whose attempt is not verified sends no frame for `RequestQuiet` (the half of "Request while the link is down" that the existing baby-side test does not prove). Also a constant test: `SILENCE_REQUEST_WINDOW_MS == 11_000` (the constant gets its real definition, the answer to dropped requests and to unchanged accepted ones stays missing). Markers: `spec: audio-monitoring/requests-exactly-10-s-apart`, `request-that-is-not-accepted-still-gets-an-answer`, `request-while-quiet-mode-is-already-on`, `rate-limit-across-a-recovery`, `request-while-the-link-is-down`, `request-before-the-first-platform-status`, `two-requests-in-one-tick`.
- [x] 3.2 Green (core): `on_quiet_request` re-sends the current status when the request is not due, and the `QuietApplied` arm clears `last_sent_status` before it flushes (clear `last_sent_status`, `flush_status`); a flag `platform_status_seen` in the core state (no answer before the first platform status) and the tick of the last answer (at most one per tick); `pub const SILENCE_REQUEST_WINDOW_MS = QUIET_RATE_MS + 1_000`; `ffi` exports `silence_request_window_ms()`, `wasm` exports `silenceRequestWindowMs`; `just api-snapshot`. Verify: `scripts/cargo.sh test -p guardedsleep-core noise`; the simulation (log-canary) and `just api-check` run once in task 11.4.
- [x] 3.3 Commit.
- [x] 3.4 Guard tests for "Parent cannot turn quiet mode off" (owner, 2026-12-06; built behaviour, no red stop): core (the parent sends only `quiet_request`; repeated requests never turn the baby's quiet mode off), Android (no control with that effect on the silence sheet, by test id absence) and web (the same on the parent screen). Marker: `spec: audio-monitoring/parent-cannot-turn-quiet-mode-off`.

## 4. Slice: ongoing noise at the core (decision 16)

Scenarios: Baby still crying when the link comes up, Noise stopped before the link comes up, Hold time not over when the link comes up, Noise through an outage, Paused parent, Loud room on a trusted link. Blocked by: nothing open (0.2 closed).

- [x] 4.1 Red or guard (`crates/guardedsleep-core/tests/link_pair/noise_gate.rs`; the loud state is the gate's `is_loud()`, driven with the `noise.rs` helpers; the scenarios speak of gate states, so no test asserts a duration): extend `noise_that_started_before_trust_is_announced_when_the_link_comes_up` with exactly one alert, `rms` 0.5, `probe` false, (no `snoozed` field after #152); extend `noise_during_an_outage_is_announced_when_the_link_recovers` with `MissedEvents` before `NoiseAlert` in the same tick and `rms` 0.5; new tests for the other four. Most will be guards (no red stop); report which. Markers: `spec: audio-monitoring/baby-still-crying-when-the-link-comes-up`, `noise-stopped-before-the-link-comes-up`, `hold-time-not-over-when-the-link-comes-up`, `noise-through-an-outage`, `paused-parent`, `loud-room-on-a-trusted-link`.
- [x] 4.2 Green where red (values confirmed by the owner, 0.2). Verify: `scripts/cargo.sh test -p guardedsleep-core noise_gate`.
- [x] 4.3 Commit.

## 5. Slice: the parent alerts for noise from before the link (DSL)

Scenarios: Baby still crying when the link comes up (the "parent alerts" half), Noise through an outage (the parent shows the report and the alert, one sound), Paused parent (the no-alert-channel half). Blocked by: 4.

- [x] 5.1 Red (DSL only, no simulation scenario; `apps/android/app/src/test/.../acceptance/AcceptanceTest.kt`; `RecordingSink` in `Doubles.kt` has no warning-tone event, so add a warning-tone counter there (rewritten after #152: one alert start replaces the sound count, a pause replaces the snooze)): baby `hearsNoise` for 3 s before the parent starts, the parent `seesNoiseAlert`; baby network drop with noise through the outage, the parent sees the missed-events notice and the alert, and exactly one alarm sound is requested; with the parent snoozed, the same outage ends with the `snoozed` alert in the parent's state and 0 sound starts. Add the glossary row only if a new DSL action is needed. Markers as in slice 4 (including `paused-parent`).
- [x] 5.2 Green if red (answers Critical Review item 5); otherwise report as a guard. Verify: `just test-android app AcceptanceTest`.
- [x] 5.3 Commit.

## 6. Slice: Android request window from the core, no access and link-down (decision 14, Android)

Scenarios: No Do Not Disturb access on the baby, Request while the link is down, Request that is not accepted still gets an answer, Request while quiet mode is already on (parent half), Failed request, answer, and a wait for the window. Blocked by: 3.

- [x] 6.1 Red (DSL over `TestPhones`, new actions `requestsSilence`, `seesSilenceRequest(state)` in `Acceptance.kt` with glossary rows in `openspec/glossary.md`): the baby without Do Not Disturb access reports `quiet_active` false; the request is still pending at t0 + 10 999 ms and failed at t0 + 11 000 ms; the same for the parent network down for 30 s; a second request 5 s after an applied one ends as applied in the same tick; after a failed no-access request a later `false` answer leaves it pending until 11 000 ms (`spec: audio-monitoring/failed-request-answer-and-a-wait-for-the-window`). The `FakeSilence` fixture reports the status. Parent half of "Silence lost during the night": the baby's rule gone, the request, `QuietApplied` with quiet on at the same `now`, `seesSilenceRequest(applied)` in that tick (`spec: audio-monitoring/silence-lost-during-the-night`). "Request while quiet mode is already on" (parent half): `QuietApplied` with an unchanged status still ends the request as applied. Markers: `spec: audio-monitoring/no-do-not-disturb-access-on-the-baby` and the others named above.
- [x] 6.2 Green: `SilenceRequestState` takes the window from the ffi `silence_request_window_ms()` as a constructor argument, no literal 10 000 left (`APPLIED_VISIBLE_MS` stays a display time); `LinkController` wires it. Verify: `just test-android app AcceptanceTest`; `git grep -n '10_000' apps/android/platform` finds no request window.
- [x] 6.3 Commit.

## 7. Slice: web request window from the core (decision 14, web part)

Scenarios: Request while the link is down, No Do Not Disturb access on the baby, Request that is not accepted still gets an answer (the web parent half). Blocked by: 3, 6.

- [x] 7.1 Red (`apps/web/src/lib/platform/parent-model.test.ts`, `silence-request` tests): the tracker fails at 11 000 ms and not at 10 999 ms with the wasm window; an answer with `quiet_active` true ends a pending request as applied. Markers as in slice 6.
- [x] 7.2 Green: `SilenceRequestTracker` takes the window from `silenceRequestWindowMs()`; the literal `SILENCE_TIMEOUT_MS` is deleted. Verify: `apps/web/src/lib/platform/parent-model.test.ts` only; `git grep -n '10_000' apps/web/src/lib/platform/silence-request.ts` finds nothing.
- [x] 7.3 Commit.

## 8. Slice: Android silence sheet, caveat and next alarm (decisions 10, 11)

Scenarios: Caveat in every state, Next alarm shown, No next alarm. Blocked by: 0.5, 1, 6.

- [x] 8.1 Red (`apps/android/app/src/test`, Compose test whose `ParentMonitorState` comes from a real `TestPhones` pair; stable ids `sheet_silence_caveat`, `sheet_silence_next_alarm`): the caveat in all six states; 90 minutes gives "Next alarm clock on it in 1 h 30 min", and 15, 120, 1440 and 0 give the same sentence with "15 min", "2 h", "24 h" and "0 min" (English locale); no line without `next_alarm_min`. Markers: `spec: audio-monitoring/caveat-in-every-state`, `next-alarm-shown`, `no-next-alarm`.
- [x] 8.2 Green: `SilenceSheet` and `SilenceExplanation` show the caveat in every branch (not only `SILENT`); next-alarm line from `PeerStatusUi.nextAlarmMinutes`, with `{time}` written by Android's locale-aware duration formatter (for example `android.icu.text.MeasureFormat`; no hand-written unit text); `locales/en.json`: change `native.ui.silence.alarmsStillRing` to "Alarm clocks and emergency alerts on it can still ring.", add the one key `native.ui.silence.nextAlarm` = "Next alarm clock on it in {time}" (20 locales, the other 19 `machineTranslated`, not tagged `critical`; the four earlier keys `nextAlarmMin`, `nextAlarmHours`, `nextAlarmHoursMin`, `nextAlarmSoon` are not created); `just gen`; re-record the affected `silence_*` baselines in the pinned image. Verify: `just test-android app MonitorAlertTests` (or the new Compose test class); the literal lint, screenshots and `just gen` check run in task 11.4.
- [x] 8.3 Commit.

## 9. Slice: web silence block (decisions 10, 11, web part)

Scenarios: Caveat in every state, Next alarm shown, No next alarm (web parent). Blocked by: 1, 6.

- [x] 9.1 Red (`apps/web/src/lib/ui/parent-view.test.ts`, `apps/e2e/tests`): the view helper returns the caveat key for all six states and the next-alarm key with the formatted `{time}` for 90, 15, 120, 1440 and 0, and no line for none; Playwright finds `parent_silence_caveat` and `parent_silence_next_alarm` with axe clean. Markers as in slice 8.
- [x] 9.2 Green: `ParentMonitorScreen.svelte` shows both lines under `parent_silence_state`, with `{time}` written by the browser's locale-aware duration formatter (`Intl.DurationFormat`, or `Intl.NumberFormat` with the unit style where it is missing; no hand-written unit text); the web catalogue module is generated by `just gen`. Verify: `apps/web/src/lib/ui/parent-view.test.ts` only; Playwright (`just e2e`) runs once in task 11.4.
- [x] 9.3 Commit.

## 10. Slice: Android baby line, quiet mode by the parent (decisions 12, 13)

Scenarios: Silence lost during the night, Quiet mode switched on at the baby phone itself, Request while quiet mode is already on (baby half). Android only (the web baby line was dropped, owner answer H). Blocked by: 0.5, 1, 6.

- [x] 10.1 Red (DSL: the baby's contract state after a request through `TestPhones` with `FakeSilence`; Compose test for the one-line rendering): after the parent's request `silenceByParent` is true and the line is the parent variant ("Quiet mode turned on by the parent device. Calls and messages stay silent until monitoring stops."); own activation gives the plain line with `silenceByParent` false; a request while quiet mode was already on leaves `silenceByParent` false; there is no `baby_silence_everyday` node; `silenceByParent` is platform memory only (lost on a baby process restart; a manual re-enable after the rule ended gives the plain line). Markers: `spec: audio-monitoring/silence-lost-during-the-night`, `quiet-mode-switched-on-at-the-baby-phone-itself`, `request-while-quiet-mode-is-already-on`.
- [x] 10.2 Green: `BabyMonitorState.silenceByParent` in `UiContract.kt`; `BabySilence`/`BabyModel.setSilence` set it only when an `ApplyQuiet` changed quiet mode from off to on and clear it when quiet mode ends or monitoring stops; `BabyMonitorScreen.SilenceNotes` shows one line (`baby_silence`); `locales/en.json`: `native.ui.baby.silence.on` becomes the full sentence, new `onByParent` = "Quiet mode turned on by the parent device. Calls and messages stay silent until monitoring stops.", remove `everydayPhone`; other locales `machineTranslated`; `just gen`; re-record `baby_monitor/*` baselines (including `parent_stopped.png`) in the pinned image. Verify: `just test-android app AcceptanceTest` and the Compose test class of 10.1; the literal lint and screenshots run in task 11.4.
- [x] 10.3 Commit.

## 11. Close

- [x] 11.1 `just mutants` on the diff, once, in the background after the last edit; kill survivors in `guardedsleep-core` (boundary values 9 999, 10 000, 10 999, 11 000 first) or list them in `tools/mutants/equivalent.toml` with a proof.
- [x] 11.2 `just spec-check` (once, after the last edit): all 28 scenarios have a marked test.
- [x] 11.3 `059-design-atdd` alignment review again on the finished change, in the background; `just code-health --changed`.
- [ ] 11.4 One full run in the background: `just lint` (includes `just api-check` and the literal lint) and `just test` (strict where the machine allows), plus `just verify-android`, `just e2e` and the simulation tests; report every SKIPPED. CI judges the push; nobody waits on a run that only confirms green.
- [x] 11.5 `refactor-scout` in diff mode against `origin/main`, accepted findings through the implementer.
