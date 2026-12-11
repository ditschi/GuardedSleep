# Tasks

Draft: do not start before the owner confirmed the example map and answered its questions. Briefs for the `implementer` sub-agent. Same workflow and layer rules as `parent-invites-parent`; this change is built first (stacked under it). Safety logic only in the Rust core; the platform relays and deletes what the core says; copy only in `locales/*.json`; stable `testTag` ids.

## 1. Slice: the permission lives on the baby device (parent-manager: grant-on-the-baby-device, first-parent-on-a-fresh-baby-device, parent-tries-to-grant-itself; pairing: forget-removes-the-permission, flag-stays-off-the-wire; device-setup: switch-while-monitoring, label)

- [ ] 1.1 Red: core and DSL tests: flag in the pairing record and `LinkConfig`, default for the first parent, no parent message changes it.
- [ ] 1.2 Green: core, `ffi`/`wasm` snapshots, baby parent-list switch, copy.
- [ ] 1.3 Commit with the test green

## 2. Slice: a manager removes a non-manager (parent-manager: remove-a-parent-that-is-not-connected, remove-a-connected-parent, remove-a-manager, not-a-manager, request-without-the-parent-secret, removal-loop; link-supervision: claim-of-the-removed-parent, place-free-at-once)

- [ ] 2.1 Red: simulation scenario and core test: authorisation, limit 3, authenticated refusal, claim end, place free.
- [ ] 2.2 Green: `remove_parent`, list messages, hub input, platform deletes the pairing the core names.
- [ ] 2.3 Commit with the test green

## 3. Slice: the removed device is told (parent-manager: dad-is-connected, forged-removal-notice, notices-after-a-removal)

- [ ] 3.1 Red: core and simulation: authenticated notice, offline device told at next attempt, no alarm, canary scan.
- [ ] 3.2 Green: `removed_by_manager`, parent state, web and Android notice, `locales/*.json` (critical key for the removed-device line).
- [ ] 3.3 Commit with the test green

## 4. Slice: manage places on the device, unlocked only (parent-manager: looking-at-the-places, confirm-dialog, locked-phone)

- [ ] 4.1 Red: Kotlin acceptance DSL and Compose tests: list, confirm dialog (equal buttons, no undo text), unlock rule (shared lock port with `parent-invites-parent`).
- [ ] 4.2 Green: `ui-contract` models, "Manage places" screen, gating.
- [ ] 4.3 Commit with the test green

## 5. Slice: free a place from places full (parent-manager: grandma-frees-a-place, waiting-too-long, non-manager; link-supervision: silent-session, session-ends; connection-status: manager-sees-the-action, not-a-manager)

- [ ] 5.1 Red: simulation and DSL: management-only session carries no audio or alert, 2-minute close, "Connect" after a removal.
- [ ] 5.2 Green: hub state, places-full notice action.
- [ ] 5.3 Commit with the test green

## 6. Close

- [ ] 6.1 `just mutants` on the changed Rust, `just lint`, `just test-affected`, `just spec-check`, `just code-health --changed`, once after the last slice; emulator gate once for the keyguard.
- [ ] 6.2 Sync AGENTS.md §9 (Multi-parent row: manager role), the glossary `openspec/glossary/parent-manager.md` and the DSL verbs.
