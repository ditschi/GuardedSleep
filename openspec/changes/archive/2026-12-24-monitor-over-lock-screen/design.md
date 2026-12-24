# Design

## Context

See proposal.md for the motivation and the owner decisions; the specs carry the requirements.

What exists today:

- `MainActivity` is the only activity for the normal UI. It is `singleTask`, exported and ignores intent extras.
- It sets `FLAG_SECURE` only while the pairing code shows.
- `AlertActivity` already shows over the lock screen (manifest `showWhenLocked`, `turnScreenOn`). Its screens (`AlertScreens.kt`, `LinkAlarmScreens.kt`) show the connection name.
- Talk is blocked while the keyguard is locked:
  - `AppGraph.kt:216-219` implements the platform port `TalkGate.deviceUnlocked()` (`Ports.kt:43`) as `!isKeyguardLocked`;
  - `ParentIntents.kt:193` drops `setTalk` when it is false.
- The Quick Settings tile uses `unlockAndRun`.
- Back on the monitor already moves the task to the back (`MonitorBackHandler`, `Entry.kt:331-337`). The monitor has no Home control.
- Names on the parent monitor come from `customPeerName` / `peerDisplayName`:
  - the monitored-device line (`monitor_monitored_name`);
  - the `StatusBar` headline;
  - the Rename dialog.
- Names on the baby side:
  - the kiosk headline "Connected to …" (`baby_peer`) and the connection row (`baby_row_connection`);
  - `kioskStatusText`;
  - on the unlocked kiosk (`BabyMonitorScreen`), the Stop and Forget dialogs and the parent name.
- `Entry.kt:140-170` picks the destination: the name step, the permission or role gate, places full, Settings or Setup overlays and pairing all win over `MonitoringScreen`.

## Goals / Non-Goals

**Goals:**

- One state, "over the keyguard", decides everything that differs from the unlocked screen: names hidden, sheets closed, destination forced, actions outside an allowlist gated.
- Fail closed: an unknown state counts as over the keyguard, and a new action is gated unless someone deliberately adds it to the allowlist.

**Non-Goals:**

- No change to the alert chain, the notification content or the tile.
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
- **Cons of (a):** the whole monitor UI becomes reachable while locked, so D3 must be complete.
- **Recommendation:** (a), owner follow-up 2026-12-11.

### D2: The "over the keyguard" state lives in `app`, fails closed

`MainActivity` holds `overKeyguard`. It starts true and is set from `KeyguardManager.isKeyguardLocked` at these points:

- `onStart` and `onResume`;
- window focus changes, because `onResume` can run before the keyguard state updates on wake;
- `ACTION_USER_PRESENT`: false after an unlock;
- `ACTION_SCREEN_OFF`: true at once.

The state reaches Compose through `LocalOverKeyguard`. The name avoids "locked", which already means the kiosk lock.

- **Pros:** keyguard state is window state, so it sits next to the window. No contract change.
- **Cons:** a stale "false" would leak names. Mitigated by:
  - fail closed;
  - the screen-off reset;
  - `gated { }` querying `KeyguardManager` at call time instead of trusting the cached value (D3).
- **Recommendation:** this one. A `deviceLocked` field in `UiContract.kt` is discarded below.

### D3: One unlock gate with an exact allowlist

All monitor and kiosk actions go through `gated { }`. On every call it asks `KeyguardManager.isKeyguardLocked`:

- **Unlocked:** the action runs at once.
- **Locked:** it calls `requestDismissKeyguard`. The action runs only in `onDismissSucceeded`; a cancel or error drops it.

**Allowlist** (parent monitor only; the kiosk has none):

- the dock Pause tile (`alert_pause_button`, 10 min);
- "End pause" in the pause banner;
- `pause_undo_button`;
- the talk button press and release (`parent_talk`, `parent_talk_stop`), also through the screen-reader actions.

**Gated, named so no one allows them by accident:**

- Listen, which streams the nursery audio;
- the 5 and 30 min chips;
- the overflow entries and Settings;
- banner call-to-action buttons that start system activities;
- the kiosk Stop and settings controls;
- a talk that first needs the microphone permission (the permission request runs after the unlock).

**While `overKeyguard` is true:**

