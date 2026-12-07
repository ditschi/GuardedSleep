# Design

## Context

The audit of 2026-12-04 covered the three requirements of `audio-monitoring` that no open change modifies (`example-map.md`, rules R-A, R-B1, R-B2, R-C; owner decisions 10 to 16). Most scenarios sharpen values that existing tests nearly prove (markers and small assertions). Four decisions change code:

- **Decision 15** moves the silence mapping into the Rust core. Today `apps/android/platform/.../silence/SilenceMapping.kt` and `apps/web/src/lib/platform/status-mapping.ts` (`silenceOf`, `isWebClient`) hold the same rules, hand-kept; "this phone may ring" is a safety signal and AGENTS.md section 5.1 puts safety logic once in the core.
- **Decision 14** makes the baby answer every silence request and takes the parent's timeout from the core (`QUIET_RATE_MS` 10 000 ms plus 1 000 ms). Today a request dropped by the rate limit gets no answer (`peer_messages.rs` `on_quiet_request`), and Kotlin (`SilenceRequestState.TIMEOUT_MS`) and TypeScript (`SILENCE_TIMEOUT_MS`) each hold 10 000.
- **Decisions 10, 11, 12, 13** are UI and copy: caveat always, next-alarm line, a `silenceByParent` contract field (Android), one baby line instead of two.
- **Decision 16** only pins existing behaviour.

## Goals / Non-Goals

**Goals:**

- Every scenario of the three requirements has exact values and a test with a `spec: audio-monitoring/<slug>` marker.
- The silence value exists once, in the core, and both clients call it.
- The parent's request window and the baby's rate limit cannot drift apart.

**Non-Goals:**

- Requirements that other open changes modify (see proposal); their scenarios follow after they are archived.
- A fast-failure path for silence requests (the timeout stays).
- Moving the request state machine (pending, applied, failed) into the core (discarded below).
- A web baby that can apply quiet mode: a browser cannot read or set Do Not Disturb. A web baby line for quiet mode turned on by the parent (see "Left out").

## Decisions

### D15 Silence mapping in the core

The core gets `enum SilenceStatus { Silent, ScreenMayLight, MayBuzz, MayRing, NoAccess, Unknown }` (snake_case on the wire of the TS types, like `Ringer` and `Dnd`, with the optional `tsify` derive) and two pure public functions over `DeviceStatus`: `silence_status(Option<&DeviceStatus>) -> SilenceStatus` and `is_web_client(&DeviceStatus) -> bool`, with the rules of today's copies (own rule wins; web client is `unknown`; the user's Do Not Disturb or a silent ringer gives `screen_may_light`; vibrate gives `may_buzz`; normal gives `may_ring`; either of those without access gives `no_access`). `guardedsleep-core` also exports the public `peer_silence(Option<&DeviceStatus>) -> PeerSilence { status: SilenceStatus, web_client: bool }` (optional `tsify` derive; no binding attributes), which composes them. Both façades wrap ONE function, `peer_silence(Option<&DeviceStatus>) -> PeerSilence { status: SilenceStatus, web_client: bool }` (UniFFI: record and enum next to `Ringer` in `remote_types.rs`; wasm: `peerSilence`, JSON in and out like the existing exports), so the binding surface grows by one function; the table tests call the public core functions. Kotlin `SilenceMapping.peerStatus` and TypeScript `peerStatusOf` call it; `SilenceMapping.silence`, `SilenceMapping.isWebClient`, `silenceOf` and `isWebClient` are deleted. The core emits an enum, never prose; the clients map it to catalogue keys.

- A: pure functions in the core, exported through `ffi` and `wasm` (owner decision 15).
  - Pros: one copy of a safety rule; table test in Rust runs through every binding; the Kotlin `MappingTest` cases move, nothing is lost; no protocol change.
  - Cons: the binding surface grows (`ffi/api.txt`, `wasm/api.txt`, `core.d.ts` change); each client still needs a one-to-one enum map (`ui-contract` may not depend on the bindings).
- B: the core emits the value inside `LinkEvent::PeerStatus` so platforms call nothing.
  - Pros: cannot be forgotten by a platform.
  - Cons: changes an event that appears in traces and simulation output (regenerate, review by hand); a larger diff for the same effect. Discarded; see below.
