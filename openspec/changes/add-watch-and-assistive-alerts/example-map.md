# Example map

<!-- Draft of 2026-12-05. Confirmed by the owner: the watch is always an extension of the parent
device and never makes a setting safer. Every `proposed:` example still needs the owner's
confirmation; several depend on the spike measurements. -->

## Rule: The watch is always an extension of the parent device; it never makes a setting safer.

### Examples

- confirmed: preset "Vibrate only" with a paired watch → still risky: the one-time warning, the state line and the chip appear exactly as without a watch (owner, 2026-12-05).
- proposed: the watch is out of range during an alert → the parent device alerts exactly as specified; nothing on the phone waits for or depends on the watch.

### Seam

Kotlin DSL over `TestPhones` (risk chip unchanged with the setting on).

## Rule: With alerts on paired devices on, the wrist is alerted at every step of the alert, not once.

### Examples

- proposed: preset "Sound and vibration", noise alert at t = 0 → the notification alerts at t = 0 (tone 0) and again at each `AlertToneDue` (t ≈ 22, 42, 62, 82 s) until Pause or Listen; after a reaction no further alert.
- proposed: connection alarm → the notification alerts at stage 2 and again at stage 3.
- proposed (failure): the parent pauses on the watch at t = 30 s → the pause starts on the parent device with its Undo; no further wrist alert for this event.
- proposed (failure): the setting is off → alert notifications are local-only and never shown on the watch.

### Questions

- [ ] Re-alert at every tone step (5 times) or only at the start and when sound starts? Depends on the spike: how a watch handles repeated alerts of one notification.
- [ ] Does the "Vibrate only" preset re-alert the wrist every 4 s with the phone's vibration repeat, or only at the steps? Proposal: steps only (about every 20 s).

### Seam

Kotlin DSL / Robolectric over `AlertNotifications` (notification posted with alert per tone event, `setLocalOnly` when off); real watch behaviour in the spike, not in CI.

## Rule: A hearing aid is a named, safe output route.

### Examples

- proposed: ASHA hearing aids connected, output "System default" → the state line says "Hearing aid"; the readiness check shows no headphones warning; the alert audio starts at the minimum step.
- proposed: LE Audio hearing aid (`TYPE_BLE_HEADSET` with the hearing-aid profile) → the same.
- proposed (failure): the hearing aid disconnects during an alert → the audio falls back to the phone speaker with the hint naming "hearing aid" (the fallback rule of `rework-noise-alerting`).

### Questions

- [ ] Does Android expose LE Audio hearing aids distinctly from LE Audio earbuds? To be checked in the spike; if not, only ASHA is named.

### Seam

Kotlin JVM tests over the route naming and readiness facts (`AudioDeviceInfo` type fakes).

## Rule: Assistive devices that follow phone notifications react to GuardedSleep alerts.

### Examples

- proposed: Android 14+ flash notifications on → the camera flash or screen flashes at each re-alert of a noise alert.
- proposed: a bed shaker whose companion app follows notifications from selected apps → it shakes at each re-alert.

### Questions

- [ ] Which concrete bed shaker or light alarm do we test with? The owner to pick or buy one.
- [ ] Is the existing screen flash option of `rework-noise-alerting` enough, or does Android flash notifications need a hint in the settings?

### Seam

Spike on real devices (documented in design.md); no CI seam.

## Rule: The test alert asks whether paired devices reacted.

### Examples

- proposed: setting on, test alert → the test sheet asks "Did your watch or other device react?" Yes / No; No shows the help text from the spike; the answer changes no setting.

### Seam

Kotlin DSL over `TestPhones`.
