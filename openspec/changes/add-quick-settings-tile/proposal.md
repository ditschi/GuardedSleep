# Proposal

## Why

To pause noise alerts while settling the child, or to see at a glance whether the link is up, a parent today unlocks the phone and opens the app. A tile in Android's Quick Settings does both from the notification shade (owner, 2026-12-05: status plus Pause, only if it is little effort). The change adds no safety logic and touches no architecture, security model or core concept: the tile renders contract models and sends the existing Pause input of `rework-noise-alerting`.

## What Changes

- **Quick Settings tile "GuardedSleep"** on the Android parent device: its subtitle shows the connection state in the plain status words of the app (connected, connecting, no connection) and, while a pause runs, its end time; its state is active while monitoring and unavailable when no parent session runs.
- **Tap:** starts a 10-minute pause of noise alerts, the same Pause as on the alert screen and in the notification (same Undo, same rules: quiet end, breakthrough, link loss ends it); a tap during a pause opens the app at the pause banner, where the parent changes or ends it. On the lock screen the tap asks to unlock first.
- **No other function:** no preset switch (a risky preset needs its warning, which does not fit a tile), no Listen, no start or stop of monitoring.
- **Copy and test id** in all locales; the tile label is the app name.

**Tier:** T0 (alpha), applied after `rework-noise-alerting` (Pause).

**Out of scope:** the baby device (it shows no status beyond its kiosk indicator); a home screen widget; a Wear OS tile; the web client.

**Persona impact** (`docs/concept/personas.md`): serves **B (daily home)**, who pauses while settling the child every evening; **A** gains a quick status check; **C** is not affected. Trade-off: a pause is one swipe away, so a tap by mistake is possible; Undo and the pause banner cover it.

## Capabilities

### New Capabilities

### Modified Capabilities

- `parent-alerts`: Pause can also be started from the Quick Settings tile, which shows the connection state and the pause end.

## Impact

- Android `platform`: a `TileService` that reads the contract models through the existing controller and sends the Pause input; manifest entry with `BIND_QUICK_SETTINGS_TILE`. `app`: nothing beyond the strings.
- `locales/*.json`; one stable test id.
- No core, binding or web change.
