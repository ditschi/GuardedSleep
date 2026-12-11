# Example map

Owner decisions on 2026-12-11 (chat, four questions): monitor screen over the lock screen rather than a richer notification or a widget; Pause and push-to-talk work without unlocking; the status shows connection state, live noise level, pause and gentle phase, and baby battery; parent and baby devices both show it. The examples below are proposals until the owner confirms them.

## Rule: While a session runs, waking the phone shows the GuardedSleep status over the lock screen instead of the system lock screen.

### Examples

- proposed: The parent monitors with the monitor screen in front and presses the power key at 23:00; at 03:00 a tap on the power key shows the GuardedSleep status, with no unlock.
- proposed: The parent locked the phone while another app was in front; the wake shows the system lock screen with the ongoing GuardedSleep notification; a tap on that notification opens the status over the lock screen, with no unlock.
- proposed: Swiping up or Back on the status shows the system lock screen; after an unlock the app opens on the monitor screen.
- proposed: Monitoring was stopped at 07:00; at 07:05 a wake shows the system lock screen, not the status.
- proposed: A noise alert starts while the status is shown; the alert screen covers the status, as today.
- proposed: The status follows the system screen timeout; it does not keep the screen on.

### Questions

- [x] Android does not let an app start a screen from the background, so the status cannot appear by itself when another app was in front at lock time. Decided (agent, 2026-12-11, owner may overrule): the notification tap of example 2 is the path; forcing the monitor to the front would need a background-start exemption the app does not hold.

### Seam

DSL: Kotlin acceptance DSL (show-when-locked state of the activity while a session runs and after it ends); emulator gate for the real keyguard.

## Rule: The parent status shows the connection state, live noise level, pause, gentle window, after-talk listen and baby battery, and nothing else.

### Examples

- proposed: Connected, no pause: "Connected", the noise meter moving with the room, "Baby battery 64 %".
- proposed: Pause started at 03:10 by a tap: "Noise alerts paused until 03:20" with "End pause".
- proposed: Gentle window open until 03:25: "Gentle alerts until 03:25".
- proposed: 18 s after a talk ended: "Listening · 42 s" with Stop.
- proposed: Link lost for 25 s: "Reconnecting…" (neutral for the first ~20 s, the warning after that, as on the monitor screen).
- proposed: Baby battery at 12 %: "Baby battery 12 % · low" in the warning colour.

### Questions

- [x] Which items? Connection state, live noise level, pause and gentle phase, baby battery (owner, 2026-12-11).

### Seam

DSL: Kotlin acceptance DSL over the two-device harness; Roborazzi screenshot of the status.

## Rule: On the locked parent phone, Pause and push-to-talk work without an unlock; every other action asks for one.

### Examples

- proposed: A tap on Pause at 03:10 pauses noise alerts until 03:20 (the same 10 min as on the monitor screen), without an unlock; "End pause" ends it, without an unlock.
- proposed: Holding the talk button for 500 ms starts a talk as on the monitor screen; all talk-back limits (30 s, budget, trusted link) apply unchanged.
- proposed (failure): Someone taps Stop on the locked phone; Android asks for the unlock; they cancel; monitoring keeps running and nothing changed.
- proposed (failure): Someone taps Settings or Home on the locked phone; Android asks for the unlock; after a correct unlock the settings open.
- proposed (failure): A pause started on the locked phone is running and the baby device goes offline; the connection alarm rings as without the pause.
- proposed: The Quick Settings tile keeps asking for the unlock before a pause, as today.

### Questions

- [x] Which actions without unlock? Pause and talk (owner, 2026-12-11).
- [x] The tile and the lock-screen status would then behave differently for the same pause. Decided (agent, 2026-12-11, owner may overrule): the tile stays as it is; the owner chose "Pause and talk" for the status screen, and widening the unlock-free surface to the shade is a separate security decision.

### Seam

DSL: Kotlin acceptance DSL (pause and talk on the locked status, unlock requests for the rest); `parent-alerts` is a P0 capability, so the pause examples need this seam.

## Rule: The baby phone shows its dark kiosk over the system lock screen while it monitors.

### Examples

- proposed: The baby phone's screen timed out and the system lock engaged at 20:30; at 22:00 a tap on the power key shows the dark kiosk at minimum brightness ("Listening", "2 parents connected", "64 % · charging"), not the system lock screen.
- proposed: Hold-and-slide on that kiosk, then Stop: Android asks for the unlock; without it the baby keeps listening.
- proposed: Monitoring on the baby was stopped; the next wake shows the system lock screen.
- proposed: The kiosk over the lock screen never vibrates and stays at minimum brightness, as the kiosk does today.

### Questions

- [x] Today the kiosk shows the name of the connected parent device. Over the system lock screen the name must go (pairing rule). Decided (agent, 2026-12-11, owner may overrule): show the count ("1 parent connected", "2 parents connected") instead; it is the information a parent at the cot needs and carries no name.

### Seam

DSL: Kotlin acceptance DSL (baby role, show-when-locked kiosk, unlock request on Stop).

## Rule: Nothing shown over the lock screen names a connection, device or room.

### Examples

- proposed (failure): The parent's connection is named "Nursery" and the parent device is named "Mom's Pixel"; with both phones locked and monitoring, neither lock-screen status contains "Nursery" or "Mom's Pixel", nor an address or fingerprint.
- proposed: After an unlock, the monitor screen shows "Nursery" as today.

### Questions

- [x] Covered by the existing `pairing` rule; this adds the scenario for the new screens.

### Seam

DSL: Kotlin acceptance DSL (text of both lock-screen statuses with named pairings).
