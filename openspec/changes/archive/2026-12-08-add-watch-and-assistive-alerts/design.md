# Design

## Context

See proposal.md (Why) and the `parent-alerts` delta. Facts from the code today (`apps/android/platform/src/main/kotlin/org/guardedsleep/app/alerts/`):

- `AlertChannels`: the alarm channels `ALARM_NOISE` and `ALARM_LINK` are `IMPORTANCE_HIGH`, bypass Do Not Disturb, `lockscreenVisibility = PUBLIC`, and have **no sound and no vibration** (`setSound(null, alarmAttributes)`, `enableVibration(false)`): the app vibrates and plays itself.
- `AlertNotifications.noise()` and `.link()`: `CATEGORY_ALARM`, `PRIORITY_MAX`, `VISIBILITY_PRIVATE` with a public version without detail, a full-screen intent when allowed, and **`setOnlyAlertOnce(true)`** on every post. No `setLocalOnly`, so the notifications already bridge to a paired watch.
- `rework-noise-alerting` replaces the actions with Pause and Listen, emits `AlertToneDue { event_id, index }` at every volume step until a reaction, names a Bluetooth output by its system device name ("Alerts on Bluetooth: Kitchen Box") and adds the readiness item for a Bluetooth output. A Pause during a running alert acknowledges the event and offers no Undo. The volume steps start with the sound channel, so `AlertToneDue` never fires for "Vibrate only" or "Screen only" and fires from 60 s for "Vibrate first".
- `adapt-alert-volume-to-surroundings` already starts every Bluetooth output at the minimum step without an ambient measurement ("Headphones connected").
- The connection alarm has escalation levels 2 (from 60 s, `link_lost` alarm) and 3 (from 180 s) in `link-supervision`.
- A watch, a band's companion app, Gadgetbridge and assistive apps react to what the phone posts; a bridged notification follows the watch's own vibration settings, while "alert once" and a silent channel may suppress it. Nothing of this is measured yet, and the owner has no watch (2026-12-05).

## Goals / Non-Goals

**Goals:**

- The wrist (and any app that follows notifications) is alerted at every step of an alert, whatever the preset, with Pause and Listen, without changing what the phone itself does.
- One setting turns bridging off.
- Bluetooth hearing aids are handled like every Bluetooth output, by name.

**Non-Goals:**

- A Wear OS app, a watch as a parent device, own drivers for assistive devices.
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

### D0 Step clock in the core

The wrist steps cannot follow `AlertToneDue`, which only exists while sound plays (review finding 2), and a platform timer would be safety timing outside the core (AGENTS.md §5.1).

- A: a new core event `NotificationRealertDue { event_id, index }` (index 0 to 4), emitted by the same tick in `noise_housekeeping` at the alert start and every 20 s after it until a reaction, whatever the preset; Pause, Listen and the end of the event stop it. The platform re-posts on it only while the setting is on.
  - Pros: one clock for every preset, sans-IO, testable in the core with the existing trace tests; at most 5 events per alert.
  - Cons: a small core and `ffi` change (`just api-snapshot`); wrist steps (0, 20, 40 … s) are 2 s off the tones (0, 22, 42 … s).
- B: ask `rework-noise-alerting` to emit `AlertToneDue` also without sound.
  - Pros: no new event.
  - Cons: changes the meaning of a tone event other changes rely on (outputs, tone playback).
- C: a platform timer from `NoiseAlertStarted`.
  - Cons: safety timing in the platform, which AGENTS.md calls a bug.
- Recommendation: A. The cap of 5 matches the 5 volume steps of the phone (owner, 2026-12-05).
- Built (2026-12-08): a wrist step that comes due while the noise is no longer loud (`STILL_LOUD_MS`) is skipped, not replayed, the same way a missed tone is not replayed; a restart after a Pause of the same event keeps the steps already used, so the cap is per event.

### D1 Re-alert at each step

