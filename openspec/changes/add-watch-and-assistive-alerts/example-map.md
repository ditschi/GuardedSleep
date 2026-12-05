# Example map

<!-- Draft of 2026-12-05. Confirmed by the owner: the watch is always an extension of the parent
device and never makes a setting safer. All examples confirmed by the owner on 2026-12-05 ("go ahead");
the wrist and flash examples are checked again by the spike. The UX review (2026-12-05) changed the
examples now marked `confirmed (review)`; the owner confirmed them and the open questions on 2026-12-05. The owner has no smartwatch (2026-12-05):
the spike measures on the Wear OS emulator paired with an Android emulator; Galaxy Watch, Garmin
and Gadgetbridge are covered by documentation only and named untested. -->

## Rule: The watch is always an extension of the parent device; it never makes a setting safer.

### Examples

- confirmed: preset "Vibrate only" with "Also alert on my watch and wearables" on → still risky: the one-time warning, the state line and the chip appear exactly as without a watch (owner, 2026-12-05).
- confirmed: the watch is out of range during an alert → the parent device alerts exactly as specified; nothing on the phone waits for or depends on the watch. (owner, 2026-12-05)

### Seam

Kotlin DSL over `TestPhones` (risk chip unchanged with the setting on).

## Rule: With alerts on paired devices on, the wrist is alerted at every step of the alert, not once.

### Examples

- confirmed (review): preset "Sound and vibration", noise alert at t = 0 → the notification is posted with alerting at t = 0, 20, 40, 60 and 80 s (core step clock `NotificationRealertDue`, at most 5 per event), not after that. Replaces "at each `AlertToneDue`", which does not exist without sound.
- confirmed (review): preset "Vibrate only" → the same wrist steps at 0, 20, 40, 60 and 80 s, although no tone plays (owner's "Vibrate only alerts the wrist at the steps").
- confirmed (review): preset "Vibrate first" → the same wrist steps, so the wrist is alerted at 0, 20 and 40 s before the tone at 60 s.
- confirmed (review): Listen at t = 30 s → no further wrist alert for this event.
- confirmed (review): connection alarm → the notification alerts at escalation level 2 and again at level 3 (`link-supervision`).
- confirmed (review) (failure): the parent pauses on the watch at t = 30 s → the pause starts like a Pause on the phone during an alert: it acknowledges the event and offers **no Undo** (`rework-noise-alerting`); the alert stops on every device; no further wrist alert.
- confirmed (failure): the setting is off → alert notifications are local-only and never shown on the watch. (owner, 2026-12-05)

### Questions

- [x] Re-alert at every tone step (owner, 2026-12-05); the spike confirms that the Wear OS emulator alerts again on each update.
- [x] "Vibrate only" re-alerts the wrist at the steps only, about every 20 s (owner, 2026-12-05).
- [x] Cap the wrist re-alerts at 5 per event, matching the 5 volume steps (owner, 2026-12-05).
- [x] Setting name "Also alert on my watch and wearables" with the help line "Does not affect Bluetooth headphones or hearing aids" (owner, 2026-12-05).

### Seam

Kotlin DSL / Robolectric over `AlertNotifications` (notification posted with alert per tone event, `setLocalOnly` when off); real watch behaviour in the spike, not in CI.

## Rule: A hearing aid is shown like any Bluetooth audio device, by the name the parent knows it by.

The owner rejected a technical term such as "ASHA" or "hearing aid route" (2026-12-05): parents with Bluetooth headphones would not understand it, and Android cannot reliably tell LE Audio hearing aids from earbuds. `rework-noise-alerting` already names a Bluetooth output by its system device name, which hearing-aid wearers and headphone users both recognise. This rule adds no route type of its own.

### Examples

- confirmed: hearing aids named "Phonak Audéo" connected, output "System default" → the state line says "Alerts on Bluetooth: Phonak Audéo", exactly like a speaker or earbuds; no text says "hearing aid" or "ASHA" (owner, 2026-12-05).
- confirmed (review): the readiness warning says "Alerts play on Bluetooth: Phonak Audéo. You may miss alerts when it is off or not worn." with the fixes "Always on the phone speaker" and "Keep Bluetooth"; it stays a warning, because hearing aids are often taken off at night.
- confirmed (review): "Keep Bluetooth" for "Phonak Audéo", later earbuds "Pixel Buds" → no warning for the hearing aids, the warning for the earbuds.
- confirmed (review): a Bluetooth output with an empty name → "Alerts on Bluetooth: Bluetooth device"; two hearing aids with the same name → the name once.
- confirmed: the alert audio starts at the minimum volume step on every Bluetooth output (ear safety of `adapt-alert-volume-to-surroundings`), hearing aids included: this change only makes every Bluetooth type count as Bluetooth. (owner, 2026-12-05)
- confirmed (failure): the hearing aids disconnect during an alert at step 2 → the audio continues on the phone speaker at step 2 and the hint names the type ("Bluetooth disconnected, alerts now on the phone speaker"). (owner, 2026-12-05)

### Questions

- [x] Name hearing aids separately? No: the device name is clear to everyone; no "hearing aid" or "ASHA" in the UI (owner, 2026-12-05).

### Seam

Kotlin JVM tests over the route naming and readiness facts (`AudioDeviceInfo` type fakes, including `TYPE_HEARING_AID` and `TYPE_BLE_HEADSET` mapped to the Bluetooth naming).

## Rule: Assistive devices that follow phone notifications can react to GuardedSleep alerts, because the alert notifications follow Android's conventions for alarms.

The owner has no bed shaker or light alarm (2026-12-05): we cannot test one, so we build so that it can work and say so honestly.

### Examples

- confirmed: no bed shaker or light alarm is tested; the help text says devices that follow phone notifications should react, without naming tested products (owner, 2026-12-05).
- confirmed: every noise and connection alarm notification is posted with category alarm, the highest importance, visible on the lock screen (public version without detail), not local-only (unless the setting is off), and alerts again at each step, which is what notification-following apps and Android flash notifications listen for. (owner, 2026-12-05)
- confirmed: Android 14+ flash notifications on → the camera flash or screen flashes at each re-alert (checked on an emulator or the owner's phone, the one assistive path we can test). (owner, 2026-12-05)
- confirmed (failure): the parent turns "Show alerts on paired devices" off → assistive apps that read notifications still see them on the phone (local-only only affects bridging to other devices); the help text says so. (owner, 2026-12-05)

### Questions

- [x] Which bed shaker or light alarm do we test with? None (owner, 2026-12-05); best effort by convention.
- [x] Android flash notifications get one line in the help text, no setting (owner, 2026-12-05).

### Seam

Robolectric over `AlertNotifications` (category, importance, visibility, re-alert per step); flash notifications checked by hand in the spike; no CI seam for third-party devices.

## Rule: The test alert asks whether paired devices reacted.

### Examples

- confirmed (review): setting on, test alert → after its first question the sheet asks "Did your watch or other device react?" with "Yes", "No" and "I have no other device"; No shows the help text from the spike; the answer changes no setting.
- confirmed (review): setting off → no question about other devices.

### Seam

Kotlin DSL over `TestPhones`.
