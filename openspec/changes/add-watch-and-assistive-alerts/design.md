# Design

## Context

See proposal.md (Why) and the `parent-alerts` delta. Facts from the code today (`apps/android/platform/src/main/kotlin/org/guardedsleep/app/alerts/`):

- `AlertChannels`: the alarm channels `ALARM_NOISE` and `ALARM_LINK` are `IMPORTANCE_HIGH`, bypass Do Not Disturb, `lockscreenVisibility = PUBLIC`, and have **no sound and no vibration** (`setSound(null, alarmAttributes)`, `enableVibration(false)`): the app vibrates and plays itself.
- `AlertNotifications.noise()` and `.link()`: `CATEGORY_ALARM`, `PRIORITY_MAX`, `VISIBILITY_PRIVATE` with a public version without detail, a full-screen intent when allowed, and **`setOnlyAlertOnce(true)`** on every post. No `setLocalOnly`, so the notifications already bridge to a paired watch.
- `rework-noise-alerting` replaces the actions with Pause and Listen, emits `AlertToneDue { event_id, index }` at every volume step until a reaction, names a Bluetooth output by its system device name ("Alerts on Bluetooth: Kitchen Box"), and adds the readiness item for a Bluetooth output and the start at the minimum volume step (`adapt-alert-volume-to-surroundings`).
- A watch, a band's companion app, Gadgetbridge and assistive apps react to what the phone posts; a bridged notification follows the watch's own vibration settings, while "alert once" and a silent channel may suppress it. Nothing of this is measured yet, and the owner has no watch (2026-12-05).

## Goals / Non-Goals

**Goals:**

- The wrist (and any app that follows notifications) is alerted at every step of an alert, with Pause and Listen, without changing what the phone itself does.
- One setting turns bridging off.
- Bluetooth hearing aids are handled like every Bluetooth output, by name.

**Non-Goals:**

- A Wear OS app, a watch as a parent device, own drivers for assistive devices, any core change.
- Making a setting safer because a watch is present (owner, 2026-12-05).

## Spike (one day, before slice 2)

On the Wear OS emulator paired with an Android emulator (the Wear OS companion), plus Android flash notifications on the owner's phone. Each hypothesis gets a measured yes or no in `spike-results.md` of this change:

- **H1 Silent channel:** a bridged notification from a channel without sound and vibration still vibrates the watch.
- **H2 Alert once:** `setOnlyAlertOnce(true)` stops the watch from vibrating again on an update; an update posted with `setOnlyAlertOnce(false)` vibrates it again.
- **H3 Screen on:** the watch stays silent while the phone's screen is on (full-screen alert or unlocked use).
- **H4 Actions:** Pause and Listen appear on the watch and run the phone's receivers.
- **H5 Local only:** `setLocalOnly(true)` keeps the notification off the watch, while a notification listener on the phone still sees it.
- **H6 Flash:** Android 14+ flash notifications flash at each re-alert of the alarm channels.

Cut rule: a fix whose hypothesis is refuted is dropped from the slices; a limit that cannot be fixed (for example H3) goes into the help text. Galaxy Watch, Garmin, Gadgetbridge, bed shakers and light alarms stay named untested in the PR and in `spike-results.md`.

## Decisions

### D1 Re-alert at each step

- A: re-post the same notification id at each `AlertToneDue` and each connection alarm stage from stage 2, with `setOnlyAlertOnce(false)` for that post; every other update (text, actions) keeps `setOnlyAlertOnce(true)`.
  - Pros: one notification per alert, one place in `AlertNotifications`; the phone's own vibration and sound are app-driven and do not change.
  - Cons: depends on H2.
- B: a new notification id per step.
  - Pros: alerts on every watch, even one that ignores updates.
  - Cons: a stack of alert notifications on phone and watch; Pause on an old one must cancel all.
- C: a separate "paired devices" channel with vibration enabled.
  - Pros: the watch gets a channel with vibration if H1 is refuted.
  - Cons: the system would vibrate the phone too, on top of the app's own vibration, and against presets without vibration.
- Recommendation: A. If H2 is refuted on the emulator, B with a group summary; C only if H1 is refuted and the phone's double vibration can be avoided, otherwise H1's limit goes into the help text.

### D2 Setting "Show alerts on paired devices"

A switch in the alert settings, on by default, stored in `SettingsRepository`. Off posts the alert notifications with `setLocalOnly(true)`. It never changes the risk rule, the preset or the phone's own channels (spec "Paired devices never make a setting safer").

### D3 Actions on the watch

