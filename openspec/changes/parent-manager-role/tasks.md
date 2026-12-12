# Tasks

Draft: do not start before the owner confirmed the example map. Briefs for the `implementer` sub-agent. This change is built first (stacked under `parent-invites-parent`). Safety logic only in the Rust core; the platform relays and deletes what the core says; copy only in `locales/*.json`; stable `testTag` ids.

## 1. Slice: ten saved parents, waves, stable ids (pairing: several-parents-on-one-baby-unit, new-pairing-never-replaces-a-saved-one-failure; link-supervision: ten-saved-one-mailbox, nobody-answers; device-setup: baby-device-full)

Scenarios: `pairing/several-parents-on-one-baby-unit`, `pairing/new-pairing-never-replaces-a-saved-one-failure`, `link-supervision/ten-saved-one-mailbox`, `link-supervision/nobody-answers`, `device-setup/baby-device-full`

- [x] 1.1 Red: core and simulation scenario with 10 saved pairings, waves of 5; a relay/server test of 10 rooms from one address in waves; Kotlin DSL "10 of 10 saved".
- [x] 1.2 Green: constants, wave opening in the hub, stable `LinkId` per pairing on the baby platform (not positions), `ffi`/`wasm` snapshots, copy.
- [x] 1.3 Commit with the test green

## 2. Slice: the permission lives on the baby device (parent-manager: grant-on-the-baby-device, first-parent-on-an-empty-list, last-manager-forgotten, parent-tries-to-grant-itself, revoked-during-use; pairing: forget-removes-the-permission, flag-stays-off-the-wire; device-setup: switch-while-monitoring, label)

Scenarios: `parent-manager/grant-on-the-baby-device`, `parent-manager/first-parent-on-an-empty-list`, `parent-manager/last-manager-forgotten`, `parent-manager/parent-tries-to-grant-itself-attack`, `parent-manager/revoked-during-use-failure`, `pairing/forget-removes-the-permission`, `pairing/flag-stays-off-the-wire-failure-guard`, `device-setup/switch-while-monitoring`, `device-setup/label`

- [x] 2.1 Red: core and DSL tests: flag in the pairing record and `LinkConfig`, default rule, hub input that changes a running link, no parent message changes it.
- [x] 2.2 Green: core, baby parent-list switch, copy.
- [x] 2.3 Commit with the test green

## 3. Slice: a manager removes an offline non-manager (parent-manager: remove-a-parent-device-that-is-offline, dad-is-listening-failure, remove-a-manager-failure, not-a-manager-failure, request-without-the-parent-secret-attack, pause-set-by-the-removed-parent, slot-is-free, removal-loop-attack; pairing: names-on-the-manage-places-screen; link-supervision: removal-does-not-touch-running-links-failure-guard)

Scenarios: `parent-manager/remove-a-parent-device-that-is-offline`, `parent-manager/dad-is-listening-failure`, `parent-manager/remove-a-manager-failure`, `parent-manager/not-a-manager-failure`, `parent-manager/request-without-the-parent-secret-attack`, `parent-manager/pause-set-by-the-removed-parent`, `parent-manager/slot-is-free`, `parent-manager/removal-loop-attack`, `pairing/names-on-the-manage-places-screen`, `link-supervision/removal-does-not-touch-running-links-failure-guard`

- [x] 3.1 Red: simulation scenario and core test: authorisation, not-connected rule, shared budget of 3, claim and grace refusal, pause end, running links untouched.
- [x] 3.2 Green: `remove_parent`, list messages, hub input, platform deletes the pairing the core names.
- [x] 3.3 Commit with the test green

## 4. Slice: tombstone and the removed device (parent-manager: delivered, expires, not-a-saved-parent-not-a-place, forged-removed-notice, offline-when-removed, app-was-off, baby-unit-never-reached; pairing: tombstone-is-purged; link-supervision: tombstone-answers-once, no-place-no-audio; connection-status: card-after-removal, calm-hint)

- [x] 4.1 Red: core and simulation: authenticated outcome through the refusal phase with the existing places-full tag (check no new info string), 30-day expiry as a core input, purge, canary scan, 24 h unreachable timer.
- [x] 4.2 Green: tombstone state and storage, parent state, Android card and one notification, web card, `locales/*.json` (critical keys for the card and the hint).
      Done: core hub tombstone lifecycle, sim scenario `removed-device-learns-it-was-removed`, web card, Android parent card and notification with the atomic delete, the Android baby tombstone store (`TombstoneStore`: one sealed no-backup record per tombstone, cap 10, fed to the hub as `removed_at_s` seats at start, purged on `TombstoneEnded`) and the parent's bare "removed" marker that keeps the card across a restart until OK.
      Open: no journey writes `ParentMonitorState.removed` before the "Manage places" screen (slice 5), so its writer-allowlist entry stays; RemovedDeviceTest covers it at platform level.
      Scenarios: parent-manager/delivered (sim, web, Android model), pairing/tombstone-is-purged, link-supervision/tombstone-answers-once.
- [x] 4.3 Commit with the test green

## 5. Slice: manage places on the device, unlocked only (parent-manager: looking-at-the-places, empty-device-name, dialog-text, unlock-first, no-screen-lock-set, dad's-phone-is-dark, old-baby-unit)

- [ ] 5.1 Red: Kotlin acceptance DSL and Compose tests: list, confirm dialog, call-time unlock (shared lock port with `parent-invites-parent`), secure-lock check, notices, capability bit.
- [ ] 5.2 Green: `ui-contract` models, "Manage places" screen, gating.
- [ ] 5.3 Commit with the test green

## 6. Close

- [ ] 6.1 `just mutants` on the changed Rust, `just lint`, `just test-affected`, `just spec-check`, `just code-health --changed`, once after the last slice; emulator gate once for the keyguard.
- [ ] 6.2 Sync AGENTS.md §9 (Multi-parent row: manager role, 10 saved), the glossary `openspec/glossary/parent-manager.md` and the DSL verbs.
