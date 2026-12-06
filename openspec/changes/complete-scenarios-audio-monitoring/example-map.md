# Example map

Source: gap report of 2026-12-04 (audio-monitoring audit, requirements no open change touches; findings D-AM-1 to D-AM-10 and questions Q1 to Q8) and the owner decisions of 2026-12-04, numbered 10 to 16 in the owner round that also covered `parent-alerts`. Seams: core = Rust tests in `crates/guardedsleep-core/tests`, DSL = Kotlin acceptance DSL over `TestPhones` (`apps/android/test-fixtures`), Vitest = web logic tests.

Status of the examples: `confirmed` means the owner decided the behaviour on 2026-12-04 (decision number given) or agreed to the example. The owner round of 2026-12-04 (answers H, I, J1 to J8, L; task 0.2) confirmed every example the audit had marked `proposed`, so no example is open.

## Decisions (owner, 2026-12-04, binding)

- [x] Q10 The caveat is always shown, on Android and web (today only the Android `SILENT` branch in `ParentMonitorSheets.kt`; the web parent never). New English copy: "Alarm clocks and emergency alerts on it can still ring." (`native.ui.silence.alarmsStillRing`, other locales `machineTranslated`). Owner: yes.
- [x] Q11 The next-alarm line (`PeerStatusUi.nextAlarmMinutes`, unused in any UI today) is shown in the silence sheet. Owner: yes. Answer I (2026-12-04): one catalogue key, English "Next alarm clock on it in {time}", with `{time}` filled by a platform duration formatter (Android and web, locale-aware); the four planned keys `nextAlarmMin`, `nextAlarmHours`, `nextAlarmHoursMin` and `nextAlarmSoon` are not created.
- [x] Q12 The baby screen shows that the parent turned quiet mode on: new contract field, Android only. Owner: yes. Answer H (2026-12-04): the web baby line is dropped (a browser baby never reports quiet mode); no web field, no web view, no web slice.
- [x] Q13 The everyday-phone line is unconditional (the spec condition "when the baby phone is also someone's everyday phone" is dropped; the line shows whenever quiet mode is on), and it is merged with the "Quiet mode is on" status line into one line (the duplicate is visible in `apps/android/app/src/test/screenshots/baby_monitor/parent_stopped.png`). Owner: yes.
- [x] Q14 The baby always answers a silence request with its current state; the parent's timeout is the core constant plus 1 s, with no own number in Kotlin or TypeScript. Owner: yes.
- [x] Q15 The silence mapping moves into the Rust core: a pure function `DeviceStatus` to `SilenceStatus` plus `is_web_client`; today identical in `apps/android/platform/.../silence/SilenceMapping.kt` and `apps/web/src/lib/platform/status-mapping.ts` (`silenceOf`, `isWebClient`). Core gets the enum and the function with tests, `ffi` and `wasm` export them (API snapshots change), Kotlin and TypeScript call them, both copies are deleted, the Kotlin `MappingTest` cases move to the core. Owner: yes.
- [x] Q16 Double alert as written: the missed-events report and the live noise event both reach the parent; "at once" means the same tick, also after missed events. Owner: yes.

## Rule: Ongoing noise when the link comes up (R-A) — a baby unit whose noise gate is loud when a link becomes trusted sends a noise event in the same tick, after the missed-events report

### Examples

