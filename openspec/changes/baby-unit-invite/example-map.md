# Example map

**Status: owner-confirmed 2026-12-22** (question round Q1–Q12, answered "ok" to every recommended answer). Values come from the concept [`docs/concept/baby-unit-parent-devices.md`](../../../docs/concept/baby-unit-parent-devices.md) (J1, J3–J5, J7, §4.3, §4.5) and from the built invite rules (`parent-invite`: 5 minutes, 2 minutes, one open invite, 10 saved, 2 connected).

Names: Mum's phone (manager) and Dad's phone (saved and trusted), Grandma's tablet (new). Times are wall-clock times on one night; monitoring started 19:00. "Unlock" means hold-and-slide on the kiosk, after the system unlock where the baby phone has a screen lock.

Copy: where the built invite already has a sentence with the same meaning, that sentence is used (the owner confirmed the behaviour; the wording follows the existing keys, see design D6).

## Rule: The unlocked baby unit can add a parent device while it monitors

### Examples

- confirmed (Q1): 19:30, Mum connected. On the baby unit: unlock → "Parent devices" → "Add parent device" → a QR code with "Open GuardedSleep on the new device and scan this code." Grandma scans at 19:31 → the baby unit shows "Grandma's tablet wants to join", "Code: 4721", [Not this device] [Add] → "Add" → the list shows "Grandma's tablet · Connected now." Mum's phone stays connected the whole time and gets alerts as before.
- confirmed (Q5): Mum and Dad are both connected; "Add parent device" still shows a code, with "Two devices are connected; only two can be at once." above it. After "Add" Grandma's tablet is saved and her row says "Not connected. Two devices are connected; only two can be at once." Mum and Dad stay connected. When Dad leaves and is released, Grandma's row gets "Allow".
- confirmed (Q6, failure): 10 parent devices are saved → "Add parent device" shows no code but "This device already has 10 parent devices" and that one must be forgotten first; all 10 pairings stay.
- confirmed (Q9, failure): Mum has an invite open on her phone since 19:29; at 19:30 someone taps "Add parent device" on the baby unit → no code, "An invite is already open"; Mum's invite is untouched.
- confirmed (Q9, failure): the baby unit's own invite is open since 19:30; at 19:31 Mum taps "Invite a parent device" on her phone → her phone says "An invite is already open"; the baby unit's invite is untouched.
- confirmed (owner's party case, 2026-12-22): Mum's phone, the only parent device, ran out of battery at 22:00; at 22:10 someone adds a friend's phone at the baby unit → the code works with no parent connected, and the friend's phone gets alerts after "Add".
- confirmed (built rules, review 2026-12-22): a parent device that drops while the code shows changes nothing; a rejoin window opened by "Allow" keeps running next to the invite, and the waiting device takes no place before "Add"; over the system lock screen the action is not shown.
- confirmed (Q8): the baby phone has no screen lock; hold-and-slide unlocks the kiosk → "Add parent device" is offered and works. With a screen lock the system asks to unlock first.
- confirmed (built rule, AGENTS.md §9: the web baby stays single-parent): a browser as the baby unit offers no "Add parent device" while it monitors.

### Questions

- [x] Q8. Baby phone without a screen lock: allow adding with hold-and-slide plus the notices, or require a screen lock as on a parent device? Answer: allow it (a). A baby phone with a screen lock asks for the system unlock first, as for every kiosk action.

### Seam

Kotlin acceptance DSL over the two-device harness with the host core (a third device joins by the baby unit's invite); core unit tests for the inviter rules underneath. Not caught: the camera scan itself and how the screens look (Roborazzi, gate journey).

## Rule: The person at the baby unit confirms the new device by name and check code

### Examples

- confirmed (Q1): the confirmation shows the new device's name and the 4-digit code that the new device shows on its own screen; nothing is stored before "Add", and the new device gets no audio, alert or status while it waits.
- confirmed (Q4, attack): a stranger's phone scanned a photo of the code → the baby unit shows the name that phone sent, "Pixel 8 wants to join", "Code: 8806" (a device without a name is refused, so there is always a name); nobody in the room reads that code out → "Not this device" → that phone says "Not accepted. This device was not added. Ask for a new invite.", the baby unit stores nothing.
- confirmed (Q4, attack): two devices prove the same code within seconds → the invite is burned, nothing is stored, the baby unit says "Two devices tried to join. Start again." with "Show new code".
- confirmed (built rule, `parent-invite`): a joining device without a name is refused, "That device has no name. Name it on that device and start again."
- confirmed (Q11, failure guard): the baby unit opened the invite at 19:30 and Grandma's tablet proved it; Mum's phone (manager, connected) shows no confirmation for it, and a confirm message from Mum's phone changes nothing. Only the baby unit's "Add" stores the pairing.

### Questions

- [x] Q11. May a connected manager parent confirm an invite that was opened at the baby unit? Answer: no; the device that shows the code confirms.

### Seam

Core unit tests (`hub` invite tests: local inviter, a parent's `invite_confirm` is ignored, burn) and the Kotlin acceptance DSL for the visible sentences. Not caught: whether the people in the room really compare the codes.

## Rule: A baby-unit invite ends by time, by locking and by restart, and leaves nothing behind

### Examples

- confirmed (Q2): code shown at 19:30:00 with a countdown from 5:00; nobody scans → at 19:35:00 the code disappears, "The invite ran out. Start again." with "Show new code"; nothing is stored, and a later scan of that code is rejected as expired (built rule, `pairing` "Code expires").
- confirmed (Q2): Grandma's tablet proved the code at 19:31:00; nobody taps → at 19:33:00 the result is the same as "Not this device": nothing stored, the tablet says "Not accepted. …".
- confirmed (Q10): the code is on screen at 19:31 and someone locks the baby unit (kiosk lock or power key) → the invite is cancelled; after unlocking, no code and no confirmation are shown and a scan of the old code is rejected.
- confirmed (review 2026-12-22, failure guard): the screen's last sign of being in front came at 19:31:05 → the core ends the invite at 19:31:20, and an "Add" at 19:31:25 stores nothing.
- confirmed (built rule): stopping monitoring while the code shows ends the invite; nothing is stored.
- confirmed (Q10): the app on the baby unit restarts while the code shows → the invite is gone; a device that had scanned sees its own timeout.
- confirmed (Q3, failure guard): the code screen has no "Copy", "Share" or "Save" action and blocks screenshots; no log line, Intent, notification or stored record of the baby unit contains the invite text.

### Questions

- [x] Q2. Same times as the invite from a parent device (5 minutes to scan, 2 minutes to confirm)? Answer: yes.
- [x] Q3. Only a QR code while monitoring, no copyable text? Answer: yes; a copyable code would be a remote invite, which stays deferred.

### Seam

Core unit tests with the test clock for both deadlines and the cancel; a Robolectric test for the screen (no copy action, `FLAG_SECURE`, cancel on kiosk lock). Not caught: process death on a real phone (the pending link lives only in memory, so there is nothing to restore).

## Rule: The kiosk stays dark and quiet during an invite, and does not lock while it is in front

### Examples

- confirmed (Q10): the code screen opens at about 10 % brightness; "Make code brighter" raises it; closing the invite by "Add", "Not this device", "Cancel", timeout or lock restores the kiosk brightness.
- confirmed (Q10): the code is on screen and nobody touches the baby unit for 60 s → the kiosk does not lock (the 30 s auto-lock is paused while the code or the confirmation is in front); 30 s after the invite ended and the last touch, it locks as usual.
- confirmed (Q10, failure guard): scan, confirmation, "Add" and every error make no sound and no vibration on the baby unit.

### Questions

- [x] Q10. Pause the 30 s auto-lock while code or confirmation is in front? Answer: yes; it ends with the invite, at the latest after 5 + 2 minutes.

### Seam

Robolectric tests on the baby screens (auto-lock, brightness request, no haptics); Roborazzi for the two new screens. Not caught: the real panel brightness.

## Rule: Adding at the baby unit is visible to every connected parent

### Examples

- confirmed (Q7): Grandma's tablet was added at 19:31 while Mum is connected → Mum's phone shows "A parent device was added or removed" until she acknowledges it, with one quiet notification; neither contains "Grandma".
- confirmed (Q7): the baby unit's list shows under Grandma's row "Added today at 19:31"; 24 hours later the usual last-used line is back; the baby unit counts the add in "Tonight: 1 change".
- proposed (Q13): at 02:00 the row says "Added yesterday at 19:31".
- confirmed (Q7, concept J7): a babysitter adds her own phone at 23:14 on a baby phone without a screen lock → both parents' phones show the notice, and the row says "Added today at 23:14".

### Questions

- [ ] Q13. After midnight "Added today at 19:31" is wrong. Proposed: "Added yesterday at 19:31" from 00:00 until the 24 hours are over (the delta spec already says so; it changes if the owner answers otherwise).
- [x] Q7. Notice without the name on the parents' phones, name and time only in the baby unit's list? Answer: yes.

### Seam

Kotlin acceptance DSL (notice on the second parent device, row line with the test clock); core unit test that an add through the baby unit counts as a change. Not caught: the notification on a locked real phone.

## Rule: A browser can be the new device, by scanning inside the web client

### Examples

- confirmed (Q12): a friend opens the web client in her phone's browser, chooses the parent role and scans the baby unit's code with the scanner on the page → the baby unit shows her browser's device name and code → "Add" → she is connected. She closes the tab → nothing of the pairing stays on her phone; her row stays on the baby unit until someone forgets it.
- confirmed (fact, checked 2026-12-22): scanning the code with the phone's own camera app shows text and opens nothing. The code is the invite text, not a link.

### Questions

- [x] Q12. Should a browser be able to join through the baby unit's code? Answer: yes. Checked in the code: the web client already joins by its own scanner (`ParentPairScreen.svelte`); a code that opens the web client by itself would have to be a link with the key in it, which AGENTS.md §7.2 forbids. Left as it is; told to the owner.

### Seam

Guard test in Vitest on the web controller: the joiner's path is the one built for an invite from a parent device (check code shown at once, waits for the answer, "Not accepted" on a refusal); the joiner cannot tell who opened the invite, so the web client needs no new code. Not caught: the camera in a real mobile browser.
