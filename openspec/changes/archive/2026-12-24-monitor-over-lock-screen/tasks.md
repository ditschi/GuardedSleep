# Tasks

These are briefs for the `implementer` sub-agent.

- **Slice workflow:**
  - Every slice starts with a red test at the seam named in design "Testing seams":
    - the controller-level acceptance DSL (`Acceptance`, `apps/android/test-fixtures`) for pause, link loss, tile and talk;
    - Compose tests (`createComposeRule`, the `apps/android/app/src/test/.../ui/*Tests.kt` style) for names, sheets, destination and the gate;
    - activity tests with a fake `LockSurface` and `ShadowKeyguardManager` for show-when-locked and the entry activity.
  - The test carries the marker `// spec: <capability>/<scenario-slug>`; the slug is the scenario title in kebab case.
  - The implementer stops after the red test. The planner checks that it fails for the right reason before the implementation starts (AGENTS.md §10).
  - A slice ends with a commit with the test green. After each slice run `just test-affected` and `just code-health --changed`.
- **Layer rules:**
  - The work lives in Android `app`: `MainActivity`, the new `LockScreenEntryActivity`, `AlertActivity`, the composables, `LocalOverKeyguard` and `gated { }`.
  - The one `platform` change is the port rename of design D6 (`Ports.kt`, `ParentIntents.kt`).
  - No change to `ui-contract`, `core-bindings`, the Rust core or the web client.
  - Pass the state as a `CompositionLocal`, not as new parameters (code-health).
  - Copy lives only in `locales/*.json` (en master, machine translations for the other 19); none of the new keys is critical.
  - Stable `testTag` ids only; never select by copy. Never hand-edit screenshot baselines.
- **Glossary:** new verbs go in `openspec/glossary/lock-screen-status.md` (new, following the existing per-capability files) and `AcceptanceLockScreen.kt` in `apps/android/test-fixtures`:
  - controller level: `locksThePhone`, `showsMonitorOverKeyguard`, `unlocks`, `cancelsTheUnlock`;
  - Compose level: `seesNoNameOverKeyguard`, `seesUnlockRequest`.

## 1. Slice: the monitor shows over the lock screen while a session runs

Scenarios:

- `lock-screen-status/wake-shows-the-monitor-without-unlock`
- `lock-screen-status/another-app-was-in-front-at-lock-time`
- `lock-screen-status/session-stopped`
- `lock-screen-status/alert-covers-the-monitor`
- `lock-screen-status/screen-timeout-applies`

Tasks:

- [x] 1.1 Red: `LockScreenSurfaceTest` (activity test, fake `LockSurface`). It checks:
  - with a running parent session `MainActivity` asks `show(true)`, after Stop `show(false)`;
  - the window never has `FLAG_KEEP_SCREEN_ON` and never turns the screen on;
  - the ongoing notification's content intent targets `LockScreenEntryActivity`, which is `showWhenLocked` in the manifest, not exported, and immutable;
  - with a session the entry activity starts `MainActivity` and finishes; without one it requests a keyguard dismiss first;
  - extras on either activity never change the destination;
  - a noise alert still starts `AlertActivity` on top.

  Verify: the planner confirms the failures.

- [x] 1.2 Green (design D4): the `LockSurface` seam over `setShowWhenLocked`, driven from the `controller.app` flow next to the `FLAG_SECURE` toggle; `LockScreenEntryActivity` and its manifest entry; the notification content intent switched to it. Verify: 1.1 green; `AlertScreenOnTest` still green.
- [x] 1.3 Commit with the test green.

## 2. Slice: no names over the lock screen, parent and alert screen

Scenarios:

- `lock-screen-status/same-status-lines-as-unlocked`
- `lock-screen-status/named-pairings-stay-hidden-while-locked-failure` (parent half)
- `lock-screen-status/names-return-after-an-unlock`
- `pairing/names-stay-off-the-monitor-over-the-lock-screen-failure-guard` (monitor and alert screen)

Tasks:

- [x] 2.1 Red: `OverKeyguardNamesTest` (Compose). The connection is named "Nursery", the parent device "Mom's Pixel" and the baby device "Crib phone", with the baby battery at 64 %. Under `LocalOverKeyguard = true` it checks:
  - the status nodes (connection state, noise meter, battery) equal the run with `false`;
  - `monitor_monitored_name` holds the neutral label;
  - no text node anywhere contains one of the three names, an address or a fingerprint, also with the `StatusBar` headline shown;
  - the noise-alert and link-alarm screens of `AlertActivity` pass the same name sweep.

  With `false` "Nursery" shows again. A unit test checks the D2 refresh: initial true, `ACTION_SCREEN_OFF` sets true, `ACTION_USER_PRESENT` sets false. Verify: the planner confirms the failures are names shown.

