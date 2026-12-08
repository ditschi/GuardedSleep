# Tasks

Every slice: the implementer writes the red acceptance test with the `spec: parent-alerts/<slug>` markers and stops; the planner reads the failure output and confirms solid red; then green, `just test-affected`, commit. Layers: `core` (slice 3 only), `platform`, `ui-contract`, `app`; UI renders contract models only; copy only in `locales/*.json`.

## 0. Preconditions

- [x] 0.1 `rework-noise-alerting` and `adapt-alert-volume-to-surroundings` are applied (Pause and Listen actions, Bluetooth route naming, readiness item for a Bluetooth output, minimum start step on Bluetooth). Verify with `grep` on `origin/main`.

## 1. Spike (one day, planner with the implementer)

- [x] 1.1 Wear OS emulator paired with an Android emulator (scripts next to `scripts/poc/`, not part of CI): measure H1–H6 of the design with today's notifications, at 20 s and at the test alert's 3 s spacing, and with a debug toggle for `setOnlyAlertOnce(false)` and `setLocalOnly(true)`; Android flash notifications on the owner's phone (H6). Record the answers and the untested devices in `spike-results.md` in this change; apply the cut rule to slices 3–4 and to the help text. Commit. (2026-12-08: watch pairing needs a signed-in Google account, so H1–H6 stay unmeasured; see `spike-results.md`.)
- [ ] 1.2 Owner device check (not an agent task): H6 flash notifications on the owner's phone; H1–H4 on a real watch when one is available (`spike-results.md`).

## 2. Slice: Vibrate only stays risky with a watch, Watch out of range during an alert

- [x] 2.1 Red (implementer brief): Kotlin acceptance DSL over `TestPhones`: with "Also alert on my watch and wearables" on, preset "Vibrate only" shows the same one-time warning, state line and risky chip as with the setting off; with the notification bridge faked as unavailable, the alert channels start on time. Markers `vibrate-only-stays-risky-with-a-watch`, `watch-out-of-range-during-an-alert-failure`. Stop after red.
- [x] 2.2 Green: the setting in `SettingsRepository` and the contract model (design D2), switch in the alert settings (test id `alert_wearables_switch`) with its help line, copy. Verify: tests.
- [x] 2.3 Commit.

## 3. Slice: Wrist alerted at every step, Vibrate only alerts the wrist at the same steps, Vibrate first alerts the wrist before the sound, Reaction stops the wrist alerts, Connection alarm re-alerts per level, Pause from the watch, Paired devices off keeps alerts on the phone

- [x] 3.1 Red (implementer brief): Rust unit and trace tests in `crates/guardedsleep-core` for `NotificationRealertDue { event_id, index }` at 0, 20, 40, 60, 80 s for every preset, at most 5, none after Pause, Listen or the event end (design D0); Robolectric over `AlertNotifications` with the DSL's fake clock: a post with alerting (not only-alert-once) at each `NotificationRealertDue` and at escalation levels 2 and 3; the Pause action's `PendingIntent` starts the pause without Undo and stops the re-alerts; setting off posts local-only. Markers for the seven scenarios. Stop after red.
- [x] 3.2 Green: design D0 (core event, `ffi` export, `just api-snapshot`), D1 (variant chosen by the spike) and D3. Verify: tests, `just api-check`, `just mutants` on the changed Rust (once per change, in 7.1). The spike's emulator check is not possible (no watch pairing, see `spike-results.md`) and is skipped.
- [x] 3.3 Commit.

## 4. Slice: Alert notification follows the alarm conventions, Phone apps still see alerts with the setting off, Help text names no tested product

- [x] 4.1 Red (implementer brief): Robolectric test pinning category alarm, highest importance, the public version without detail and not local-only with the setting on; with the setting off a `NotificationListenerService` fake on the phone still receives the post; a test over `locales/en.json` that the help text keys name no product and contain the required statements; a test that the public lock-screen text comes from a locale key tagged `critical`. Markers for the three scenarios. Stop after red.
- [x] 4.2 Green: design D4, help text in plain words from `spike-results.md` (one line on flash notifications, what a test alert shows, what works, the limits such as H3), all locales via the usual translation step, only the public lock-screen text `critical`; `just gen`. Verify: tests.
- [x] 4.3 Commit.

## 5. Slice: Hearing aids shown by their name, Bluetooth device without a name, Readiness names the Bluetooth output, Keep Bluetooth dismisses the warning for that device only, Hearing aids start at the minimum step, Hearing aids disconnect during an alert

- [x] 5.1 Red (implementer brief): JVM tests over the route classification, naming and readiness facts with `AudioDeviceInfo` type fakes (`TYPE_HEARING_AID` twice with the same name, `TYPE_BLE_HEADSET`, `TYPE_BLE_SPEAKER`, `TYPE_BLE_BROADCAST`, `TYPE_BLUETOOTH_A2DP`, a blank name, wired headset): the state line and readiness texts of the spec, both fixes, "Keep Bluetooth" stored as a salted hash per device address (not the name), no measurement and the minimum step for every Bluetooth type, the disconnect at step 2 continuing at step 2; no copy contains "hearing aid" or "ASHA". Markers for the six scenarios. Stop after red.
- [x] 5.2 Green: design D5 in the route classification of `rework-noise-alerting`, readiness fixes (test ids `readiness_bluetooth_speaker`, `readiness_bluetooth_keep`), copy. Verify: tests, Roborazzi in the pinned image.
- [x] 5.3 Commit.

## 6. Slice: Test alert asks about the watch, No watch question with the setting off

- [x] 6.1 Red (implementer brief): DSL over `TestPhones`: with the setting on, after the first question the test alert sheet asks "Did your watch or other device react?" (test ids `test_alert_paired_yes`, `test_alert_paired_no`, `test_alert_paired_none`); No shows the help text; the answer changes no setting; with the setting off no question. Markers `test-alert-asks-about-the-watch`, `no-watch-question-with-the-setting-off`. Stop after red.
- [x] 6.2 Green: design D6, copy. Verify: tests.
- [x] 6.3 Commit.

## 7. Closing checks

- [x] 7.1 `just spec-check`, `just mutants` (core step clock: zero survivors; PIT on `:platform`), `just lint`, `just test`; `just gate` with `GATE_ONLY=ui` if a Maestro flow touches the settings. Report any SKIPPED.
- [ ] 7.2 `refactor-scout` in diff mode against `origin/main`; accepted findings to the implementer; re-run the checks.
- [ ] 7.3 `docs/backlog.md`: Wear OS app with a "parent device lost" alarm and voice control of Pause as `IDEA`, if not yet listed.
