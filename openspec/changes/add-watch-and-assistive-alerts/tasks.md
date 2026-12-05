# Tasks

Every slice: the implementer writes the red acceptance test with the `spec: parent-alerts/<slug>` markers and stops; the planner reads the failure output and confirms solid red; then green, `just test-affected`, commit. Layers: `platform`, `ui-contract`, `app`; no core or binding change; UI renders contract models only; copy only in `locales/*.json`.

## 0. Preconditions

- [ ] 0.1 `rework-noise-alerting` is applied (`AlertToneDue`, Pause and Listen actions, Bluetooth route naming, readiness item for a Bluetooth output, minimum start step). Verify with `grep` on `origin/main`.

## 1. Spike (one day, planner with the implementer)

- [ ] 1.1 Wear OS emulator paired with an Android emulator (scripts next to `scripts/poc/`, not part of CI): measure H1–H6 of the design with today's notifications and with a debug toggle for `setOnlyAlertOnce(false)` and `setLocalOnly(true)`; Android flash notifications on the owner's phone (H6). Record the answers and the untested devices in `spike-results.md` in this change; apply the cut rule to slices 3–4 and to the help text. Commit.

## 2. Slice: Vibrate only stays risky with a watch, Watch out of range during an alert

- [ ] 2.1 Red (implementer brief): Kotlin acceptance DSL over `TestPhones`: with "Show alerts on paired devices" on, preset "Vibrate only" shows the same one-time warning, state line and risky chip as with the setting off; with the notification bridge faked as unavailable, the alert channels start on time. Markers `vibrate-only-stays-risky-with-a-watch`, `watch-out-of-range-during-an-alert-failure`. Stop after red.
- [ ] 2.2 Green: the setting in `SettingsRepository` and the contract model (design D2), switch in the alert settings (test id `alert_paired_devices_switch`), copy. Verify: tests.
- [ ] 2.3 Commit.

## 3. Slice: Wrist alerted at every tone step, Connection alarm re-alerts per stage, Pause from the watch, Paired devices off keeps alerts on the phone

- [ ] 3.1 Red (implementer brief): Robolectric over `AlertNotifications` with a fake clock and the DSL: a post with alert (not only-alert-once) at t = 0 and at each `AlertToneDue` (≈ 22, 42, 62, 82 s) until Pause or Listen; none after a reaction; connection alarm re-alert at stage 2 and 3; the Pause action's `PendingIntent` starts the pause with Undo and stops re-alerts; setting off posts with local-only. Markers for the four scenarios. Stop after red.
- [ ] 3.2 Green: design D1 (variant chosen by the spike) and D3. Verify: tests; repeat the spike's emulator check once.
- [ ] 3.3 Commit.

## 4. Slice: Alert notification follows the alarm conventions, Phone apps still see alerts with the setting off, Help text names no tested product

- [ ] 4.1 Red (implementer brief): Robolectric test pinning category alarm, highest importance, the public version without detail and not local-only with the setting on; with the setting off a `NotificationListenerService` fake on the phone still receives the post; a test over `locales/en.json` that the help text keys name no product. Markers for the three scenarios. Stop after red.
- [ ] 4.2 Green: design D4, help text from `spike-results.md` (one line on flash notifications, what works, the limits such as H3), all locales via the usual translation step, none `critical`; `just gen`. Verify: tests.
- [ ] 4.3 Commit.

## 5. Slice: Hearing aids shown by their name, Readiness names the Bluetooth output, Minimum start step on hearing aids, Hearing aids disconnect during an alert

- [ ] 5.1 Red (implementer brief): JVM tests over the route naming and readiness facts with `AudioDeviceInfo` type fakes (`TYPE_HEARING_AID`, `TYPE_BLE_HEADSET`, `TYPE_BLE_SPEAKER`, `TYPE_BLUETOOTH_A2DP`, wired headset): "Alerts on Bluetooth: Phonak Audéo", readiness "Alerts play on Bluetooth: Phonak Audéo" with the fix "Always on the phone speaker", minimum start step for every Bluetooth type, the disconnect hint; no copy contains "hearing aid" or "ASHA". Markers for the four scenarios. Stop after red.
- [ ] 5.2 Green: design D5 in the route naming of `rework-noise-alerting`, readiness copy. Verify: tests, Roborazzi in the pinned image.
- [ ] 5.3 Commit.

## 6. Slice: Test alert asks about the watch

- [ ] 6.1 Red (implementer brief): DSL over `TestPhones`: with the setting on, the test alert sheet asks "Did your watch or other device react?" (test ids `test_alert_paired_yes`, `test_alert_paired_no`); No shows the help text; the answer changes no setting; with the setting off no question. Marker `test-alert-asks-about-the-watch`. Stop after red.
- [ ] 6.2 Green: design D6, copy. Verify: tests.
- [ ] 6.3 Commit.

## 7. Closing checks

- [ ] 7.1 `just spec-check`, `just mutants` (no Rust change expected: report "no changed Rust"; PIT on `:platform`), `just lint`, `just test`; `just gate` with `GATE_ONLY=ui` if a Maestro flow touches the settings. Report any SKIPPED.
- [ ] 7.2 `refactor-scout` in diff mode against `origin/main`; accepted findings to the implementer; re-run the checks.
- [ ] 7.3 `docs/backlog.md`: Wear OS app with a "parent device lost" alarm and voice control of Pause as `IDEA`, if not yet listed.