The actions are the existing notification actions of `rework-noise-alerting` (Pause, Listen) with broadcast `PendingIntent`s to the existing receivers; the watch bridge runs them on the phone. Pause from the watch starts the same pause with Undo on the phone (spec scenario). No watch-specific `WearableExtender` actions unless H4 shows the plain actions missing.

### D4 Alarm notification conventions

The alarm notifications keep `CATEGORY_ALARM`, the highest importance, the public version without detail, and are not local-only unless the setting is off. A Robolectric test pins these properties so that later changes cannot break the conventions that assistive apps and flash notifications rely on.

### D5 Bluetooth outputs and hearing aids

The route naming of `rework-noise-alerting` maps every Bluetooth `AudioDeviceInfo` type (`TYPE_BLUETOOTH_A2DP`, `TYPE_BLUETOOTH_SCO`, `TYPE_HEARING_AID`, `TYPE_BLE_HEADSET`, `TYPE_BLE_SPEAKER`, `TYPE_BLE_BROADCAST`) to "Bluetooth: <product name>"; wired types keep "Headphones". The readiness item for a connected Bluetooth output uses the same name ("Alerts play on Bluetooth: Phonak Audéo") with the fix "Always on the phone speaker"; it stays a warning. The minimum start step applies to every Bluetooth type. The fallback hint on disconnect names the type ("Bluetooth disconnected, alerts now on the phone speaker"). No "hearing aid" label (owner, 2026-12-05).

### D6 Test alert question

With the setting on, the test alert sheet asks "Did your watch or other device react?" (Yes / No). No shows the help text, which lists what the spike measured. The answer is not stored and changes no setting.

## Accessibility analysis

| Parent need         | Paths that cover it                                                                                                                         | Gaps that stay                                                                                                                                                              |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Deaf                | Watch vibration per step; Android flash notifications; bed shaker or light alarm through notifications or through `add-local-alert-outputs` | Untested devices; a watch off the wrist or out of range; a deaf parent asleep without a watch or shaker misses noise alerts with "Vibrate only" on a phone under the pillow |
| Hard of hearing     | Bluetooth hearing aids by name with the minimum start step; phone sound up to full volume; watch                                            | Hearing aids taken off at night (the readiness warning stays); no stronger sound than the phone's maximum                                                                   |
| Deep sleeper        | Repeating tone and volume steps (`rework-noise-alerting`); watch per step; bed shaker through outputs                                       | A watch that vibrates gently; depends on the device                                                                                                                         |
| Motor limits        | Pause and Listen on the watch, the notification and the Quick Settings tile (`add-quick-settings-tile`)                                     | Watch buttons are small; no voice control of Pause (backlog `IDEA` if asked)                                                                                                |
| Screen reader users | Existing alert announcements; the Undo window of 30 s with a screen reader                                                                  | Watch screen reader behaviour not measured                                                                                                                                  |

The connection alarm uses all channels outside any setting, so its re-alerts reach the same paths.

## Privacy and security effect

- The alert notification text is already "noise" only, never a cause; the public version on the lock screen and on a locked watch shows no detail. Bridging moves this text over the companion app's Bluetooth link to the watch; vendor companion apps (for example Garmin Connect) or Gadgetbridge read it through Android's notification access, which they already have for every app. No GuardedSleep data goes to a network service through this change.
- The setting off keeps notifications off paired devices; apps with notification access on the phone still see them (spec, help text).
- No change to AGENTS.md §7; no new permission (no Wear OS or Play Services dependency).
- **Layers:** `platform` (`AlertNotifications`, `AlertChannels` if C, route naming facts), `ui-contract` (setting and readiness models), `app` (setting switch, test sheet question, help text). No core or binding change.

## Role reviews

UX and accessibility review (2026-12-05): see "Review findings" below.

## Risks / Trade-offs

- [A watch that vibrates every 20 s may wake a partner] → the setting turns it off; "Vibrate only" keeps its risk warning.
- [Bridging behaviour differs per vendor and changes with updates] → measured on the emulator only; the help text says what was tested; D4's test pins our side.
- [Re-posting may re-trigger heads-up on the phone] → the phone already shows the full-screen alert; the spike checks that a re-post does not restart the phone's own feedback.

## Discarded alternatives

- A Wear OS app (owner, 2026-12-05: no watch app; backlog `IDEA` with a "parent device lost" alarm).
- Counting the watch as sound, so that "Vibrate only" with a watch is not risky (owner, 2026-12-05: the watch never makes a setting safer).
- A "hearing aid" label or the term ASHA in the UI (owner, 2026-12-05: confusing; the device name is understood by everyone).
- Own BLE drivers for bed shakers (no device to test; notifications and smart home outputs cover them).
- A new notification per step (D1 B) and a vibrating channel for paired devices (D1 C), unless the spike forces them.