- A: re-post the same notification id at each `NotificationRealertDue` and at connection alarm levels 2 and 3, with `setOnlyAlertOnce(false)` for that post; every other update (text, actions) keeps `setOnlyAlertOnce(true)`.
  - Pros: one notification per alert, one place in `AlertNotifications`; the phone's own vibration and sound are app-driven and do not change.
  - Cons: depends on H2.
- B: a new notification id per step.
  - Pros: alerts on every watch, even one that ignores updates.
  - Cons: a stack of alert notifications on phone and watch; Pause on an old one must cancel all.
- C: a separate "paired devices" channel with vibration enabled.
  - Pros: the watch gets a channel with vibration if H1 is refuted.
  - Cons: the system would vibrate the phone too, on top of the app's own vibration, and against presets without vibration.
- Built (2026-12-08): A. The spike could not measure H2 (`spike-results.md`). The level 2 and 3 re-posts react to the escalation level the core reports; the platform keeps only a once-per-level flag, no timer.
- Recommendation: A. If H2 is refuted on the emulator, B with a group summary; C only if H1 is refuted and the phone's double vibration can be avoided, otherwise H1's limit goes into the help text.

### D2 Setting "Also alert on my watch and wearables"

A switch in the alert settings with the help line "Does not affect Bluetooth headphones or hearing aids", on by default, stored in `SettingsRepository`, test id `alert_wearables_switch`. Off posts the alert notifications with `setLocalOnly(true)`. It never changes the risk rule, the preset or the phone's own channels (spec "Paired devices never make a setting safer").

### D3 Actions on the watch

The actions are the existing notification actions of `rework-noise-alerting` (Pause, Listen) with broadcast `PendingIntent`s to the existing receivers; the watch bridge runs them on the phone. Pause from the watch starts the same pause as Pause on the phone during an alert: it acknowledges the event and offers no Undo (`rework-noise-alerting`); the pause notification of the phone bridges like any other. No watch-specific `WearableExtender` actions unless H4 shows the plain actions missing.

### D4 Alarm notification conventions

The alarm notifications keep `CATEGORY_ALARM`, the highest importance, the public version without detail, and are not local-only unless the setting is off. A Robolectric test pins these properties so that later changes cannot break the conventions that assistive apps and flash notifications rely on.

### D5 Bluetooth outputs and hearing aids

The route classification of `rework-noise-alerting` and `adapt-alert-volume-to-surroundings` maps every Bluetooth `AudioDeviceInfo` output type (`TYPE_BLUETOOTH_A2DP`, `TYPE_BLUETOOTH_SCO`, `TYPE_HEARING_AID`, `TYPE_BLE_HEADSET`, `TYPE_BLE_SPEAKER`) to Bluetooth, so the minimum start step and the fallback follow without new rules. `TYPE_BLE_BROADCAST` is not an output the alarm stream routes to on a parent phone; it maps to Bluetooth too, so that an unexpected route is never called the phone speaker. Wired types keep "Headphones".

- **One name source:** `AudioDeviceInfo.getProductName()`, the system device name; blank shows "Bluetooth device"; equal names of the active devices (two hearing aids) collapse to one.
- **Readiness:** "Alerts play on Bluetooth: Phonak Audéo. You may miss alerts when it is off or not worn." stays a warning with two fixes. "Always on the phone speaker" sets the output; "Keep Bluetooth" dismisses the warning for that device only, stored in `SettingsRepository` as a salted SHA-256 of the device address (never the name; AGENTS.md §7.6). Built (2026-12-08): Android 8.0 and 8.1 have no device address API, so there the hash is taken over the type and name instead; only the salted hash is stored. A deliberate hearing-aid wearer is not told to use a speaker they cannot hear (review finding 3).
- **Disconnect:** the audio continues at the current step on the phone speaker; the hint names the type.
- No "hearing aid" label (owner, 2026-12-05).

### D6 Test alert question

