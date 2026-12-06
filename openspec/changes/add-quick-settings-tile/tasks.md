# Tasks

## 0. Preconditions

- [x] 0.1 `rework-noise-alerting` is applied (Pause input and pause state in the core and in `ParentMonitorState`). Verify: `git log --oneline origin/main | grep rework-noise-alerting` and the pause banner test ids exist. Verified on origin/main (93095dcd).

## 1. Slice: Tile while connected, Tile during an outage, Tile during a pause, Tile without a parent session

- [x] 1.1 Red (implementer brief): JVM test in `apps/android/platform/src/test` for a pure mapping from `ParentMonitorState` and `AppState` to the tile model (state active or unavailable, subtitle key and pause end). Markers `spec: parent-alerts/tile-while-connected`, `tile-during-an-outage`, `tile-during-a-pause`, `tile-without-a-parent-session`. Layer: `platform`, no core change. Stop after red and report the failure output.
- [x] 1.2 Green: the mapping, catalogue keys in `locales/en.json` (and all locales via the usual translation step, none `critical`), `just gen`. Verify: the test passes.
- [x] 1.3 Commit with the test green.

## 2. Slice: Tap pauses for 10 minutes, Tap during a pause, Tap on the lock screen, Tap without a parent session

- [ ] 2.1 Red (implementer brief): Kotlin acceptance DSL over `TestPhones`: a tile tap verb sends the Pause input (pause until +10 min with Undo), opens the pause banner during a pause, starts nothing without a parent session; the locked case asserts that the pause start goes through the unlock wrapper. New DSL verbs get `openspec/glossary.md` entries. Markers for the four scenarios. Stop after red.
- [ ] 2.2 Green: `TileService` in `platform` (design D1–D3), manifest entry with `BIND_QUICK_SETTINGS_TILE`, icon from the existing notification icons, stable test id `qs_tile_pause`. Verify: the tests pass; manual check on the emulator that the tile appears and pauses.
- [ ] 2.3 Commit with the test green.

## 3. Closing checks

- [ ] 3.1 `just spec-check`, `just mutants` (no Rust change expected: report "no changed Rust"), `just lint`, `just test`.
