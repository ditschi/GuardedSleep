# Example map

Owner decisions on 2026-12-11 (chat):

- The monitor shows over the lock screen; no richer notification and no widget.
- Pause and push-to-talk work without unlocking.
- The status shows the connection state, live noise level, pause and gentle phase, and baby battery.
- Parent and baby devices both show it.
- It is the normal monitor screen, identical to the unlocked one except that no real names appear (owner follow-up, same day).
- The examples below are confirmed ("Beispiele ok"). The three open questions were decided by the agent on its recommendation, and the owner accepted them with the examples.

## Rule: While a session runs, waking the phone shows the GuardedSleep monitor over the lock screen instead of the system lock screen.

### Examples

- confirmed: The parent monitors with the monitor screen in front and presses the power key at 23:00; at 03:00 a tap on the power key shows the GuardedSleep monitor, with no unlock.
- confirmed: The parent locked the phone while another app was in front; the wake shows the system lock screen with the ongoing GuardedSleep notification; a tap on that notification opens the monitor over the lock screen, with no unlock.
- confirmed: Swiping up or Back on the monitor shows the system lock screen; after an unlock the app opens on the monitor screen.
- confirmed: Monitoring was stopped at 07:00; at 07:05 a wake shows the system lock screen, not the monitor.
- confirmed: A noise alert starts while the monitor is shown over the lock screen; the alert screen covers it, as today.
- confirmed: The monitor over the lock screen follows the system screen timeout; it does not keep the screen on.

### Questions

- [x] Android does not let an app start a screen from the background, so the monitor cannot appear by itself when another app was in front at lock time. Decided: the notification tap of example 2 is the path; forcing the monitor to the front would need a background-start exemption the app does not hold.

### Seam

DSL: Kotlin acceptance DSL (show-when-locked state of the activity while a session runs and after it ends); emulator gate for the real keyguard.

## Rule: Over the lock screen the parent sees the same monitor screen as unlocked, without real names.

### Examples

- confirmed: The connection "Nursery" is connected, no pause runs, the baby battery is at 64 %. Over the lock screen the monitor shows the same connection state, live noise meter, pause or gentle banner, after-talk countdown and "Baby battery 64 %" as after an unlock. Only the monitored-device line reads "Baby device" instead of "Nursery".

### Questions

- [x] Which items? Connection state, live noise level, pause and gentle phase, baby battery (owner, 2026-12-11); the normal monitor screen already carries them all.

### Seam

DSL: Kotlin acceptance DSL over the two-device harness (locked and unlocked monitor show the same status lines).

## Rule: On the locked parent phone, Pause and push-to-talk work without an unlock; every other action asks for one.

### Examples

- confirmed: A tap on Pause at 03:10 pauses noise alerts until 03:20 (the same 10 min as on the unlocked monitor screen), without an unlock; "End pause" ends it, without an unlock.
- confirmed: Holding the talk button for 500 ms starts a talk as on the unlocked monitor screen; all talk-back limits (30 s, budget, trusted link) apply unchanged.
- confirmed (failure): Someone taps Stop on the locked phone; Android asks for the unlock; they cancel; monitoring keeps running and nothing changed.
- confirmed (failure): Someone taps Settings or Home on the locked phone; Android asks for the unlock; after a correct unlock the settings open.
- confirmed (failure): A pause started on the locked phone is running and the baby device goes offline; the connection alarm rings as without the pause.
- confirmed: The Quick Settings tile keeps asking for the unlock before a pause, as today.

### Questions

- [x] Which actions without unlock? Pause and talk (owner, 2026-12-11).
- [x] The tile and the locked monitor then behave differently for the same pause. Decided: the tile stays as it is; widening the unlock-free surface to the shade is a separate security decision.
- [x] Which pause controls count as "Pause"? Decided after the reviews (2026-12-11): the 10 min Pause tap, "End pause" and the undo of a pause; the 5 and 30 min chips and Listen ask for the unlock. No extra cap on repeated pauses: the owner accepted the exposure, and link loss always alarms.
- [x] Talk through the screen reader and a missing microphone permission over the lock screen? Decided: "Start talking" works on the monitor over the lock screen like the hold; a talk that first needs the microphone permission asks for the unlock before the permission dialog.

### Seam

DSL: Kotlin acceptance DSL (pause and talk on the locked monitor, unlock requests for the rest); `parent-alerts` is a P0 capability, so the pause examples need this seam.

## Rule: The baby phone shows its dark kiosk over the system lock screen while it monitors.

### Examples

- confirmed: The baby phone's screen timed out and the system lock engaged at 20:30; at 22:00 a tap on the power key shows the dark kiosk at minimum brightness ("Listening", "2 parents connected", "64 % · charging"), not the system lock screen.
- confirmed: Hold-and-slide on that kiosk, then Stop: Android asks for the unlock; without it the baby keeps listening.
- confirmed: Monitoring on the baby was stopped; the next wake shows the system lock screen.
- confirmed: The kiosk over the lock screen never vibrates and stays at minimum brightness, as the kiosk does today.

### Questions

- [x] Today the kiosk shows the name of the connected parent device, which must go over the system lock screen (pairing rule). Decided: show the count ("1 parent connected", "2 parents connected") instead.
- [x] What shows with no parent connected, and which kiosk lines carry names? Decided after the reviews: the same line reads "No parent connected"; the connection row of the kiosk (`baby_row_connection`) shows the neutral label too.

### Seam

DSL: Kotlin acceptance DSL (baby role, show-when-locked kiosk, unlock request on Stop).

## Rule: Nothing shown over the lock screen names a connection, device or room.

### Examples

- confirmed (failure): The parent's connection is named "Nursery" and the parent device is named "Mom's Pixel"; with both phones locked and monitoring, neither screen over the lock screen contains "Nursery" or "Mom's Pixel", nor an address or fingerprint.
- confirmed: After an unlock, the monitor screen shows "Nursery" as today.

### Questions

- [x] Covered by the existing `pairing` rule; this adds the scenario for the screens over the lock screen.
- [x] The alert screen already shows over the lock screen with the connection name, against the `pairing` rule. Decided after the Security Architect review: hide names there too while the keyguard is locked; the rule "nothing shown over the lock screen names a connection" covers it.

### Seam

DSL: Kotlin acceptance DSL (text of both screens over the lock screen with named pairings).
