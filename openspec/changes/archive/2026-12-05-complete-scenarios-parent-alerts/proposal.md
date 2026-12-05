# Proposal

## Why

The `parent-alerts` spec is P0, but the audit of 2026-12-03 found that none of its scenarios carries a `spec:` marker, that several requirements have a single happy-path scenario, and that code and spec differ in places: the parent app keeps its own 120 s join window next to the core's end-of-event rule, and the gain ceiling is worded as "system alarm volume stays the ceiling" while the code allows 0 to 200 %. On 2026-12-04 the owner decided each divergence and answered the open questions (`example-map.md`). This change writes the confirmed, uncontested examples as scenarios and fixes the code where the owner decided so.

On 2026-12-04 the owner also decided to redesign how parents quiet alerts, alert styles and escalation. Everything that redesign touches (stop, pause and snooze behaviour, alert style, escalation) moved to the new change `rework-noise-alerting`; `design.md` "Left out" lists each moved item.

This change alters a core concept: **one end-of-event rule lives in the Rust core and the Android-only join window is dropped** (decision 3). The Critical Reviewer role applies (AGENTS.md section 6); `design.md` carries the open question.

## What Changes

- **One end-of-event rule in the core** (decision 3): the core tells the platform whether an alert starts or continues an event and when the event ends; `NoiseTracker` and its join window (`NOISE_EVENT_JOIN_MS`) go, on Android and web. Noise at or after 2 minutes of quiet starts a new event with a full alert.
- **Gain** (decision 4): the spec says "system volume as base plus 0 to 200 %"; a gain-0 scenario is added. "Alert output" and gain are stored per parent device and apply live (decision 9).
- **Process kill and reboot** (decision 7): the system restarts the monitoring service from the stored pairing and the notification returns; nothing starts after a reboot in alpha. A test pins both.
- **Silent mode and Do Not Disturb** (answer G): tests pin that the alert channels bypass Do Not Disturb and that the ringer mode is never changed.
- Existing tests that already prove a scenario get `spec: parent-alerts/<slug>` markers; missing tests are written at the core, DSL or K-platform (Robolectric/JUnit) seam, and Vitest for the web parent model.

Tier: T0 (alpha). Out of scope: stop, pause, alert style and escalation (`rework-noise-alerting`), and requirements that another open change modifies (`redesign-calm-ui`, `alpha-field-test-feedback`, `add-talk-back`, `multi-parent-pairings`): "Noise alert chain", "Test alert", "Readiness check", "Baby battery warnings", and the speaker-only scenario (`alpha-field-test-feedback` 6.8). A DND-bypass readiness item is a `Readiness check` matter and stays with that change. `audio-monitoring` gets its own change.

Persona impact: serves the parent who sleeps through a silent phone (a new event always gets a full alert); trades off a parent who relied on the quiet continuation of an event 2 to 4 minutes after it ended (that noise now alerts fully).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `parent-alerts`: "Noise event lifecycle", "Alert output and gain", "Silent mode and Do Not Disturb" and "Monitoring visibility without push services" get scenarios and sharper text; new requirements "Alert settings apply live and per device" and "One end-of-event rule in the core".

## Impact

Core: `crates/guardedsleep-core/src/link/noise_event.rs`, `event.rs` (binding surface: `crates/guardedsleep-ffi/api.txt`, `guardedsleep-wasm/api.txt`, `packages/core-wasm/api/core.d.ts`), tests under `crates/guardedsleep-core/src/link/tests` and `guardedsleep-sim/scenarios`. Android: `ParentModel.kt`, `NoiseTracker.kt` (removed), `MonitorService`, tests in `apps/android/platform/src/test`. Web: `apps/web/src/lib/platform/parent-model.ts`, `noise-tracker.ts`. `openspec/glossary.md` for new DSL verbs.