- confirmed (Q16): "Baby still crying when the link comes up" — the gate is loud (`is_loud()`, reached with the `noise.rs` helpers at level 0.5, no assumed timings) while no trusted link exists, then the parent starts; within 5 s both are `connected` and the parent has received exactly one `noise_alert` with `rms` 0.5, `probe` false, and (DSL) shows the noise alert. (existing: `link_pair/noise_gate.rs` `noise_that_started_before_trust_is_announced_when_the_link_comes_up`; needs the `rms` assertion and a DSL twin)
- confirmed (J1): "Noise stopped before the link comes up" (edge) — the gate was loud, then turned quiet (`is_loud()` false, reached with the helpers), then the parent starts; the parent receives 0 noise events. (new core test beside the one above)
- confirmed (J2): "Hold time not over when the link comes up" (edge) — a loud level has begun but `is_loud()` is still false when the link becomes trusted; at trust the baby sends no immediate event; when the gate turns loud afterwards exactly one noise event follows (the delay comes from the gate parameters, not from the test). (new core test)
- confirmed (Q16): "Noise through an outage" (failure) — connected, the baby loses its network for 45 s, hears level 0.5 for 3 s during the outage and still hears it when the network returns; on recovery the parent receives `missed_events` and then `noise_alert` (`rms` 0.5) in the same tick, in that order, and both stay: the report does not suppress the live event and the live event does not replace the report; the alert sequence starts once (one `NoiseAlertStarted`, each `AlertChannelDue` once, `AlertToneDue` index 0 first), adapted after #152. (existing: `noise_during_an_outage_is_announced_when_the_link_recovers` asserts only the count; extend with order, tick and `rms`)
- confirmed (J3): "Paused parent" — the parent pauses for 10 minutes, then the room turns loud on a trusted link (a short burst, under 2 minutes since the last loud report, below the breakthrough); the parent receives the `noise_alert` but no `AlertChannelDue` or `AlertToneDue` (no display alert, vibration or sound). Adapted to built pause behaviour after #152, planner decision 56 (was "Snoozed parent": `snoozed` true after the outage, no sound). The outage form cannot hold: a pause ends with `LinkLoss` as soon as the connection is down (level 1, 20 s) and the baby buffers noise only while it is down, so the two never overlap. (new core test)
- confirmed (J4): "Loud room on a trusted link" (edge) — connected, the baby hears level 0.5 continuously for 60 s; the parent receives exactly one `noise_alert` (the quiet-to-loud transition), not one per second. (new core test; kills a mutant that announces on every tick)

### Questions

- [x] Q1 Do missed events and the live event count as two alerts for the parent? Yes, as written ("in addition"), pinned by "Noise through an outage". Owner: yes (decision 16).
- [x] Q2 Is `t` of the live event "now" and not the start of the noise? Yes; the scenarios do not assert `t`. Owner: yes (decision 16).
- [x] Q3 What does "at once" mean? The same tick as the missed-events report, after it. Owner: yes (decision 16).

### Seam

core (`crates/guardedsleep-core/tests/link_pair/noise_gate.rs`); the first example also at the DSL seam (`Acceptance.kt`: baby loud before the parent starts, parent `seesNoiseAlert`). Does not catch: the sound the parent plays (`parent-alerts`).

## Rule: Silence mapping in the core (R-B1) — the core derives the single silence value from the baby's `device_status`; no platform recomputes it

### Examples

- confirmed (Q15): "Baby phone on vibrate" — `ringer` vibrate, `dnd` off, `quiet_active` false, `dnd_access` true: value `may_buzz`; the parent sheet shows "Baby device may buzz" and the button "Turn on Quiet mode". (existing: `MappingTest.silenceMapping`, moves to the core)
- confirmed (Q15): "Baby phone rings" — `ringer` normal, `dnd` off, `dnd_access` true: `may_ring`, same button. (existing)
- confirmed (Q15): "Silent ringer without the rule" — `ringer` silent, `dnd` off, `quiet_active` false: `screen_may_light`; the button reads "Turn on Quiet mode fully". (existing)
- confirmed (Q15): "Own rule active" — `quiet_active` true, `ringer` normal, `dnd` alarms_only: `silent`; no apply button. (existing)
- confirmed (Q15): "User's own Do Not Disturb" — `dnd` alarms_only or total, `quiet_active` not true, any ringer: `screen_may_light`. (existing for alarms_only; add total)
- confirmed (Q15): "No Do Not Disturb access" (failure) — `ringer` normal, `dnd_access` false, `quiet_active` not true: `no_access`; the sheet names the baby's Settings and shows no apply button; the same for `ringer` vibrate. `dnd_access` false with `ringer` silent stays `screen_may_light` (no noise to fix). (existing: `MappingTest`, screenshot `sheet_silence_no_access`)
- confirmed (Q15): "Web baby" — `ringer`, `dnd` and `dnd_access` all absent: `unknown` and `is_web_client` true; the parent shows the web hint and no apply button; a status with any of the three present is not a web client. (existing: `MappingTest.webBabyIsUnknown`, `22-web-monitoring.spec.ts`)
- confirmed (Q15): "No status yet" (failure) — no `device_status` received: `unknown`, `is_web_client` false, no apply button. (existing: `silenceMapping`, `silenceMapping(null)`)

