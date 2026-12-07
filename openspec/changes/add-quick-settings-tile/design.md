# Design

## Context

See proposal.md. Pause and its rules come from `rework-noise-alerting` (core-owned pause state, `StartPause`); the tile adds an entry point only. The Android `platform` module implements `AppController` and owns every component that talks to the system; `app` consumes contract models only (AGENTS.md section 5.1).

## Goals / Non-Goals

**Goals:** one tile that renders the existing parent state and sends the existing Pause input.

**Non-Goals:** any new pause rule, any core or binding change, a widget, a web or baby-device counterpart.

## Decisions

### D1 Where the tile lives

- A: a `TileService` in `platform`, reading `AppController.parent` and calling the same pause entry point as the monitor.
  - Pros: the platform already owns services and the controller; no new wiring through `app`; the tile cannot bypass core rules.
  - Cons: the tile text needs the localized catalogue in `platform` (already used by notifications).
- B: a `TileService` in `app`.
  - Pros: next to the other UI strings.
  - Cons: `app` would need a service and a path to the controller outside the Activity; breaks the "app only consumes models" rule.
- Recommendation: A.

### D2 State updates

- A: listen while the shade is open (`onStartListening`/`onStopListening`) and collect the parent state then; call `requestListeningState` when the state changes in the background.
  - Pros: no work while the shade is closed; Android's intended model.
  - Cons: the subtitle may lag one frame when the shade opens.
- B: an active tile updated on every state change.
  - Pros: always current.
  - Cons: wakes the system UI for every level change; needs the active-tile meta data.
- Recommendation: A.

### D3 Locked device

`unlockAndRun` wraps the pause start, so nothing is paused before unlock (owner, 2026-12-05). The pause end time shown in the subtitle uses the device's time format.

### D4 Opening the app

A tap that does not pause (during a pause, or without a parent session) only opens the app, with no destination extra: `MainActivity` already shows the parent monitor, which carries the pause banner, while a parent session monitors, and Home without one. One outcome (`OPEN_APP`) keeps the tile free of navigation logic (decided during apply, 2026-12-06).

## Privacy and security effect

None on the guardrails: the tile shows a connection word and a time, no device name and no level; it sends no data. The tile's subtitle is visible on the lock screen shade, which shows the same information as the persistent monitoring notification.

## Risks / Trade-offs

- [A pause by mistake from the shade] → Undo for 8 s (30 s with a screen reader) and the pause banner; unlock required on the lock screen.
- [OEM shades that hide subtitles] → the tile label and its active or unavailable state still tell whether monitoring runs.

## Discarded alternatives

- Preset quick switch on the tile: a risky preset needs its one-time warning, which a tile cannot show (proposal, owner 2026-12-05).
- Pause without unlock: faster, but anyone holding the locked phone could pause alerts (owner, 2026-12-05).
