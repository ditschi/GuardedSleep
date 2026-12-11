# Tasks

These are briefs for the `implementer` sub-agent.

- **Slice workflow:**
  - Every slice starts with a red acceptance test at the seam named in the example map: the Robolectric acceptance DSL in `apps/android/app/src/test/kotlin/org/guardedsleep/app/acceptance/`, with `ShadowKeyguardManager` setting the keyguard locked or unlocked.
  - The test carries the marker `// spec: <capability>/<scenario-slug>`; the slug is the scenario title in kebab case.
  - The implementer stops after the red test. The planner checks that it fails for the right reason before the implementation starts (AGENTS.md §10).
  - A slice ends with a commit with the test green. After each slice run `just test-affected` and `just code-health --changed`.
- **Layer rules:**
  - Everything lives in Android `app` (design D2): `MainActivity`, the monitor and kiosk composables, and a `CompositionLocal` for the locked flag.
  - No change to `platform`, `ui-contract`, `core-bindings`, the Rust core or the web client.
  - Copy lives only in `locales/*.json` (en master, machine translations for the other 19 locales); none of the new keys is critical.
  - Stable `testTag` ids only; never select by copy. Never hand-edit screenshot baselines.
- **Glossary:**
  - New verbs go in `openspec/glossary/lock-screen-status.md` (a new file following the existing per-capability glossaries) and in a matching `AcceptanceLockScreen.kt` in `apps/android/test-fixtures`.
  - Planned verbs: `locksThePhone`, `wakesThePhone`, `tapsTheOngoingNotification`, `unlocks`, `cancelsTheUnlock`, `seesMonitorOverLockScreen`, `seesSystemLockScreen`, `seesUnlockRequest`, `seesNoNameOverLockScreen`.

## 1. Slice: the monitor shows over the lock screen while a session runs

Scenarios:

- `lock-screen-status/wake-shows-the-monitor-without-unlock`
- `lock-screen-status/another-app-was-in-front-at-lock-time`
- `lock-screen-status/session-stopped`
- `lock-screen-status/alert-covers-the-monitor`
- `lock-screen-status/screen-timeout-applies`

Tasks:

- [ ] 1.1 Red: `LockScreenMonitorAcceptanceTest`, with the glossary file and the DSL verbs. It checks:
  - with a running parent session `MainActivity` shows when locked;
  - it does not turn the screen on and does not keep it on (no `FLAG_KEEP_SCREEN_ON`, `turnScreenOn` false);
  - after Stop it no longer shows when locked;
  - the ongoing notification's content intent targets `MainActivity`;
  - a noise alert still starts `AlertActivity` on top.

  Verify: the planner confirms the failure is "shows when locked is false".

- [ ] 1.2 Green (design D4): collect the session-running state from `controller.app` in `MainActivity` next to the existing `FLAG_SECURE` toggle and call `setShowWhenLocked(running)`. Verify: 1.1 green; `AlertScreenOnTest` still green.
- [ ] 1.3 Commit with the test green.

## 2. Slice: the locked parent monitor without names

Scenarios:

- `lock-screen-status/same-status-lines-as-unlocked`
- `lock-screen-status/named-pairings-stay-hidden-while-locked-failure` (parent half)
- `lock-screen-status/names-return-after-an-unlock`
- `pairing/names-stay-off-the-monitor-over-the-lock-screen-failure-guard` (parent half)

Tasks:

- [ ] 2.1 Red: `LockScreenNamesAcceptanceTest`, parent side. A connection named "Nursery" is connected with the baby battery at 64 %. With the keyguard locked:
  - the status nodes (connection state, noise meter, battery) match the unlocked run;
  - `monitor_monitored_name` holds the neutral label;
  - no node text contains "Nursery", an address or a fingerprint.

  After `unlocks` it shows "Nursery". Verify: the planner confirms the failure is the name shown while locked.

- [ ] 2.2 Green (design D2, D5):
  - the `lockedSurface` state in `MainActivity`: it starts locked (fail closed) and refreshes in `onResume`, on window focus changes and on `ACTION_USER_PRESENT`;
  - a `LocalLockedSurface` `CompositionLocal`;
  - `ParentMonitorParts` and `ParentMonitorScreen` use the new locale key for "Baby device" while locked;
  - the en key plus machine translations; `just gen`.

  Verify: 2.1 green; `DeviceNamePrivacyTest` still green.

- [ ] 2.3 Commit with the test green.

## 3. Slice: Pause and talk without an unlock

Scenarios:

- `lock-screen-status/pause-on-the-locked-phone`
- `lock-screen-status/talk-on-the-locked-phone`
- `lock-screen-status/locked-pause-does-not-hide-link-loss-failure`
- `talk-back/locked-parent-device-failure` (narrowed: system lock screen, no monitor over it)

Tasks:

- [ ] 3.1 Red: `LockScreenActionsAcceptanceTest`, using the keyguard locked and the monitor over the lock screen. It checks:
  - Pause at 03:10 pauses until 03:20 and "End pause" ends it, with no unlock request;
  - a 500 ms hold on `parent_talk` starts a talk with the 30 s limit;
  - with a locked pause running, the baby going offline rings the connection alarm;
  - with the system lock screen and no monitor shown, no talk starts.

  This may be a guard test that is green at once, because nothing is gated yet; then no red stop is needed. Verify: the run result recorded in the commit message.

