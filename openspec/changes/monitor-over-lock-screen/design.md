# Design

## Context

See proposal.md for the motivation and the owner decisions; the specs carry the requirements.

What exists today:

- `MainActivity` is the only activity for the normal UI. `AlertActivity` already shows over the lock screen (`setShowWhenLocked`, `setTurnScreenOn`), so the alert path is proven.
- `AppGraph` already reads `KeyguardManager.isKeyguardLocked` for the Quick Settings tile (`PauseTileService` uses `unlockAndRun`).
- The ongoing notification (`StatusNotifier`) opens `MainActivity`.
- The parent monitor screen (`ParentMonitorScreen`) shows the monitored-device name (`monitor_monitored_name`) and has these action points:
  - Pause and "End pause" (`alert_pause_button`);
  - talk (`parent_talk`);
  - the overflow menu (`parent_overflow`: rename, test alert, Settings, Stop);
  - Back to Home.
- The baby kiosk (`BabyKioskScreen`) shows the parent device name (`baby_peer`, "Connected to …"), unlocks by hold-and-slide and offers Stop (`StopBabyDialog`) and the settings gear.

## Goals / Non-Goals

**Goals:**

- One flag, "shown over the lock screen", decides everything that differs from the unlocked screen: names hidden, actions other than Pause and talk gated.
- Default deny: a new action added later to the monitor or the kiosk is gated unless someone deliberately adds it to the allowlist.

**Non-Goals:**

- No change to `AlertActivity`, the notification content or the tile.
- No core, binding, `ui-contract` or web change.

## Decisions

### D1: The normal monitor screen, not a separate status surface

- **Options:**
  - (a) Show `MainActivity` itself over the keyguard while a session runs.
  - (b) A separate status screen or activity.
  - (c) A richer ongoing notification.
  - (d) A lock-screen widget.
- **Pros of (a):**
  - No second screen to design, test and keep in sync.
  - Every status item the owner asked for is already on the monitor screen.
  - The baby kiosk is already the right screen.
- **Cons of (a):** the whole monitor UI is reachable while locked, so the gating (D3) must be complete.
- **Recommendation:** (a), owner follow-up 2026-12-11.

### D2: The locked flag lives in the `app` layer

`MainActivity` holds a `lockedSurface` state: true while `KeyguardManager.isKeyguardLocked` is true and the activity shows. It refreshes the state:

- in `onResume`;
- on window focus changes;
- on `ACTION_USER_PRESENT`, which fires after an unlock.

The state is handed to the composition through a `CompositionLocal`.

- **Pros:** keyguard state is window state, not monitoring state, so it belongs next to the window. No contract or platform change.
- **Cons:** the activity must refresh it reliably. A stale "unlocked" would show names over the lock screen.
- **Mitigation:** default to locked while the value is unknown (fail closed). Acceptance tests drive `ShadowKeyguardManager` both ways.
- **Recommendation:** this one. The alternative of a platform-side `deviceLocked` field in `UiContract.kt` is discarded below.

### D3: One unlock gate, with an allowlist of three actions

All actions on the monitor and the kiosk go through one `gated { … }` helper:

- **Unlocked:** it runs the action at once.
- **Locked:** it calls `KeyguardManager.requestDismissKeyguard`. The action runs only in `onDismissSucceeded`; `onDismissCancelled` and `onDismissError` drop it.
- **Allowlist:** Pause, "End pause" and talk press/release skip the gate.
- **Back while locked:** `moveTaskToBack(true)`, which shows the system lock screen. It never navigates to Home, because Home lists saved connections by name.
- **Destination while locked:** the root shows only the monitor (parent) or the kiosk (baby). If the parent locked the phone on Settings, a wake over the lock screen shows the monitor, not Settings.

- **Pros:** a single point to review and test; default deny.
- **Cons:** every call site must use the helper.
- **Mitigation:** an acceptance test taps each non-allowlisted control while locked and asserts that nothing changed (spec "Every other action asks for an unlock").

### D4: Show-when-locked follows the session

`MainActivity` calls `setShowWhenLocked(sessionRunning)` from the `controller.app` flow, in the same way it already toggles `FLAG_SECURE` and haptics. There is no `setTurnScreenOn` and no keep-screen-on, so the system timeout rules (spec "Screen timeout applies").

The notification tap needs no change: a `PendingIntent` to a show-when-locked activity opens over the keyguard. Background starts stay impossible, so the "another app was in front" case goes through the notification.

### D5: Neutral copy instead of names

While locked:

- the monitored-device line uses a new key for "Baby device";
- the kiosk uses a plural key for "{count} parent(s) connected", fed from the number of connected parent links the baby UI model already has.

Both keys are new entries in `locales/en.json` with machine translations; neither is critical (they are not alert copy).

### Privacy and layers

- **Layers:** only Android `app` (UI and activity). The platform, core and contract are untouched (§5.1).
- **§7 effects:**
  - No pairing material moves (§7.2 unchanged).
  - Names leave the lock screen entirely, which tightens the `pairing` rule's enforcement.
  - New exposure, accepted by the owner: anyone holding the locked parent phone during a session sees the live status, can pause noise alerts for 10 min and can talk within the talk-back limits. Link-loss and fault alarms are never paused.
  - On the baby phone the lock screen exposes no more than the kiosk does today.
- **Not covered:** a pause from the locked phone is not announced to the other parent beyond what a pause already does today.

## Risks / Trade-offs

- [A future action bypasses the gate] → default-deny helper plus the acceptance test that walks every control while locked; review rule in tasks.
- [The stale locked flag shows names over the keyguard] → fail closed (unknown = locked); refresh on resume, focus and `ACTION_USER_PRESENT`; a Maestro check in the gate on a real keyguard.
- [A stranger keeps pausing] → each pause is the normal 10 min with its normal end rules, and link loss still alarms; accepted by the owner.
- [OEM lock screens differ] → the API is platform-level (API 27+). The hardware round on the owner's Pixel confirms it.
- [The emulator gate needs a real lock credential] → the Maestro flow sets a PIN with `locksettings set-pin` before it locks and clears it after. It runs inside the existing gate job, so no new CI job (tooling pause).

## Migration Plan

No data migration. Rollback is reverting the PR: the activity stops showing over the keyguard and the gate becomes a pass-through.

## Discarded alternatives

- **Separate status screen over the lock screen (D1 b).** It was the first proposal in this change. The owner chose the normal screen instead: it is simpler and identical apart from names.
- **Richer ongoing notification (D1 c).** Owner decision 2026-12-11. A notification cannot show a live noise meter well, and its public version would need its own name-free copy.
- **Lock-screen widget (D1 d).** Owner decision 2026-12-11. Android phones no longer offer lock-screen widgets in general.
- **Platform-side `deviceLocked` in `UiContract.kt` (D2).** It would put window state into the monitoring contract and touch `platform` and `ui-contract` for a UI-only concern.
- **Pause from the Quick Settings tile without unlock.** The agent decided against it and the owner accepted with the examples: it widens the unlock-free surface to the notification shade, which is a separate security decision.
- **Bring the monitor to the front by itself at wake (other app in front).** Android blocks background activity starts without an exemption the app does not hold; the notification tap covers the case.