### Questions

- [x] Q4 Where is the mapping computed? In the core (decision 15); Kotlin and TypeScript call it and the contract enums map one to one. Owner: yes.
- [x] Q5 Does `DeviceStatus` or the wire change? No: the function reads the existing fields; no protocol change, no vectors. Owner: yes (decision 15, "pure function").

### Seam

core (new `crates/guardedsleep-core/tests/silence_status.rs`, a table over the eight cases; the Kotlin `MappingTest` cases move here, the platform tests keep one delegation case each for the ffi and wasm binding). Does not catch: what the sheet renders (rule R-B2).

## Rule: Silence status on the parent (R-B2) — the parent shows the silence value with its fix, always the caveat, and the time to the next alarm clock when the baby reports it

### Examples

- confirmed (Q10): "Caveat in every state" — for each of `silent`, `screen_may_light`, `may_buzz`, `may_ring`, `no_access` and `unknown` (web baby) the silence sheet (Android) and the silence block next to the silence state (web parent) show "Alarm clocks and emergency alerts on it can still ring." (new: Compose test fed by the real state of a DSL phone pair; web Vitest and Playwright)
- confirmed (Q11, I): "Next alarm shown" — `next_alarm_min` 90: the sheet shows "Next alarm clock on it in 1 h 30 min", the one key `native.ui.silence.nextAlarm` with `{time}` from the platform duration formatter. (new)
- confirmed (I): "Next alarm formats" — the same key for every value, only `{time}` changes (English formatter output): `next_alarm_min` 15: "15 min"; 120: "2 h"; 1440 (the cap, `MAX_NEXT_ALARM_MIN`): "24 h"; 0 (coarsened from under 8 min): "0 min". The sentence shape is fixed by the key; the unit text is the formatter's and follows the locale. (new; replaces the four-sentence plan)
- confirmed (Q11): "No next alarm" (edge) — `next_alarm_min` absent: no next-alarm line. (new)

### Questions

- [x] Q6 Where is the caveat shown? Always, in the silence sheet and the web equivalent (decision 10). Owner: yes.
- [x] Q7 Does the web parent get the next-alarm line too? Yes, "Android and web" applies to both lines; the web has no sheet, so the lines sit under the silence state (`parent_silence_state`). Owner: yes (decisions 10 and 11).

### Seam

Compose test (`apps/android/app/src/test`) whose state comes from a real `TestPhones` pair (the baby reports the status through `FakeSilence`), so no model is faked; web: Vitest for the view helpers, Playwright for the page. Does not catch: the real Android `DeviceStatus` reader (`SilenceController.readDeviceStatus`, gate).

## Rule: Remote silence request (R-C) — the parent can ask for quiet mode, never turn it off; the baby accepts at most one request per 10 s on a verified attempt and answers every request with its current state; the baby screen says that quiet mode is on, and that the parent turned it on

### Examples

