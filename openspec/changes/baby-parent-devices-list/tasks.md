# Tasks

Briefs for the `implementer` sub-agent. Each slice starts with a red test at the seam of the example map, carries `// spec: <capability>/<scenario-slug>`, and the implementer stops after the red test; the planner confirms solid red before the green step.

- **Layer rules:** status logic only in the Rust core (`hub`); the platform maps contract models; the UI renders `ui-contract` only; copy only in `locales/*.json` (no critical keys); no new dependency.
- **Stack:** on `fix/baby-manage-parents-entry` (the Parent devices entry), or `main` once it merged. Overlap check against open PRs before the start (AGENTS.md §10.3).

## 1. Slice: core status per parent device (link-supervision: both-parents-connected, dad-drops-past-his-grace-period, last-parent-away, probe-is-not-allowed-failure-guard)

- [ ] 1.1 Red: hub unit tests and one `gs-scenario` (two parents, Dad down at 22:00 past grace, probe at 22:06, last parent away) for `HubLinkState` `Recovering`, `Released` during a probe, `PlacesFull` for Grandma.
- [ ] 1.2 Green: `HubLinkState::{Allowed, PlacesFull}`, probe reported as `Released` (`hub/mod.rs` `emit_status`, `hub/grace.rs`); ffi/wasm mirrors; `just api-snapshot`.
- [ ] 1.3 Commit with the tests green

## 2. Slice: Allow (link-supervision: dad-is-allowed-back, allowed-window-ends-unused, allow-opens-every-released-device, allow-on-the-baby-unit-is-not-a-parent-rejoin, nothing-to-tap-that-disconnects-failure-guard)

- [ ] 2.1 Red: core tests for `Allowed { until }` on every released link and the rejoin count; Kotlin acceptance DSL (`AcceptanceLinkSupervision.kt`: baby taps Allow on a row, parent connects at 22:11; window ends at 22:12).
- [ ] 2.2 Green: core state; `BabyModel` maps statuses into a `ParentDeviceUi` list in `BabyMonitorState`; rows in `ManageParentsScreen` with the sentence and "Allow" only on `Released`.
- [ ] 2.3 Commit with the tests green

## 3. Slice: list rows (link-supervision: removed-and-pending-devices-stay-off-the-list)

- [ ] 3.1 Red/green: core test (tombstone and pending link absent from `links`) plus a Robolectric row test; Roborazzi baselines in the pinned image only.
- [ ] 3.2 Commit with the tests green

## 4. Slice: names and the join button (pairing: every-connected-name, nobody-connected, no-names-over-the-lock-screen-failure-guard, join-button-gone-from-the-baby-unit)

- [ ] 4.1 Red: Kotlin acceptance DSL for "Connected: Mum's phone, Dad's phone" and after release; Robolectric for no `baby_let_another_join` and the over-lock count.
- [ ] 4.2 Green: `connectedNames` replaces `parentName` (design D4); remove the baby join button and its key use; rename the entry label (D5).
- [ ] 4.3 Commit with the tests green

## 5. Slice: parent hint (connection-status: hint-with-the-prompt, no-hint-before-the-prompt)

- [ ] 5.1 Red: Kotlin acceptance DSL, parent offline from 22:00, hint absent at 22:04, present at 22:05.
- [ ] 5.2 Green: line in the prompt card and troubleshooter; locale key.
- [ ] 5.3 Commit with the tests green

## 6. Close

- [ ] 6.1 Glossary rows (`openspec/glossary/link-supervision.md`, `pairing.md`, `connection-status.md`) for the new DSL verbs
- [ ] 6.2 `just spec-check`, `just mutants`, `just lint`, `just test`