- **Sheets:** when it turns true, every sheet and dialog closes (`ui.sheet = null`, kiosk confirm dialogs, the Rename dialog with its IME).
- **Destination:** the `when` in `Entry.kt` returns `MonitoringScreen` (parent) or the kiosk (baby) before every other branch: name step, gate, places full, overlays, pairing.
- **Screen capture:** `FLAG_SECURE` is set, so screenshots and screen recording are blocked.
- **Recents:** while a session runs, `setRecentsScreenshotEnabled(false)` (API 33+), so recents shows no name snapshot after a relock.

Back keeps today's `moveTaskToBack`; slice 4 guards it.

- **Pros:** one point to review and test; default deny.
- **Cons:** every call site must use the helper.
- **Mitigation:** a Compose test clicks every clickable node of the monitor and the kiosk while over the keyguard and expects an unlock request for each node outside the allowlist.

### D4: Show-when-locked follows the session; a manifest entry for the notification tap

`MainActivity` asks a small `LockSurface` seam, which wraps `setShowWhenLocked`, for `show(running)` from the `controller.app` flow. It does this next to the `FLAG_SECURE` toggle. There is no `setTurnScreenOn` and no keep-screen-on, so the system timeout rules. The seam exists because Robolectric does not expose a runtime `setShowWhenLocked`; tests assert on a fake.

SystemUI decides from the manifest flags of the target activity whether a notification tap on the lock screen needs an unlock. So the ongoing notification targets a new `LockScreenEntryActivity`:

- Manifest: `showWhenLocked=true`, not exported, no UI.
- While a session runs it starts `MainActivity` and finishes.
- Without a session it calls `requestDismissKeyguard` and starts `MainActivity` only after the unlock.
- The `PendingIntent` stays `FLAG_IMMUTABLE`, and no extra changes the destination.

Background starts stay impossible, so the "another app was in front" case goes through this notification. The Pixel hardware check and the Maestro flow confirm both paths.

### D5: Neutral copy through the name accessors

Over the keyguard the name sources themselves return neutral copy, not single lines:

- `customPeerName`, `peerDisplayName`, the baby `parentName` and the kiosk connection name read `LocalOverKeyguard`;
- the parent shows "Baby device";
- the kiosk line shows a count: "No parent connected", "1 parent connected", "2 parents connected" (one key for zero, one plural key);
- the kiosk connection row shows the neutral label;
- the same accessors serve the alert screen in `AlertActivity`, which gets its own `overKeyguard` from the same helper. Names disappear there too, which the existing `pairing` rule already demands.

The new keys are non-critical entries in `locales/en.json` with machine translations.

### D6: The talk port allows the monitor over the keyguard

The port `TalkGate.deviceUnlocked()` becomes `talkAllowed()`, a one-line change in `platform` (`Ports.kt`, `ParentIntents.kt`).

The app implementation returns `!isKeyguardLocked || monitorShownOverKeyguard`. `MainActivity` sets `monitorShownOverKeyguard` only while it is resumed, a parent session runs and the monitor is the destination, and clears it in `onPause`.

So talk stays blocked:

- with the alert screen in front;
- with no activity in front;
- on the screen-reader path without the monitor.

The baby side counts a locked talk like any other: 30 s, cooldown, budget, lease, chime.

### Testing seams

- **Controller-level acceptance DSL** (`Acceptance`, `AcceptanceParentAlerts.kt`): pause, link loss, tile and the talk gate.
- **Compose tests** (`createComposeRule`, the `ui/*Tests.kt` style), with `LocalOverKeyguard` provided and a fake gate: names, sheets, destination, the gate walk.
- **Activity tests** with a fake `LockSurface` and `ShadowKeyguardManager`: show-when-locked, refresh points, the entry activity. If the pinned Robolectric lacks `requestDismissKeyguard` in its shadow, the gate wraps it behind an app interface.

### Privacy and layers

- **Layers:**
  - Android `app`: the activities, Compose and the gate.
  - One port rename in `platform` (D6).
  - Core, bindings, `ui-contract` and web are untouched (§5.1).
- **§7 effects:**
  - No pairing material moves (§7.2 unchanged).
  - Names leave the lock screen entirely, alert screen included, which closes an existing gap in the `pairing` rule.
  - New exposure, accepted by the owner: anyone holding the locked parent phone during a session sees the status, can pause noise alerts for 10 min, end or undo a pause and talk within the talk-back limits. They cannot listen, stop, change settings or read names. Link-loss and fault alarms are never paused.
  - On the baby phone the lock screen exposes no more than the kiosk does today.