- confirmed (Q12, Q13, L): "Silence lost during the night" — the baby's rule is gone (`quiet_active` false, `ringer` normal, access granted); the parent taps "Turn on Quiet mode"; the baby applies the rule in the same tick; the parent shows "Turning on Quiet mode…" and then the silent state within 2 s; the baby screen shows one line, "Quiet mode turned on by the parent device. Calls and messages stay silent until monitoring stops." (new DSL test with `FakeSilence`; answer L fixed the wording of the parent line: one line, with the parent named)
- confirmed (Q13): "Quiet mode switched on at the baby phone itself" — the user turns the rule on at the baby; the baby screen shows one line, "Quiet mode is on. Calls and messages on this device stay silent until you stop monitoring."; no parent is mentioned and no separate "everyday phone" line exists. (new; replaces the two lines `baby_silence` and `baby_silence_everyday`)
- confirmed (Q14): "Requests exactly 10 s apart" (boundary) — requests at t0, t0 + 9 999 ms and t0 + 10 000 ms on a verified attempt: the baby applies at t0 and at t0 + 10 000; the request at t0 + 9 999 is not applied (and does not move the 10 s timer). (new core test, mutation killer; the existing test uses 5 s and 11 s)
- confirmed (Q14): "Request that is not accepted still gets an answer" — quiet mode active after the request at t0; a second request at t0 + 5 000 is not applied, and in the same tick the baby sends its status with `quiet_active` true; the parent's second request ends as applied in that tick, never pending or failed. (new core and DSL test)
- confirmed (Q14): "No Do Not Disturb access on the baby" (failure) — `dnd_access` false; the request at t0 is accepted but the platform cannot apply; the baby's status says `quiet_active` false; the parent keeps "Turning on Quiet mode…" until exactly t0 + 11 000 ms (10 999 ms still pending) and then shows "Couldn't turn on Quiet mode on the baby device." with the manual hint. (new DSL test)
- confirmed (Q14): "Request while the link is down" (failure) — the parent's network is down for 30 s and it requests silence: nothing is sent (no verified attempt), the parent shows pending and fails at exactly 11 000 ms; the window is the core's value plus 1 s, and Kotlin and TypeScript hold no number of their own. (core: dropped without a verified attempt, existing `noise.rs` `quiet_request_needs_a_verified_attempt_and_is_rate_limited`; DSL and Vitest for the 11 000 ms)
- confirmed (decision "never off", Q8 audit): "Request while quiet mode is already on" (edge) — quiet mode on and a request arrives (accepted by the rate limit): the rule stays on, nothing flaps, the parent ends as applied; the baby screen keeps its line unchanged (no "parent turned on" when it was on before). The wire has no message that turns quiet mode off. (new core and DSL test)
- confirmed (J6, review I1): "Request before the first platform status" (failure) — a verified parent requests silencing before the baby's platform reported any status; the baby sends no answer (a native baby with ringer, Do Not Disturb and access absent would be read as a web client); the request fails at 11 000 ms. (new core test; flag `platform_status_seen`)
- confirmed (J7, review I5): "Two requests in one tick" (edge) — two requests in the same tick; at most one status answer is sent in that tick. (new core test)
- confirmed (J8, review I6): "Failed request, answer, and a wait for the window" (failure) — the first request failed (no access); a later request is answered with `quiet_active` false; the parent keeps pending until the 11 s window ends and never shows applied. (new DSL test)
- confirmed (owner, 2026-12-06): "Parent cannot turn quiet mode off" — quiet mode is on at the baby; the parent's silence sheet and banner offer no control that ends it, the only quiet message the parent sends is `quiet_request` (the request to silence, never an "off" request), and the baby's quiet mode stays as the baby set it however often the parent requests. (guard tests on built behaviour: core, Android sheet, web screen)
- confirmed (J5): "Rate limit across a recovery" — request accepted at t0 on attempt 1; the link recovers on attempt 2 (new `aid`) and a request arrives at t0 + 5 000: not applied, answered with the current state; the rate window belongs to the `Link`, not to the attempt. (new core test)

### Questions

- [x] Q8 Show "the parent requested it" on the baby screen? Yes: contract field `silenceByParent`, set only when the parent's request changed quiet mode from off to on; Android only (decision 12, answer H). Owner: yes.
- [x] Q9 Fast failure? No: the timeout stays, now the core window plus 1 s = 11 s; the baby answers every request so a dropped one does not look unanswered (decision 14). Owner: yes.
- [x] Q17 One line or two on the baby screen? One line per state (decision 13): "Quiet mode is on. Calls and messages on this device stay silent until you stop monitoring." or the parent variant (L). Owner: yes.

### Seam

core for the 10 s boundary, the answer to every request and the dropped request (`crates/guardedsleep-core/tests/link_pair/noise.rs`); DSL (`Acceptance.kt`, new actions `requestsSilence` and `seesBabyQuietLine`, `seesSilenceRequest`) for everything the contract shows; web Vitest for `SilenceRequestTracker`. Does not catch: whether Android really changes the system's Do Not Disturb (gate, `SilenceController`).
