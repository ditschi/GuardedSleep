# Proposal

## Why

On the unlocked Android baby device, "Let another parent device join" usually does nothing and shows nothing: the core reopens only released links (`hub/grace.rs` `reopen_join`), so with one parent, or with no released link, the tap is a silent no-op. The baby screen also shows only the last parent name that pinned (`BabyModel.kt:209`), so with two parents one is hidden. Concept and reviews: [`docs/concept/baby-unit-parent-devices.md`](../../../docs/concept/baby-unit-parent-devices.md) (owner OK 2026-12-19, recommendations O1–O5; bugs B1, B2, B10, B11).

This is step 1 of three (concept §5.4), on an owner exception to the WIP limit (O5, 2026-12-19). It changes no security model, wire format or pairing rule; the Critical Reviewer applied to the concept as a whole.

## What Changes

- **Per-device status from the core.** For every saved parent the baby hub reports one status: connected, reconnecting by itself (inside its grace, or the last parent), not connected (released, can be allowed), allowed (in a rejoin window the user opened) or not connected because both places are taken. The probe does not count as "allowed".
- **The "Parent devices" list on the baby** (the entry the coordinator session adds, owner 2026-12-19) shows that status as one sentence per row; a released row has an "Allow" button that runs today's rejoin (every released link opens for 2 minutes). Rows without a possible action show no button.
- **Monitor screen:** "Connected: Mum's phone, Dad's phone" (every connected parent, not the last one), the "Let another parent device join" button is removed from the baby screen.
- **Parent side:** the not-connected help on a parent device gains one line pointing to "Parent devices → Allow" on the baby device.

Out of scope (later steps): adding a new parent device from the baby during monitoring (`baby-unit-invite`), forgetting a connected parent and replacing "Not my device" (`baby-forget-connected-parent`), the web baby (stays single-parent), any change to grace, windows, places or limits.

Tier: **T0** (alpha). Personas: serves the parent standing at the cot at night (`docs/concept/personas.md`); trades off nothing.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `link-supervision`: "Join window" scenario "Join from the baby device" names what the list shows; a new requirement "Parent device status on the baby unit" (the core status per saved parent).
- `pairing`: "Parent device shown on the baby unit" shows every connected parent's name.
- `connection-status`: the parent's not-connected help gains the hint to the baby device.

## Impact

- Rust core `hub`: a per-parent status in the hub's output (from the existing grace slots and the places-full outcome; no new timer). FFI/WASM API snapshots change.
- Android `platform`: maps the status into a contract list; `ui-contract`: `BabyMonitorState` carries a per-device list instead of `parentName`.
- Android `app`: rows of the Parent devices list, the connected line, the join button removed.
- `locales/*.json`: status sentences, "Allow", the connected line, the parent hint.
- Tests: core unit tests and a simulation scenario for the statuses; Kotlin acceptance DSL for the list and Allow; Robolectric/Roborazzi for the screens.
- Order and generated files: this change starts after PR #369 and after `one-quiet-rule`, then merges `origin/main` once; `just api-snapshot` regenerates `crates/guardedsleep-{ffi,wasm}/api.txt` and `packages/core-wasm/api/core.d.ts` (no hand merge). No conformance vector is added (the file has 492 bytes of room); if one is ever unavoidable it goes into a second vector file.
