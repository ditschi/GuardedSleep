# Proposal

## Why

At night the parent picks up the locked phone to check that monitoring still runs. Today a tap shows the system lock screen: the ongoing notification says only "connected", and the noise level, a running pause, the gentle window and the baby battery need an unlock first (owner, 2026-12-10, Pixel; backlog `IDEA` "Monitor status without unlocking"). A fingerprint or PIN at 3 AM is enough friction that the parent stops checking, or reaches for the phone light. The same applies to the baby phone: a parent standing at the cot cannot see whether it listens without unlocking it.

This changes the security model: the lock screen stops being the boundary for two parent actions. Pause (noise alerts muted for a while) and push-to-talk (a voice in the nursery) become usable by anyone holding the locked parent phone while monitoring (owner decision, 2026-12-11). The Security Architect and Critical Reviewer roles apply (AGENTS.md §6).

## What Changes

- **Monitor over the lock screen (Android, parent and baby).** While a monitoring session runs, waking the phone shows a GuardedSleep status screen over the keyguard instead of the system lock screen. A swipe or Back leaves it for the system lock screen; after the session ends the phone shows the normal lock screen again.
- **Parent lock-screen status** shows the connection state in plain words, the live noise level, a running pause with its end time, the gentle window, the after-talk listen countdown, and the baby battery with its low-battery warning.
- **Parent actions without unlocking:** start or end a noise-alert pause, and push-to-talk (within all existing talk-back limits). Every other action (stop monitoring, settings, home, saved connections, pairing, alert-output setup) asks the system to unlock first and continues after the unlock.
- **Baby lock-screen status** shows that it listens, how many parents are connected, its own battery and charging state, in the baby screen's dim style. Stop and every other action ask to unlock first.
- **No names on the lock screen.** The status never shows a connection, device or room name, an address or a fingerprint (existing `pairing` rule, now with a lock-screen scenario for the new screen).

Out of scope: the web client (a browser cannot draw over the lock screen), a lock-screen widget or a richer ongoing notification, other actions without unlocking, any change to the alert screen (it already shows over the lock screen), an in-app PIN (`DEFERRED`, AGENTS.md §9).

Tier: **T0** (alpha).

## Capabilities

### New Capabilities

- `lock-screen-status`: what the parent and baby devices show over the lock screen while monitoring, which actions work there without an unlock, which ask for one, and when the screen appears and goes away.

### Modified Capabilities

- `pairing`: the rule that a connection name never appears on the lock screen gains a scenario for the lock-screen status.
- `talk-back`: "Push-to-talk" offers the talk button "while the link is connected and the device is unlocked"; it becomes "unlocked, or on the lock-screen status". The other start conditions (trusted pinned link, deliberate hold, limits) are unchanged.
- `parent-alerts`: a pause may start from the lock-screen status without an unlock, which the Quick Settings tile still does not allow (the tile keeps "asks to unlock first").
- `device-setup`: "Baby kiosk" also shows over the system lock screen while the baby monitors, and there shows the number of connected parents instead of a parent device name.

## Impact

- Android `app`: a lock-screen status destination (show-when-locked while a session runs, turn-screen-on off), unlock requests (`KeyguardManager.requestDismissKeyguard`) on every other action; `platform` exposes whether a session runs; contract models already carry the shown state (`UiContract.kt`).
- No Rust core, binding or web change; no new dependency. New copy in `locales/*.json` (unlock hints, baby status lines).
- Tests: Robolectric/Roborazzi for both screens and the unlock routing; a Maestro flow in the emulator gate that locks the emulator and checks the status over the keyguard.
- Persona impact: serves Persona B (nightly checks on the parent's main phone) and Persona C (the baby phone at the cot). Trades off privacy against a stranger holding the parent phone: they can see the status, pause noise alerts and talk to the baby, but cannot stop monitoring, read names or change settings. The connection alarm and fault alarms are never silenced by a pause.
