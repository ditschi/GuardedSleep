# Example map

<!-- Draft of 2026-12-05. Confirmed by the owner: the watch is always an extension of the parent
device and never makes a setting safer. All examples confirmed by the owner on 2026-12-05 ("go ahead");
the wrist and flash examples are checked again by the spike. The owner has no smartwatch (2026-12-05):
the spike measures on the Wear OS emulator paired with an Android emulator; Galaxy Watch, Garmin
and Gadgetbridge are covered by documentation only and named untested. -->

## Rule: The watch is always an extension of the parent device; it never makes a setting safer.

### Examples

- confirmed: preset "Vibrate only" with a paired watch → still risky: the one-time warning, the state line and the chip appear exactly as without a watch (owner, 2026-12-05).
- confirmed: the watch is out of range during an alert → the parent device alerts exactly as specified; nothing on the phone waits for or depends on the watch. (owner, 2026-12-05)

### Seam

Kotlin DSL over `TestPhones` (risk chip unchanged with the setting on).

## Rule: With alerts on paired devices on, the wrist is alerted at every step of the alert, not once.

### Examples

- confirmed: preset "Sound and vibration", noise alert at t = 0 → the notification alerts at t = 0 (tone 0) and again at each `AlertToneDue` (t ≈ 22, 42, 62, 82 s) until Pause or Listen; after a reaction no further alert. (owner, 2026-12-05)
- confirmed: connection alarm → the notification alerts at stage 2 and again at stage 3. (owner, 2026-12-05)
- confirmed (failure): the parent pauses on the watch at t = 30 s → the pause starts on the parent device with its Undo; no further wrist alert for this event. (owner, 2026-12-05)
- confirmed (failure): the setting is off → alert notifications are local-only and never shown on the watch. (owner, 2026-12-05)

### Questions

- [x] Re-alert at every tone step (owner, 2026-12-05); the spike confirms that the Wear OS emulator alerts again on each update.
- [x] "Vibrate only" re-alerts the wrist at the steps only, about every 20 s (owner, 2026-12-05).

### Seam

Kotlin DSL / Robolectric over `AlertNotifications` (notification posted with alert per tone event, `setLocalOnly` when off); real watch behaviour in the spike, not in CI.

## Rule: A hearing aid is shown like any Bluetooth audio device, by the name the parent knows it by.

The owner rejected a technical term such as "ASHA" or "hearing aid route" (2026-12-05): parents with Bluetooth headphones would not understand it, and Android cannot reliably tell LE Audio hearing aids from earbuds. `rework-noise-alerting` already names a Bluetooth output by its system device name, which hearing-aid wearers and headphone users both recognise. This rule adds no route type of its own.

### Examples

- confirmed: hearing aids named "Phonak Audéo" connected, output "System default" → the state line says "Alerts on Bluetooth: Phonak Audéo", exactly like a speaker or earbuds; no text says "hearing aid" or "ASHA" (owner, 2026-12-05).
- confirmed: the readiness item for a connected Bluetooth output uses the same naming ("Alerts play on Bluetooth: Phonak Audéo") instead of "headphones", with the fix "Always on the phone speaker"; it stays a warning for hearing aids too, because they are often taken off at night. (owner, 2026-12-05)
- confirmed: the alert audio starts at the minimum volume step on every Bluetooth output (ear safety of `adapt-alert-volume-to-surroundings`), hearing aids included. (owner, 2026-12-05)
- confirmed (failure): the hearing aids disconnect during an alert → the audio falls back to the phone speaker and the hint names the type ("Bluetooth disconnected, alerts now on the phone speaker"). (owner, 2026-12-05)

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

- confirmed: setting on, test alert → the test sheet asks "Did your watch or other device react?" Yes / No; No shows the help text from the spike; the answer changes no setting. (owner, 2026-12-05)

### Seam

Kotlin DSL over `TestPhones`.
