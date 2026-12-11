# Proposal

## Why

At night the parent picks up the locked phone to check that monitoring still runs. Today a tap shows the system lock screen, where the ongoing notification says only "connected". The noise level, a running pause, the gentle window and the baby battery all need an unlock first (owner, 2026-12-10, Pixel; backlog `IDEA` "Monitor status without unlocking"). A fingerprint or PIN at 3 AM is enough friction that the parent stops checking, or reaches for the phone light. The baby phone has the same problem: a parent standing at the cot cannot see whether it listens without unlocking it.

This changes the security model. The lock screen stops being the boundary for two parent actions: Pause (noise alerts muted for a while) and push-to-talk (a voice in the nursery). While monitoring runs, anyone holding the locked parent phone can use both (owner decision, 2026-12-11). The Security Architect and Critical Reviewer roles apply (AGENTS.md §6).

## What Changes

- **The normal monitor screen shows over the lock screen (Android, parent and baby).** While a monitoring session runs, waking the phone shows the same monitor screen as when it is unlocked (parent) or the baby kiosk, instead of the system lock screen. There is no separate status screen. A swipe or Back leads to the system lock screen. After the session ends, the phone shows the normal lock screen again.
- **No real names while locked.** Over the lock screen the parent monitor says "Baby device" instead of the connection name, and the baby kiosk shows "N parents connected" instead of the parent device name. The alert screen, which already shows over the lock screen, hides names the same way, and a sheet or dialog open at lock time closes. No address or fingerprint appears either (existing `pairing` rule, now with a scenario for these screens). Everything else is identical to the unlocked screen.
- **Parent actions without unlocking:** the 10 min Pause, "End pause", the undo of a pause, and push-to-talk (within all existing talk-back limits, also through the screen reader). Every other action asks the system to unlock first and continues after the unlock: Listen, other pause lengths, stop monitoring, the overflow menu, settings, banner actions, saved connections, pairing and alert-output setup.
- **Baby:** Stop and every other action on the kiosk ask to unlock first; the kiosk keeps its dim, silent style.

Out of scope:

- the web client (a browser cannot draw over the lock screen);
- a lock-screen widget or a richer ongoing notification;
- other actions without unlocking;
- any change to the alert screen other than hiding names;
- an in-app PIN (`DEFERRED`, AGENTS.md §9).

Tier: **T0** (alpha).

## Capabilities

### New Capabilities

- `lock-screen-status`: when the parent monitor and the baby kiosk show over the lock screen, what differs from the unlocked screen (names), which actions work there without an unlock and which ask for one.

### Modified Capabilities

- `pairing`: the rule that a connection name never appears on the lock screen gains a scenario for the monitor and kiosk over the lock screen.
- `talk-back`: "Push-to-talk" offers the talk button "while the link is connected and the device is unlocked"; that condition becomes "unlocked, or on the monitor over the lock screen". The "Locked parent device" failure scenario narrows to the system lock screen, and "Talk only while unlocked and in front" gains the same exception, screen-reader path included. The other start conditions (trusted pinned link, deliberate hold, limits) are unchanged.
- `device-setup`: a new requirement next to "Baby kiosk": the kiosk also shows over the system lock screen while the baby monitors, and there shows the number of connected parents instead of a parent device name.

`parent-alerts` is unchanged: the pause rules apply as they are, and the Quick Settings tile keeps "asks to unlock first".

## Impact

- Android `app`:
  - `MainActivity` shows over the keyguard (show-when-locked, no turn-screen-on) only while a session runs. A small manifest-declared show-when-locked entry activity takes the notification tap and forwards to it.
  - One "over the keyguard" state reaches the monitor, the kiosk and the alert screen. It hides names, closes open sheets, forces the monitor or kiosk as destination and routes every action outside the allowlist through `KeyguardManager.requestDismissKeyguard`.
- Android `platform`: the talk port `TalkGate.deviceUnlocked()` becomes `talkAllowed()`, so the app side can also allow talk on the monitor over the keyguard (today `ParentIntents` drops a talk while the keyguard is locked).
- No new screen, no Rust core, binding or web change, no new dependency.
- New copy in `locales/*.json`: the neutral monitored-device label, "N parents connected" and an unlock hint.
- Tests:
  - Robolectric acceptance tests for the locked state and the unlock routing.
  - A Maestro flow in the emulator gate that locks the emulator and checks the monitor over the keyguard.
- Persona impact: serves Persona B (nightly checks on the parent's main phone) and Persona C (the baby phone at the cot).
  - The trade-off is privacy against a stranger holding the parent phone. They can see the status, pause noise alerts and talk to the baby. They cannot stop monitoring, read names or change settings.
  - The connection alarm and fault alarms are never silenced by a pause.
