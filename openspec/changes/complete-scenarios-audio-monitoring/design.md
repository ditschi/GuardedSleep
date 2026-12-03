# Design

## Context

The audit of 2026-12-04 covered the three requirements of `audio-monitoring` that no open change modifies (`example-map.md`, rules R-A, R-B1, R-B2, R-C; owner decisions 10 to 16). Most scenarios sharpen values that existing tests nearly prove (markers and small assertions). Four decisions change code:

- **Decision 15** moves the silence mapping into the Rust core. Today `apps/android/platform/.../silence/SilenceMapping.kt` and `apps/web/src/lib/platform/status-mapping.ts` (`silenceOf`, `isWebClient`) hold the same rules, hand-kept; "this phone may ring" is a safety signal and AGENTS.md section 5.1 puts safety logic once in the core.
- **Decision 14** makes the baby answer every silence request and takes the parent's timeout from the core (`QUIET_RATE_MS` 10 000 ms plus 1 000 ms). Today a request dropped by the rate limit gets no answer (`peer_messages.rs` `on_quiet_request`), and Kotlin (`SilenceRequestState.TIMEOUT_MS`) and TypeScript (`SILENCE_TIMEOUT_MS`) each hold 10 000.
- **Decisions 10, 11, 12, 13** are UI and copy: caveat always, next-alarm line, a `silenceByParent` contract field, one baby line instead of two.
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
- A web baby that can apply quiet mode: a browser cannot read or set Do Not Disturb.

## Decisions

### D15 Silence mapping in the core

The core gets `enum SilenceStatus { Silent, ScreenMayLight, MayBuzz, MayRing, NoAccess, Unknown }` (snake_case on the wire of the TS types, like `Ringer` and `Dnd`, with the optional `tsify` derive) and two pure functions over `DeviceStatus`: `silence_status(Option<&DeviceStatus>) -> SilenceStatus` and `is_web_client(&DeviceStatus) -> bool`, with the rules of today's copies (own rule wins; web client is `unknown`; the user's Do Not Disturb or a silent ringer gives `screen_may_light`; vibrate gives `may_buzz`; normal gives `may_ring`; either of those without access gives `no_access`). `ffi` exports them (UniFFI, enum as a remote type next to `Ringer` in `remote_types.rs`), `wasm` exports them (`silenceStatus`, JSON in and out like the existing exports). Kotlin `SilenceMapping.peerStatus` and TypeScript `peerStatusOf` call them; `SilenceMapping.silence`, `SilenceMapping.isWebClient`, `silenceOf` and `isWebClient` are deleted. The core emits an enum, never prose; the clients map it to catalogue keys.

- A: pure functions in the core, exported through `ffi` and `wasm` (owner decision 15).
  - Pros: one copy of a safety rule; table test in Rust runs through every binding; the Kotlin `MappingTest` cases move, nothing is lost; no protocol change.
  - Cons: the binding surface grows (`ffi/api.txt`, `wasm/api.txt`, `core.d.ts` change); each client still needs a one-to-one enum map (`ui-contract` may not depend on the bindings).
- B: the core emits the value inside `LinkEvent::PeerStatus` so platforms call nothing.
  - Pros: cannot be forgotten by a platform.
  - Cons: changes an event that appears in traces and simulation output (regenerate, review by hand); a larger diff for the same effect. Discarded; see below.
- Recommendation: A.

Layering: the function lives in `guardedsleep-core` (sans-IO, no clocks, no binding attributes except the optional `tsify` feature), the bindings are façades, `platform` calls ffi and fills `PeerStatusUi`, the UI reads `PeerStatusUi.silence` as before. `ui-contract` keeps its own `SilenceStatus` (it depends on nothing); a single `when` in `platform` maps the binding enum to it, and TypeScript uses the generated type. Privacy: no new data leaves a device.

Migration is expand, then contract inside slices 1 and 2: the core function and exports first (red: core table test), the clients switch to it, the copies are deleted in the same slice so no second copy survives.

### D14 The baby answers every request; the window comes from the core

`on_quiet_request` today pushes `ApplyQuiet` only when due and stays silent otherwise. New: when not due, the baby re-sends its current status (the same path `baby_trusted` uses: clear `last_sent_status`, `flush_status`), so the parent sees `quiet_active` and the request ends at once instead of looking unanswered. If the platform has never reported a status there is nothing to send and the parent's window runs out, which is the right result. The core exports one constant, `SILENCE_REQUEST_WINDOW_MS = QUIET_RATE_MS + 1_000` (11 000 ms; the second tap after a failure lands after the baby's `>=` check, which removes the race D-AM-10), through `ffi` (`silence_request_window_ms()`) and `wasm` (`silenceRequestWindowMs`) like `min_noise_threshold`. `SilenceRequestState` (Kotlin) and `SilenceRequestTracker` (TypeScript) take it as a constructor argument; no literal 10 000 stays.