- [x] 2.2 Green (design D2, D5):
  - the `overKeyguard` state in `MainActivity` and `AlertActivity` with the D2 refresh points, starting true;
  - `LocalOverKeyguard`;
  - `customPeerName` and `peerDisplayName` return the new "Baby device" key while it is true;
  - en key plus machine translations; `just gen`.

  Verify: 2.1 green; `DeviceNamePrivacyTest` still green.

- [x] 2.3 Commit with the test green.

## 3. Slice: Pause and talk without an unlock

Scenarios:

- `lock-screen-status/pause-on-the-locked-phone`
- `lock-screen-status/talk-on-the-locked-phone`
- `lock-screen-status/locked-pause-does-not-hide-link-loss-failure`
- `talk-back/locked-parent-device-failure`
- `talk-back/locked-device-with-a-screen-reader-failure`
- `talk-back/screen-reader-on-the-monitor-over-the-lock-screen`

`parent-alerts` needs no delta: its pause rules have no unlock precondition.

Tasks:

- [x] 3.1 Red: `LockScreenActionsAcceptanceTest` (controller DSL) with the keyguard locked. It checks:
  - Pause at 03:10 pauses until 03:20, and "End pause" and undo end it, with no unlock request;
  - with `showsMonitorOverKeyguard`, a 500 ms hold starts a talk with the 30 s limit, and so does "Start talking";
  - without it, neither a hold nor "Start talking" sends a talk request;
  - with a locked pause running, the baby going offline rings the connection alarm.

  The talk cases fail today on `ParentIntents.kt:193`. Verify: the planner confirms that failure.

- [x] 3.2 Green (design D6):
  - rename `TalkGate.deviceUnlocked()` to `talkAllowed()`;
  - the `AppGraph` implementation returns `!isKeyguardLocked || monitorShownOverKeyguard`;
  - `MainActivity` sets the holder only while resumed, a parent session runs and the monitor is the destination, and clears it in `onPause`;
  - add the acceptance fixture for the holder.

  Verify: 3.1 green; the existing talk-back tests green.

- [x] 3.3 Commit with the test green.

## 4. Slice: every other parent action asks for an unlock

Scenarios:

- `lock-screen-status/stop-on-the-locked-parent-phone-failure`
- `lock-screen-status/settings-on-the-locked-parent-phone-failure`
- `lock-screen-status/tile-still-asks-for-the-unlock`
- `lock-screen-status/leaving-the-monitor-over-the-lock-screen`

Tasks:

- [x] 4.1 Red: `OverKeyguardGateTest` (Compose, fake gate) and an acceptance case for the tile. It checks:
  - **Default-deny walk:** clicking every clickable node of the parent monitor outside the allowlist requests an unlock and changes nothing until the unlock succeeds. The allowlist is `alert_pause_button`, banner "End pause", `pause_undo_button`, `parent_talk` and `parent_talk_stop`. The walk covers Listen, the 5 and 30 min chips, `parent_overflow` and its entries, `settings_gear` and banner call-to-action buttons.
  - **Stop:** Stop followed by `cancelsTheUnlock` leaves monitoring running.
  - **Settings:** Settings opens after `unlocks`.
  - **Sheets:** a Rename dialog or another sheet open when the state turns true closes.
  - **Destination:** under `LocalOverKeyguard = true` with the name step, places full, the Settings overlay or a pairing flow active, `MonitoringScreen` shows.
  - **Microphone:** a talk press with the microphone permission missing requests an unlock before the permission sheet.
  - **Back:** Back moves the task to the back (guard: already built).
  - **Tile:** the tile starts no pause before an unlock (guard, `QuickTileAcceptanceTest` verbs).
  - **Screen capture:** `FLAG_SECURE` is set while the state is true, and recents screenshots are off while a session runs.

  Verify: the planner confirms the failures are missing unlock requests or a wrong destination.