## Risks / Trade-offs

- [A future action bypasses the gate] → default-deny helper plus the walk test over every clickable node.
- [A stale state leaks names] → fail closed, screen-off reset, call-time query in the gate; the Maestro check on a real keyguard.
- [A stranger keeps pausing] → each pause is 10 min with the normal end rules, and link loss always alarms; accepted by the owner. No extra cap (see Discarded alternatives).
- [The notification tap still asks for an unlock on some OEMs] → manifest entry activity (D4); hardware check on the Pixel.
- [The emulator gate needs a real lock credential] → the Maestro flow sets a PIN and clears it in a cleanup step that also runs on failure; inside the existing gate job, so no new CI job (tooling pause).
- [Threading the state through composables adds parameters] → a `CompositionLocal`, not parameters; watch code-health.

## Migration Plan

No data migration. Rollback is reverting the PR.

## Review history

Round 1 (2026-12-11): Security Architect and Critical Reviewer, both against this change and the code. Answers:

- **Talk is blocked in `platform` (CRITICAL, both).** Accepted: D6. Slice 3 gets a red test, and the layer rule allows the port rename.
- **"Talk only while unlocked and in front" contradicts the delta (CRITICAL).** Accepted: MODIFIED in the `talk-back` delta, with screen-reader scenarios.
- **More name sources (IMPORTANT, both).** Accepted: D5 hides names at the accessors. The tests walk every text node with distinct connection, parent and baby names.
- **Open sheets at lock time (IMPORTANT).** Accepted: D3, plus a spec sentence.
- **Destination precedence in `Entry.kt` (IMPORTANT).** Accepted: D3, plus `FLAG_SECURE`.
- **Pause allowlist under-specified (IMPORTANT).** Accepted: exact list in D3 and the spec.
  - The repeat-pause cap was not taken, because the owner accepted the exposure (Discarded alternatives).
  - Announcing the pause to the other parent is not added: a pause mutes only the device it was set on, so the other parent's alerts are unaffected.
- **Listen not named (IMPORTANT).** Accepted: gated by name in D3 and the spec.
- **Fail-closed gaps (IMPORTANT).** Accepted: D2 refresh points and the call-time query.
- **Names on the alert screen (IMPORTANT).** Accepted: hidden too (D5). The proposal and the pairing scenario are updated.
- **Notification tap needs a manifest flag (IMPORTANT).** Accepted: D4 entry activity, plus a Maestro step.
- **Test seams (IMPORTANT).** Accepted: Testing seams section and `LockSurface`.
- **Kiosk details (IMPORTANT).** Accepted:
  - connection row and zero count in D5;
  - real kiosk controls in tasks;
  - the state renamed to `overKeyguard`.
- **Minor findings.** Accepted:
  - Back is already handled (a guard test);
  - the microphone permission is gated;
  - extras are ignored;
  - recents screenshots are off;
  - banner actions are gated;
  - the Maestro cleanup step;
  - `parent-alerts` needs no delta.
  - Fail closed is tested as a unit rule without its own scenario, because no owner example covers it.

## Discarded alternatives

- **Separate status screen over the lock screen (D1 b).** It was the first proposal in this change. The owner chose the normal screen: it is simpler and identical apart from names.
- **Richer ongoing notification (D1 c).** Owner decision 2026-12-11. It cannot show the live noise meter, and its public version needs its own name-free copy.
- **Lock-screen widget (D1 d).** Owner decision 2026-12-11. Phones no longer offer lock-screen widgets in general.
- **Platform-side `deviceLocked` in `UiContract.kt` (D2).** It would put window state into the monitoring contract. Only the talk port needs to know (D6).
- **Activity alias for the notification tap (D4).** An `activity-alias` cannot declare `showWhenLocked`. A tiny entry activity can.
- **`MainActivity` always show-when-locked in the manifest.** Its setup, pairing and settings screens would sit over the keyguard without a session.
- **Cap on repeated pauses from the locked phone (Security review).** The owner accepted Pause without an unlock with its normal rules. A cap would make the same button behave differently by lock state, and link loss always alarms anyway.
- **Pause from the Quick Settings tile without unlock.** It widens the unlock-free surface to the notification shade, which is a separate security decision; accepted by the owner with the examples.
- **Bring the monitor to the front by itself at wake (other app in front).** Android blocks background activity starts without an exemption the app does not hold; the notification tap covers the case.