- A: export the constant (owner decision 14).
  - Pros: smallest change that removes the duplicate number; same pattern as `min_noise_threshold`.
  - Cons: the pending, applied and failed states stay in two languages.
- B: move the state machine into the core (new input, new event `QuietRequestState`).
  - Pros: one copy of the logic; the clients only render.
  - Cons: new events, traces and vectors; the logic is presentation with a timer, not safety. Discarded; see below.
- Recommendation: A.

### D12 and D13 The baby line

`BabyMonitorState` gets `silenceByParent: Boolean` (Kotlin) and `silenceByParent: boolean` (TypeScript `BabyMonitorState`). The baby platform sets it only when a request from the parent changed quiet mode from off to on (the `ApplyQuiet` action, previous state off); it clears when quiet mode ends or monitoring stops. The screen shows one line with the id `baby_silence`: `native.ui.baby.silence.on` (now the full sentence "Quiet mode is on. Calls and messages on this device stay silent until you stop monitoring.") or the new `native.ui.baby.silence.onByParent` ("The parent device turned on Quiet mode. Calls and messages on this device stay silent until you stop monitoring."); `native.ui.baby.silence.everydayPhone` and the id `baby_silence_everyday` are removed. The web baby gets the field and the line for contract parity (UI renders contract models only, web stores mirror the Android shape), although a browser baby never reports quiet mode today, so the line cannot appear there yet.

- A: contract-only field, set by the platform from the `ApplyQuiet` action.
  - Pros: no protocol change; the baby is the only place that needs the fact.
  - Cons: "who turned it on" is decided in the platform, not the core; acceptable because it is presentation, not a safety decision.
- B: add `quiet_by_parent` to `device_status` on the wire.
  - Pros: the parent could show it too.
  - Cons: protocol change, vectors and traces, no reader. Discarded.
- Recommendation: A.

### D10 and D11 Caveat and next alarm

The caveat and the next-alarm line are rendering rules over `PeerStatusUi` (`nextAlarmMinutes`, already filled). Android shows them in `SilenceSheet` (`ParentMonitorSheets.kt`), the web parent under `parent_silence_state` (`ParentMonitorScreen.svelte`). Next-alarm copy has four keys because the English sentence changes shape (`nextAlarmMin`, `nextAlarmHours`, `nextAlarmHoursMin`, `nextAlarmSoon` for the coarsened 0); the core already rounds to 15 minutes and caps at 1440, so no exact alarm time is disclosed.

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

## Risks / Trade-offs

- **Open changes touch the same files.** `redesign-calm-ui` rewrites the parent monitor, silence banner and baby screens (43 of 48 tasks done); `add-talk-back` and `alpha-field-test-feedback` add fields to `device_status.rs`, `UiContract.kt` and `models.ts`; `locales/en.json` is a merge hotspot. Slices 1 to 7 (core, bindings, mapping, request, noise) do not depend on those screens; slices 8 to 11 (sheet, baby line) are applied after `redesign-calm-ui` is archived, or rebased onto it, keeping both sides. No requirement of this change is modified by another open change (checked against every `openspec/changes/*/specs/audio-monitoring/spec.md` on 2026-12-04).
- **Binding surface.** `ffi/api.txt`, `wasm/api.txt` and `core.d.ts` change; CI generates twice and compares hashes. Renovate's UniFFI pin is untouched.
- **Screenshots.** The baby screen and silence sheet baselines change (one line instead of two, new lines); re-record only in the pinned image.
- **Machine translation of 19 locales** for the changed and new keys (`machineTranslated`); `just gen` validates placeholders. The critical-key rule is not affected (none of these keys is tagged `critical`).
- **Parent shows a stale "pending" for up to 11 s** when the baby never reported a status; unchanged from today, 1 s longer.

## Critical review (Critical Reviewer perspective)

Pending. Findings to answer before slice 1 starts:

1. Layering of D15: is the enum in `guardedsleep-core::protocol` plus remote-type export in `ffi` the right home, and is a second, contract-owned `SilenceStatus` in `ui-contract` acceptable, or should the contract use a generated one?
2. Seam of D10 and D11: a Compose test over real `TestPhones` state against the P0 rule (core, simulation or DSL); accept, or choose option B?
3. Web half of decision 12: a browser baby never reports quiet mode, so the web change is contract parity and a view test. Is that what the owner means?
4. Decision 14 when the baby never reported a status: no answer, parent fails at 11 s. Acceptable?
5. Decision 16: confirm in slice 5 that the missed-events notice is a notice and not a second alarm sound, so "double alert" means two items, not two sounds.
6. Removing `native.ui.baby.silence.everydayPhone` and changing `native.ui.baby.silence.on` changes copy in 19 machine-translated locales; any locale review needed?

## ATDD alignment review (`059-design-atdd`)

Pending (task 0.4).