- [x] 4.2 Green (design D3):
  - `gated { }` around `requestDismissKeyguard`, querying `isKeyguardLocked` on each call; wrap the call behind an app interface if the pinned Robolectric shadow lacks it;
  - route every monitor action outside the allowlist through it, banner actions that call `startActivity` included;
  - close sheets on the true edge;
  - the destination override at the top of the `when` in `Entry.kt`;
  - `FLAG_SECURE` and `setRecentsScreenshotEnabled(false)`.

  Verify: 4.1 green; `QuickTileAcceptanceTest` green.

- [x] 4.3 Commit with the test green.

## 5. Slice: the baby kiosk over the system lock screen

Scenarios:

- `device-setup/kiosk-over-the-system-lock-screen`
- `device-setup/stopped-baby-shows-the-system-lock-screen`
- `device-setup/kiosk-over-the-lock-screen-stays-silent-and-dim`
- `lock-screen-status/stop-on-the-locked-baby-phone-failure`
- `lock-screen-status/named-pairings-stay-hidden-while-locked-failure` (baby half)
- `pairing/names-stay-off-the-monitor-over-the-lock-screen-failure-guard` (kiosk)

Tasks:

- [x] 5.1 Red: `OverKeyguardKioskTest` (Compose, plus the activity test of slice 1 for the baby role). The baby has two parents connected, one named "Mom's Pixel", and the connection is named "Nursery". It checks:
  - the kiosk asks `show(true)` and after Stop `show(false)`;
  - `baby_peer` reads "2 parents connected", and with one or no parent "1 parent connected" or "No parent connected";
  - `baby_row_connection` holds the neutral label, and no text node contains either name, with the touched panel and the Stop dialog open;
  - no vibration, and brightness stays at the kiosk minimum;
  - hold-and-slide then Stop requests an unlock, and the baby keeps listening without it;
  - the default-deny walk over every clickable node the kiosk shows after hold-and-slide (no allowlist on the baby).

  Verify: the planner confirms the failures.

- [x] 5.2 Green:
  - the zero key and the plural key plus machine translations;
  - `parentName` and the kiosk connection name read `LocalOverKeyguard`;
  - the count comes from the connected parent links the baby model already has;
  - every kiosk action goes through `gated { }`.

  Verify: 5.1 green; `BabyChipAcceptanceTest`, `WhoIsListeningAcceptanceTest` and `BabyForgetLockedTests` green.

- [x] 5.3 Commit with the test green.

## 6. Slice: real keyguard in the emulator gate

- [x] 6.1 Add the Maestro flow `apps/android/maestro/assert-monitor-over-lock-screen.yaml` and wire it into the existing gate journey (no new CI job, tooling pause). It runs these steps:
  1. Set a PIN with `adb shell locksettings set-pin`.
  2. Start a parent session and open the Rename sheet.
  3. Lock with the power key, then wake.
  4. Assert `monitor_monitored_name` and `alert_pause_button` by testTag, the Rename sheet closed, and no node holding the connection name.
  5. Tap Pause, then tap `parent_overflow` and assert the system keyguard asks.
  6. Lock again with another app in front, wake, tap the ongoing notification and assert the monitor without an unlock. (Not in the gate: the emulator keyguard sends the tap to the bouncer in every try; it is part of the hardware check 7.5.)
  7. Clear the PIN in a cleanup step that also runs on failure.

  Update the gate row in `docs/ci-gates.md`. Verify: `GATE_ONLY=ui just gate` passes locally, or SKIPPED without KVM (say so in the report).

- [x] 6.2 Commit.

## 7. Closing checks

- [x] 7.1 `just spec-check`: every scenario of this change has a test marker. Verify: exit 0.
- [x] 7.2 `just mutants` on the changed code; review the PIT report for the touched `app` and `platform` code. Verify: no unexplained survivors.
- [x] 7.3 `just lint` and `just test` once after the last edit, in the background (AGENTS.md §10.1). Verify: both green; list any SKIPPED.
- [x] 7.4 `refactor-scout` diff pass against `origin/main`; hand accepted findings to the implementer and re-run the targeted checks.
- [x] 7.5 Hardware check on the owner's Pixel (parent) and the baby phone (not run yet; moved to "Manual tests" in `docs/backlog.md`, owner 2026-12-24). Check:
  - wake over the lock screen, with the notification tap from another app;
  - Pause, and talk with the baby's chime;
  - Listen and Stop ask for the unlock;
  - no names on the monitor, the kiosk or a test alert.

## Workflow follow-up

- Archive the change with `/openspec-archive-change` after merge; that creates `openspec/specs/lock-screen-status/` and merges the deltas.
