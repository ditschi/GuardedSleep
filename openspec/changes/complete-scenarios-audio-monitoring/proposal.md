# Proposal

## Why

The `audio-monitoring` spec is P0. An audit (2026-12-04) of the three requirements that no other open change touches ("Ongoing noise when the link comes up", "Silence status on the parent", "Remote silence request") found that none of their scenarios carries a `spec:` marker, that 22 behaviours have no scenario (failure and boundary cases, concrete values), and that spec and code differ in ten places. The owner decided every difference on 2026-12-04 (`example-map.md`, rules R-A to R-C, decisions 10 to 16). This change completes the scenarios from those decisions and backfills markers, so `just spec-check` enforces these three requirements.

Two decisions change behaviour in more than wording and one moves logic between layers: the silence mapping (a safety signal, "this phone may ring") moves from two hand-kept copies in Kotlin and TypeScript into the Rust core, which changes the binding surface (`ffi` and `wasm` snapshots) and is an architecture change; the baby now answers every silence request, which changes the core's quiet-request handling and the parent's timeout. The Critical Reviewer role applies (AGENTS.md section 6; `design.md`, "Critical review").

The other requirements of `audio-monitoring` are left out on purpose: `alpha-field-test-feedback`, `add-talk-back`, `quiet-link-no-rtp`, `redesign-calm-ui` and `add-room-activity` modify them, so their scenarios are completed after those changes are archived.

## What Changes

- "Ongoing noise when the link comes up": "at once" means the same tick, after the missed-events report; the report and the live noise event both reach the parent (decision 16). Six scenarios whose loud state is the gate's `is_loud()`, driven with the existing `noise.rs` helpers (no assumed timings, so they survive the sliding-window gate of `alpha-field-test-feedback`), including noise that stops before the link comes up and a snoozed parent.
- "Silence status on the parent": the silence value (`silent`, `screen_may_light`, `may_buzz`, `may_ring`, `no_access`, `unknown`) is computed once, in the Rust core, from `DeviceStatus` (decision 15); the Kotlin `SilenceMapping` and the TypeScript `silenceOf` and `isWebClient` are deleted. The caveat "Alarm clocks and emergency alerts on it can still ring." is shown in every state on Android and web (decision 10), and the silence sheet shows the time to the next alarm clock (decision 11). Eleven scenarios.
- "Remote silence request": the baby answers every request with its current state, also one it does not accept; the parent's timeout is the core's rate window plus 1 s (11 s), exported by the core, with no own number in Kotlin or TypeScript (decision 14). The baby screen shows that the parent turned quiet mode on (new contract field `silenceByParent`, Android only; decision 12, owner answer H) in one line that also carries the "calls and messages stay silent" sentence; the condition "when the baby phone is also someone's everyday phone" is dropped (decision 13). The baby sends no answer before its platform's first status, and at most one per tick. Eleven scenarios.
- New English copy (`locales/en.json`, 19 other locales `machineTranslated`): changed `native.ui.silence.alarmsStillRing`, one new key `native.ui.silence.nextAlarm` ("Next alarm clock on it in {time}", `{time}` from a platform duration formatter), new `native.ui.baby.silence.onByParent` ("Quiet mode turned on by the parent device. Calls and messages stay silent until monitoring stops."); `native.ui.baby.silence.everydayPhone` is merged into `native.ui.baby.silence.on` and removed.
- Core: one façade function `peer_silence` (a record of silence value and web-client flag) and the request window exported through `ffi` and `wasm` (API snapshots change); `DeviceStatus` and the wire protocol do not change.
- Existing tests that already prove a scenario get `spec: audio-monitoring/<slug>` markers; missing tests are written at the core, simulation, acceptance DSL, Compose and Vitest seams. The change sets `x-spec-check: enforce`.

Tier: T0 (alpha). Out of scope: the requirements named above as touched by other changes, any new protocol message, a fast-failure path for silence requests (the timeout stays), a web baby that can apply quiet mode (a browser cannot read or set Do Not Disturb), a web baby line for quiet mode turned on by the parent.

Persona impact: serves the night-time parent (never be surprised by a ringing baby phone: the caveat and the next alarm explain why) and the baby-phone owner (the baby screen says who turned quiet mode on); trades off nothing, apart from one more line of copy on the silence sheet.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `audio-monitoring`: requirements "Ongoing noise when the link comes up", "Silence status on the parent" and "Remote silence request" are rewritten with concrete scenarios and the owner decisions above.

## Impact

Rust: `crates/guardedsleep-core` (new `silence_status`, request window, quiet-request answer; tests), `crates/guardedsleep-ffi` and `crates/guardedsleep-wasm` (exports, `api.txt`, `packages/core-wasm/api/core.d.ts`). Android: `apps/android/platform` (delete `silence/SilenceMapping.kt`, call the core; `SilenceRequestState`; `BabySilence`, `BabyModel`), `apps/android/ui-contract` (`BabyMonitorState.silenceByParent`), `apps/android/app` (silence sheet, baby screen), screenshot baselines (pinned image only). Web: `apps/web/src/lib/platform/status-mapping.ts`, `silence-request.ts`, `screens/ParentMonitorScreen.svelte` (the web baby screen and contract are not touched). `locales/*.json`, `openspec/glossary.md` (new acceptance terms).
