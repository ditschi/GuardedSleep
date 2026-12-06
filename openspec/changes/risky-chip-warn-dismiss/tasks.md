# Tasks

## 0. Preconditions

- [ ] 0.1 `rework-noise-alerting` is applied (the risky chip exists: `alert_risky_chip`). Verify on the base branch.

## 1. Slice (Android): Chip in warning colours, Dismiss hides the chip for the session, Chip returns at the next start, Chip returns after a switch back to a risky setting, Dismiss is never stored (failure)

- [x] 1.1 Red: Kotlin DSL test over `TestPhones` (dismiss verb with a glossary entry, stop and start) with markers `spec: parent-alerts/dismiss-hides-the-chip-for-the-session`, `chip-returns-at-the-next-start`, `chip-returns-after-a-switch-back-to-a-risky-setting`, `dismiss-is-never-stored-failure`; Compose test for the colours with `chip-in-warning-colours`.
- [x] 1.2 Green: D1 option A in `platform` and `UiContract.kt`, the chip in `AlertSettingViews.kt` with `SafetyColors`, the dismiss key in `locales/en.json` (not critical) and the other locales, `just gen`; Roborazzi baselines recorded in the pinned image.
- [ ] 1.3 Commit.

## 2. Slice (web): the same scenarios in the web client

- [ ] 2.1 Red: Vitest for the parent store and `RiskyChip.svelte` (`data-level="warn"`, dismiss, reset at start and on a setting change) with the same markers.
- [ ] 2.2 Green: store field and component.
- [ ] 2.3 Commit.

## 3. Closing checks

- [ ] 3.1 `just spec-check`, `just lint`, `just test` (background), `059-design-atdd` review.