- Recommendation: A.

Layering: the function lives in `guardedsleep-core` (sans-IO, no clocks, no binding attributes except the optional `tsify` feature), the bindings are façades, `platform` calls ffi and fills `PeerStatusUi`, the UI reads `PeerStatusUi.silence` as before. `ui-contract` keeps its own `SilenceStatus` (it depends on nothing); a single exhaustive `when` in `platform` maps the binding enum to it. The web likewise keeps the contract `SilenceStatus` type in `lib/contract` (the UI never imports WASM types, AGENTS.md section 5.1) and adds a compile-time exhaustiveness check that its members equal the generated wasm type, so a new core value breaks the build. Privacy: no new data leaves a device.

Migration is expand, then contract inside slices 1 and 2: the core function and exports first (red: core table test), the clients switch to it, the copies are deleted in the same slice so no second copy survives.

### D14 The baby answers every request; the window comes from the core

`on_quiet_request` today pushes `ApplyQuiet` only when due and stays silent otherwise. New: when not due, the baby re-sends its current status (the same path `baby_trusted` uses: clear `last_sent_status`, `flush_status`), so the parent sees `quiet_active` and the request ends at once instead of looking unanswered. The same holds for an accepted request: `flush_status` drops a status equal to `last_sent_status`, so `QuietApplied` also clears `last_sent_status` before it flushes (review C1); otherwise "quiet mode already on" would leave the parent pending until the window ends. A `QuietApplied` or `DeviceStatus` input counts as the platform's first status for the flag below. Two guards (review I1, I5): the baby answers only after its platform reported a first status (a new flag `platform_status_seen` in the core state), because a native baby answering earlier would send ringer, Do Not Disturb and access absent and the core would call it a web client; and it answers at most once per tick (the core remembers the clock value `now` of the last answer; "tick" means the same `now` value). Without a first status there is nothing to send and the parent's window runs out, which is the right result. The core exports one constant, `SILENCE_REQUEST_WINDOW_MS = QUIET_RATE_MS + 1_000` (11 000 ms; the second tap after a failure lands after the baby's `>=` check, which narrows the race D-AM-10 to a latency difference under 1 s; the answer to every request makes the rest harmless), through `ffi` (`silence_request_window_ms()`) and `wasm` (`silenceRequestWindowMs`) like `min_noise_threshold`. `SilenceRequestState` (Kotlin) and `SilenceRequestTracker` (TypeScript) take it as a constructor argument; no literal 10 000 stays. The window now only decides how fast a failure shows: an answer ends an accepted request at once, and the window is the fallback when no answer comes (no access, no status yet, link down). A later `false` answer does not turn a failed no-access request into an applied one (example "Failed request, answer, and a wait for the window").

- A: export the constant (owner decision 14).
  - Pros: smallest change that removes the duplicate number; same pattern as `min_noise_threshold`.
  - Cons: the pending, applied and failed states stay in two languages.
- B: move the state machine into the core (new input, new event `QuietRequestState`).
  - Pros: one copy of the logic; the clients only render.
  - Cons: new events, traces and vectors; the logic is presentation with a timer, not safety. Discarded; see below.
- Recommendation: A.

### D12 and D13 The baby line

`BabyMonitorState` gets `silenceByParent: Boolean` (Kotlin only; the web contract does not change). The baby platform sets it only when a request from the parent changed quiet mode from off to on (the `ApplyQuiet` action, previous state off); it clears when quiet mode ends or monitoring stops. Edge cases: the flag lives in platform memory only, so it is lost when the baby process restarts (the line then reads the plain variant while quiet mode is still on); a manual re-enable after the rule ended gives the plain line, because no request changed it. The screen shows one line with the id `baby_silence`: `native.ui.baby.silence.on` (now the full sentence "Quiet mode is on. Calls and messages on this device stay silent until you stop monitoring.") or the new `native.ui.baby.silence.onByParent` ("Quiet mode turned on by the parent device. Calls and messages stay silent until monitoring stops."); `native.ui.baby.silence.everydayPhone` and the id `baby_silence_everyday` are removed. The web baby gets neither field nor line (owner answer H, 2026-12-04): a browser baby never reports quiet mode, so the line could not appear there.

- A: contract-only field, set by the platform from the `ApplyQuiet` action.
  - Pros: no protocol change; the baby is the only place that needs the fact.
  - Cons: "who turned it on" is decided in the platform, not the core; acceptable because it is presentation, not a safety decision. Tested at the DSL seam (the baby's contract state after a request through `TestPhones`).
- B: add `quiet_by_parent` to `device_status` on the wire.
  - Pros: the parent could show it too.
  - Cons: protocol change, vectors and traces, no reader. Discarded.
- Recommendation: A.

### D10 and D11 Caveat and next alarm

The caveat and the next-alarm line are rendering rules over `PeerStatusUi` (`nextAlarmMinutes`, already filled). Android shows them in `SilenceSheet` (`ParentMonitorSheets.kt`), the web parent under `parent_silence_state` (`ParentMonitorScreen.svelte`). Next-alarm copy is one key, `native.ui.silence.nextAlarm` ("Next alarm clock on it in {time}", owner answer I, 2026-12-04), and `{time}` is filled by a platform duration formatter (Android: locale-aware duration formatting such as `android.icu.text.MeasureFormat`; web: `Intl.DurationFormat` or the `Intl.NumberFormat` unit style), so units and word order follow the locale and no minutes-to-words logic is written by hand; 0 minutes (the coarsened under-8-minute case) reads "0 min". The core already rounds to 15 minutes and caps at 1440, so no exact alarm time is disclosed.

- A: Compose and Vitest tests over the real state of a `TestPhones` pair (no faked model).
  - Pros: no new contract surface; the tests still exercise the real chain up to the screen.
  - Cons: the seam is Compose, not the DSL; AGENTS.md section 4 and `spec-by-example.md` ask P0 scenarios for core, simulation or DSL. Flagged for the Critical Reviewer.
- B: a contract model `SilenceSheetUi` (status, caveat, next-alarm text key, apply visibility) computed in `platform`, so the DSL sees it.
  - Pros: DSL seam; the visibility logic (`canApply`, today in the UI) leaves the UI.
  - Cons: more contract surface for two constant lines; a mirrored web store.
- Recommendation: A for the caveat and next-alarm line; revisit B if the Critical Reviewer holds the seam rule.

### D16 Double alert

No code change: `baby_trusted` already sends the missed-events report and then the live event in one call. The tests pin the order, the tick and `rms`.

## Discarded alternatives

- Shared table of vectors in both mapping tests, mapping stays in Kotlin and TypeScript (the audit's recommendation): rejected by the owner (decision 15); two copies of a safety rule still drift.
- `silence` as a field of `LinkEvent::PeerStatus` (B of D15): bigger diff through traces for the same effect.
- State machine for the request in the core (B of D14): new events for a UI timer; revisit if a third client appears.
- `quiet_by_parent` on the wire (B of D12): protocol change without a reader.
- Fast failure when the baby answers `quiet_active` false (audit Q7): owner kept the timeout (decision 14).
- Two separate baby lines (status plus everyday phone): the duplicated text is the defect that decision 13 removes.
- Dropping the next-alarm field from the spec (audit Q4): the owner wants it shown.

## Left out

- The web baby line for quiet mode turned on by the parent (former slice 11, owner answer H, 2026-12-04): a browser baby never reports quiet mode, so there is nothing to show and no web `silenceByParent`.
- The `baby_trusted` hole: when a link becomes trusted the baby sends its status before the platform has reported one, so a native baby can briefly look like a web client to the parent. The answer guard does not close that path; a separate change decides it.

## Risks / Trade-offs

- **Open changes touch the same files.** `redesign-calm-ui` is almost done and its open tasks do not touch the silence sheet or the baby silence lines; `add-talk-back` and `alpha-field-test-feedback` add fields to `device_status.rs`, `UiContract.kt` and `models.ts`; `locales/en.json` is a merge hotspot. Slices 1 to 7 (core, bindings, mapping, request, noise) do not depend on those screens; slices 8 to 10 (sheet, web block, baby line) wait only for slices 1 and 6 and a rebase on main; merge hotspots are `locales/en.json`, `UiContract.kt` and `models.ts` (keep both sides). No requirement of this change is modified by another open change (checked against every `openspec/changes/*/specs/audio-monitoring/spec.md` on 2026-12-04).
- **Binding surface.** `ffi/api.txt`, `wasm/api.txt` and `core.d.ts` change; CI generates twice and compares hashes. Renovate's UniFFI pin is untouched.
- **Screenshots.** The baby screen and silence sheet baselines change (one line instead of two, new lines); re-record only in the pinned image.
- **Machine translation of 19 locales** for the changed and new keys (`machineTranslated`); `just gen` validates placeholders. The critical-key rule is not affected (none of these keys is tagged `critical`).
- **Parent shows a stale "pending" for up to 11 s** when the baby never reported a status; unchanged from today, 1 s longer.

## Critical review (Critical Reviewer perspective)

Done 2026-12-04 and 2026-12-06; the answers are folded into the decisions above.

1. D15 layering: the enum lives in `guardedsleep-core::protocol`; the façades export one `peer_silence` record function; the contract keeps its own `SilenceStatus` on both platforms (one-to-one map on Android, compile-time exhaustiveness check on the web); the UI never imports binding types.
2. Seam of D10 and D11: option A kept (Compose and Vitest over real `TestPhones` state); `silenceByParent` is tested at the DSL seam.
3. Web half of decision 12: dropped by the owner (answer H); the web baby gets no field and no line.
4. Decision 14 without a first platform status: no answer (flag `platform_status_seen`), the parent fails at 11 s; at most one answer per tick.
5. Decision 16: slice 5 is DSL only and counts sound starts in `RecordingSink`, so "double alert" is two items and one sound.
6. Locales: 19 `machineTranslated` locales, no review needed; the next-alarm sentence is one key with a `{time}` placeholder, so the 19 translations carry no number words.
7. Accepted request with an unchanged state: `QuietApplied` clears `last_sent_status`, so every accepted or dropped request produces a status, at most one per `now` value (review C1).
8. D15 façade: `peer_silence` and `PeerSilence` are public in `guardedsleep-core` (optional `tsify` derive); `ffi` and `wasm` only wrap them; the table tests call the public functions (review C2).
9. "Tick" means "the same `now` value" for the once-per-tick rule (I1).
10. Scenario wording follows the gate state, not durations; the example map keeps the numbers as an illustration of the current gate, so `alpha-field-test-feedback` stays free to change them (I3). "Both stay" means both visible in the parent state, plus one requested alarm sound (I4); the snoozed half is a DSL step in task 5.1 (I5); the parent half of "Silence lost during the night" is a DSL step in task 6.1 in the same tick (I6).
11. The eight silence-derivation scenarios assert the core value and the state the parent shows; the exact copy and buttons are carried by the existing Compose (`MonitorAlertTests.kt`) and Vitest (`parent-view.test.ts`) rendering tests, one per state (I2, owner answer F2 = A). The `baby_trusted` hole is a backlog `IDEA` (`docs/backlog.md`, audio-monitoring; task 0.6) (I7).

## ATDD alignment review (`059-design-atdd`)

Done 2026-12-06 (task 0.4). First pass: `changes-requested` (partial: silence rendering halves, snoozed sound, silence-lost parent half, link-down core test; ambiguous: tick, noise timings, "both stay", `peer_silence` surface). Every finding was answered in the specs, this design and `tasks.md` (items 7 to 11 above; owner answers F2 = A, I5 = A, I7 = A). After the edits no partial, missing, ambiguous, absent or divergent finding is open: outcome **`ready`**. Task 11.3 repeats the review on the finished change.

Task 11.3 on the finished change (2026-12-06): two passes. The first found partial test strength (outage noise in one step, request while the link is down, parent copy, "in that tick", request before the first platform status); f3c3d97c tightened those tests. The second found four more (failure half of the request before the first platform status, a recovery that did not prove a new attempt, the web failed window, stray markers); abbcc7b7 tightened them. The scenarios stayed unchanged. Core events carry no timestamps, so "same tick" is asserted as the same 100 ms step in the core and the same virtual-time step on Android. One owner question stays open: the requirement sentence that the parent never turns quiet mode off has no scenario.