- [ ] 3.2 Green: no production change expected. If a scenario fails, fix it in `app` only. Verify: 3.1 green.
- [ ] 3.3 Commit with the test green.

## 4. Slice: every other parent action asks for an unlock

Scenarios:

- `lock-screen-status/stop-on-the-locked-parent-phone-failure`
- `lock-screen-status/settings-on-the-locked-parent-phone-failure`
- `lock-screen-status/tile-still-asks-for-the-unlock`
- `lock-screen-status/leaving-the-monitor-over-the-lock-screen`

Tasks:

- [ ] 4.1 Red: `LockScreenGateAcceptanceTest`, with the keyguard locked. It checks:
  - Stop followed by `cancelsTheUnlock`: monitoring keeps running;
  - `settings_gear` and the overflow menu entries (rename, test alert, Settings, Stop) request a keyguard dismiss and change nothing until `unlocks`, after which Settings opens;
  - Back moves the task to the back and never shows Home;
  - waking with Settings as the last destination shows the monitor;
  - the tile with `QuickTileAcceptanceTest`'s verbs starts no pause before an unlock.

  One test walks every clickable node of the monitor except the allowlist (`alert_pause_button`, `parent_talk`, `parent_talk_stop`) and asserts an unlock request for each one: the default-deny guard (design D3, Risks). Verify: the planner confirms the failures are missing unlock requests.

- [ ] 4.2 Green (design D3):
  - a `gated { }` helper in `app` around `KeyguardManager.requestDismissKeyguard`; the action runs only in `onDismissSucceeded`;
  - route every monitor action except the allowlist through it;
  - Back over the lock screen calls `moveTaskToBack(true)`;
  - the root destination while locked is the monitor;
  - an en unlock hint key if the request needs a message, plus machine translations.

  Verify: 4.1 green; `QuickTileAcceptanceTest` unchanged and green.

- [ ] 4.3 Commit with the test green.

## 5. Slice: the baby kiosk over the system lock screen

Scenarios:

- `device-setup/kiosk-over-the-system-lock-screen`
- `device-setup/stopped-baby-shows-the-system-lock-screen`
- `device-setup/kiosk-over-the-lock-screen-stays-silent-and-dim`
- `lock-screen-status/stop-on-the-locked-baby-phone-failure`
- `lock-screen-status/named-pairings-stay-hidden-while-locked-failure` (baby half)
- `pairing/names-stay-off-the-monitor-over-the-lock-screen-failure-guard` (baby half)

Tasks:

- [ ] 5.1 Red: `LockScreenKioskAcceptanceTest`, using the baby role with two parents connected, one named "Mom's Pixel", and the keyguard locked. It checks:
  - the kiosk shows when locked;
  - `baby_peer` reads the "2 parents connected" plural and no node contains "Mom's Pixel";
  - no vibration, and brightness stays at the kiosk minimum;
  - hold-and-slide then Stop requests an unlock, and the baby keeps listening without it;
  - every other kiosk control (`baby_lock` unlock, settings gear) asks for the unlock as in 4.1;
  - after Stop the kiosk no longer shows when locked.

  Verify: the planner confirms the failures.

- [ ] 5.2 Green:
  - the plural en key "{count} parent(s) connected" plus machine translations;
  - `BabyKioskScreen` and `BabyMonitorScreen` read `LocalLockedSurface` and show the count from the connected parent links the baby model already has;
  - Stop and the gear go through `gated { }`.

  Verify: 5.1 green; `BabyChipAcceptanceTest` and `WhoIsListeningAcceptanceTest` still green.

- [ ] 5.3 Commit with the test green.

## 6. Slice: real keyguard in the emulator gate

- [ ] 6.1 Add the Maestro flow `apps/android/maestro/assert-monitor-over-lock-screen.yaml` and wire it into the existing gate journey (no new CI job, tooling pause). It runs these steps:
  - set a PIN with `adb shell locksettings set-pin`;
  - start a parent session;
  - lock with the power key, then wake;
  - assert `monitor_monitored_name` and `alert_pause_button` by testTag, and that no node holds the connection name;
  - tap Pause, then tap `parent_overflow` and assert that the system keyguard asks;
  - clear the PIN.

  Update the gate row in `docs/ci-gates.md` (checks named inside the job). Verify: `GATE_ONLY=ui just gate` passes locally, or SKIPPED without KVM (say so in the report).

- [ ] 6.2 Commit.

## 7. Closing checks

- [ ] 7.1 `just spec-check`: every scenario of this change has a test marker. Verify: exit 0.
- [ ] 7.2 `just mutants` on the changed code; review the PIT report for the touched `app` code. Verify: no unexplained survivors.
- [ ] 7.3 `just lint` and `just test` once after the last edit, in the background (AGENTS.md §10.1). Verify: both green; list any SKIPPED.
- [ ] 7.4 `refactor-scout` diff pass against `origin/main`; hand accepted findings to the implementer and re-run the targeted checks.
- [ ] 7.5 Hardware check on the owner's Pixel (parent) and the baby phone: wake over the lock screen, Pause, talk, Stop asks for the unlock, no names. Record the result in the PR.

## Workflow follow-up

- Archive the change with `/openspec-archive-change` after merge; that creates `openspec/specs/lock-screen-status/` and merges the deltas.
