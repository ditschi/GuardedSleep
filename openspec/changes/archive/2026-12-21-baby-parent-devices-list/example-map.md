# Example map

**Status: owner-confirmed 2026-12-19, review corrections confirmed 2026-12-21** (every example with these values; questions 1–4 answered with the recommended answer). Values come from the concept (owner OK 2026-12-19) and the built rules (join window 2 min, rejoin window 2 min, parent grace 5 min, 2 places).

Names: Mum's phone and Dad's phone (saved and trusted tonight), Grandma's tablet (saved, not connected tonight). Times are wall-clock times on one night; monitoring started 19:00.

## Rule: The baby unit shows one status per saved parent device, decided by the core

### Examples

- confirmed: Mum and Dad connected at 20:00 → rows "Mum's phone · Connected now.", "Dad's phone · Connected now."; Grandma's row "Not connected. Two devices are connected; only two can be at once." without a button.
- confirmed: Dad's network drops at 22:00 while Mum stays connected → at 22:03 Dad's row says "Reconnecting by itself." without a button; at 22:05 (grace over, released) it says "Not connected." with "Allow".
- confirmed: Mum is the only parent and drops at 23:00 → her row says "Reconnecting by itself." for as long as she is away, never "Not connected." (the last parent is never released).
- confirmed (failure guard, value corrected after the review, owner 2026-12-21): Dad is released at 22:05; the probe opens his link from 22:05:00 to 22:06:00 and again at 22:15 → during both his row stays "Not connected." with "Allow" (the probe is not "allowed").
- confirmed (owner 2026-12-21): At 19:01, inside the join window, Grandma's tablet has not connected yet → her row says "Waiting for this device." without a button.
- confirmed (owner 2026-12-21): Mum is the only parent and stops monitoring on her phone at 23:00 → her row says "Monitoring has stopped on this device." without a button.
- confirmed (owner 2026-12-21): Dad's phone can no longer show its pin (reinstalled) → his row says "Not connected. Pair this device again." without a button.
- confirmed (owner 2026-12-21): Dad's link is in a lasting failure that needs the user → his row says "Not connected." without "Allow".
- confirmed (owner 2026-12-21): The baby device is not monitoring → the parent device list on Home shows no status line.
- confirmed: The list never shows a tombstone (a removed device) or an invite in progress.

### Questions

- [x] 1. Is the status sentence enough, or should a row also show how long a device has been away (for example "Not connected since 22:00")? Answer: the sentence only; the existing last-used line stays as it is.

### Seam

Kotlin acceptance DSL over the two-device harness with the host core (row sentence and Allow per status); core unit tests for the status precedence underneath. Not caught: how the row looks (Roborazzi).

## Rule: "Allow" lets released parent devices back in for 2 minutes, with visible feedback

### Examples

- confirmed: Dad released at 22:05; at 22:10 someone taps "Allow" on Dad's row → Dad's row says "Can connect for 2 minutes. Open GuardedSleep on Dad's phone." until 22:12; Dad's phone connects at 22:11 → "Connected now."
- confirmed: Same, Dad does not open the app → at 22:12 his row goes back to "Not connected." with "Allow", no sound.
- confirmed: Dad and Grandma both released; "Allow" on Dad's row at 22:10 → both rows say "Can connect for 2 minutes …" (today's rejoin opens every released device; owner O2/D2).
- confirmed (failure): Mum and Dad connected, Grandma not connected → Grandma's row has no "Allow"; nothing the user can tap disconnects Mum or Dad.
- confirmed: A tap on "Allow" from the unlocked baby device never counts towards the 6 parent rejoins of the night.

### Questions

- [x] 2. Copy check: "Allow" / "Zulassen" as the button, "Can connect for 2 minutes. Open GuardedSleep on {name}." as the row sentence. Answer: yes.

### Seam

Kotlin acceptance DSL (two-device harness: baby taps Allow on a row, parent connects); core unit test for the window end. Not caught: real network timing (emulator gate not needed).

## Rule: The baby monitor screen names every connected parent device and has no join button

### Examples

- confirmed: Mum and Dad connected → "Connected: Mum's phone, Dad's phone"; Dad drops past grace → "Connected: Mum's phone".
- confirmed: Nobody connected → "No parent device is connected".
- confirmed: The unlocked baby screen shows the "Parent devices" button and no longer "Let another parent device join"; the parent screen keeps its remote "Let another parent device join".
- confirmed (failure guard): Over the system lock screen the kiosk still shows "N parents connected" and no names (`monitor-over-lock-screen`).

### Questions

- [x] 3. Order of names: in the order they connected tonight? Answer: yes.

### Seam

Kotlin acceptance DSL for the names; Robolectric/Roborazzi for the screen. Not caught: the real keyguard (emulator gate of `monitor-over-lock-screen`).

## Rule: A parent device that stays disconnected tells its user what to do at the baby device

### Examples

- confirmed: Dad's phone has had no connection for 5 minutes (22:05, the existing "Time to act now" prompt) → its help also says "It keeps trying by itself. If it stays disconnected: on the baby device, open Parent devices; if this device shows Allow there, tap it." (copy changed after the review, owner 2026-12-21: the only or last parent has no Allow, a web baby has no list)
- confirmed: Before 5 minutes the hint is not shown.

### Questions

- [x] 4. Show the hint from the 5-minute prompt on (not earlier)? Answer: yes.

### Seam

Kotlin acceptance DSL (parent offline for 5 minutes on the harness clock). Not caught: notification layout on a real device.