With the setting on, the test alert sheet asks after its first question "Did your watch or other device react?" with "Yes", "No" and "I have no other device" (test ids `test_alert_paired_yes`, `test_alert_paired_no`, `test_alert_paired_none`). No shows the help text, which lists what the spike measured. The answer is not stored and changes no setting. The test compresses the steps to 3 s, which a watch may rate-limit; the help text says a test only shows that the watch reacts at all, and the spike measures both the 3 s and the 20 s spacing (review finding 6).

## Accessibility analysis

Status words: **built** (exists or built in this change and tested in CI), **assumed, see spike** (depends on H1–H6), **planned** (another change).

| Parent need         | Paths that cover it                                                                                                                                                                       | Gaps that stay                                                                                                                                                                                                                           |
| ------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Deaf                | Watch vibration per step (assumed, see spike); flash notifications (assumed, see spike); bed shaker or light alarm through notifications (assumed) or `add-local-alert-outputs` (planned) | Untested devices; a watch off the wrist or out of range; a deaf parent asleep with "Vibrate only" on a phone under the pillow and no watch: the risky chip and the one-time warning are the only mitigation (built); no wrist after 80 s |
| Deafblind           | Watch vibration (assumed, see spike); phone vibration (built)                                                                                                                             | No light path helps; a bed shaker is the real answer and is untested                                                                                                                                                                     |
| Hard of hearing     | Bluetooth hearing aids by name, minimum start step and then the steps up to the system alarm volume (built); phone sound up to full volume (built); watch (assumed, see spike)            | Hearing aids taken off at night (the readiness warning stays unless "Keep Bluetooth"); hearing-aid volume is capped by the aid, not by the app                                                                                           |
| Low vision          | Alerts are sound and vibration first; existing large text and screen reader support (built)                                                                                               | Watch text size depends on the watch                                                                                                                                                                                                     |
| Photosensitivity    | Flash notifications are an Android setting the parent turns on; GuardedSleep adds no flashing of its own (built)                                                                          | A re-post every 20 s flashes up to 5 times per alert when flash notifications are on                                                                                                                                                     |
| Deep sleeper        | Repeating tone and volume steps (built, `rework-noise-alerting`); watch per step (assumed, see spike); bed shaker through outputs (planned)                                               | A watch that vibrates gently; depends on the device                                                                                                                                                                                      |
| Motor limits        | Pause and Listen on the watch (assumed, see spike), in the notification and in the Quick Settings tile (planned, `add-quick-settings-tile`)                                               | Watch buttons are small; no voice control of Pause (backlog `IDEA` if asked)                                                                                                                                                             |
| Cognitive load      | One switch, on by default; help in plain words; the test sheet asks one extra question only with the setting on (built)                                                                   | Vendor watch settings stay outside the app                                                                                                                                                                                               |
| Screen reader users | Existing alert announcements (built); a Pause from the watch offers no Undo, as on the phone during an alert                                                                              | Watch screen reader behaviour not measured                                                                                                                                                                                               |

The connection alarm uses all channels outside any setting, so its re-alerts reach the same paths.

## Privacy and security effect

- The alert notification text is already "noise" only, never a cause; the public version on the lock screen and on a locked watch shows no detail. Bridging moves this text over the companion app's Bluetooth link to the watch; vendor companion apps (for example Garmin Connect) or Gadgetbridge read it through Android's notification access, which they already have for every app. No GuardedSleep data goes to a network service through this change.
- The setting off keeps notifications off paired devices; apps with notification access on the phone still see them (spec, help text).
- No change to AGENTS.md §7; no new permission (no Wear OS or Play Services dependency).
- The "Keep Bluetooth" choice stores only a salted hash of the device address, never the name.
- **Layers:** `core` (`NotificationRealertDue`, D0) and its `ffi` export; `platform` (`AlertNotifications`, `AlertChannels` if C, route classification and naming facts); `ui-contract` (setting and readiness models); `app` (setting switch, test sheet question, help text).

## Role reviews

UX and accessibility review (2026-12-05). Every finding is answered; examples that changed are marked `confirmed (review)` in `example-map.md`; the owner confirmed them and every owner choice below on 2026-12-05.

### Review findings

| #   | Level     | Finding                                                                                | Answer                                                                                                                                                 |
| --- | --------- | -------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 1   | CRITICAL  | Pause from the watch "with Undo" contradicts `rework-noise-alerting`                   | Fixed: a watch Pause is a Pause during an alert, acknowledges the event, offers no Undo (spec, D3). Owner confirmed; an Undo notification is discarded |
| 2   | CRITICAL  | `AlertToneDue` does not fire for "Vibrate only" or before the sound of "Vibrate first" | Fixed: core step clock `NotificationRealertDue` (D0); scenarios for both presets. Owner confirmed (core change)                                        |
| 3   | CRITICAL  | "Always on the phone speaker" is the wrong fix for hearing-aid wearers                 | Fixed: second fix "Keep Bluetooth" per device; warning text names the risk (D5). Owner confirmed                                                       |
| 4   | IMPORTANT | The setting name suggests it affects hearing aids                                      | Fixed: "Also alert on my watch and wearables" with the help line; test id `alert_wearables_switch`. Owner confirmed                                    |
| 5   | IMPORTANT | Test question needs a third answer and an order                                        | Fixed: "I have no other device", asked after the first question; test ids (D6)                                                                         |
| 6   | IMPORTANT | 3 s test steps differ from 20 s                                                        | Fixed: the spike measures both; the help text says what a test shows (D6)                                                                              |
| 7   | IMPORTANT | "About" times and undefined stages                                                     | Fixed: exact times 0, 20, 40, 60, 80 s from D0; escalation levels 2 and 3 of `link-supervision`                                                        |
| 8   | IMPORTANT | THENs claim watch behaviour that CI cannot see                                         | Fixed: THENs assert the post (alerting, local-only, listener delivery); watch behaviour lives in `spike-results.md`                                    |
| 9   | IMPORTANT | Minimum start step duplicates `adapt-alert-volume-to-surroundings`                     | Fixed: this change only classifies every Bluetooth type as Bluetooth; the disconnect scenario names the step that continues                            |
| 10  | IMPORTANT | Name source; empty names; two hearing aids                                             | Fixed: `getProductName()`, "Bluetooth device", collapsed duplicates; two scenarios                                                                     |
| 11  | IMPORTANT | Uncapped wrist alerts wake a partner; Pause and the partner                            | Fixed: at most 5 per event (owner confirmed); Pause stops the alert on every device (spec)                                                             |
| 12  | IMPORTANT | Accessibility table misses deafblind, low vision, photosensitivity, cognitive load     | Fixed: rows added                                                                                                                                      |
| 13  | IMPORTANT | Table mixes built, planned and assumed paths                                           | Fixed: status words per path; hearing-aid volume caveat                                                                                                |
| 14  | IMPORTANT | Deaf parent with "Vibrate only" and no watch                                           | Fixed: named as a gap with the risky chip as mitigation                                                                                                |
| 15  | IMPORTANT | The watch has no Undo                                                                  | Fixed with finding 1: no Undo anywhere for a Pause during an alert                                                                                     |
| 16  | MINOR     | Plain help text                                                                        | Fixed: "in plain words" in the spec; slice 4 reviews the copy                                                                                          |
| 17  | MINOR     | Public lock-screen text as a locale key                                                | Fixed: slice 4 pins the public text key and tags it `critical`, because it is alert copy                                                               |
| 18  | MINOR     | `TYPE_BLE_BROADCAST`                                                                   | Decided: maps to Bluetooth so it is never called the phone speaker (D5)                                                                                |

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
- Wrist steps from `AlertToneDue` (D0 B) or a platform timer (D0 C).
- An Undo notification after a Pause from the watch (review finding 1): it would break the rule that a Pause during an alert acknowledges the event.
- A separate "minimum start step" requirement for hearing aids: `adapt-alert-volume-to-surroundings` already covers every Bluetooth output (review finding 9).
- "Show alerts on paired devices" as the setting name (review finding 4: suggests it affects hearing aids).
