# Example map

**Status: NOT owner-confirmed.** Every example below is `proposed`. The owner request of 2026-12-11 (a parent can invite another parent without touching the baby device, only while the inviting screen is unlocked) is the only confirmed input. Specs and tasks are drafts until the owner answers the questions.

## Questions for the owner

Each has a recommended answer; "Recommended" is what design.md and the draft specs assume.

- [ ] 1. **Does the inviter confirm the joiner before it gets any audio?** After the new device scanned the code, mum's phone shows "Grandma's tablet wants to join" with "Add" / "Not this device" (2 min). Without this step, anyone who photographs the QR code within 5 minutes can join first. Recommended: yes (one extra tap on the already unlocked phone).
- [ ] 2. **Is "unlocked" enough, or should creating an invite also ask for a fresh unlock (PIN, fingerprint)?** A thief holding a phone that was left unlocked and still connected could enrol a device. Recommended: unlocked is enough, as asked; the baby device and the other parent show a notice, and "Not my device" removes it. A fresh unlock prompt can follow if wanted (it needs a biometric dependency decision).
- [ ] 3. **Web parent as inviter?** A browser cannot tell whether the phone or laptop is locked. Recommended: not in this change; a web device can still be invited (scan or paste) and shows the notices.
- [ ] 4. **Allow an invite while two parents already hold both places?** The new device would get "places full" until one of them disconnects. Recommended: allow it; the inviter's screen says "It connects when a place is free".
- [ ] 5. **QR only, or also a copy or share button?** Copy and share would make a remote invite through a messenger easy (a screenshot of the QR can be sent anyway, but not by one tap). Recommended: QR only (screen capture is blocked while it shows); the new device can still paste text it received some other way.
- [ ] 6. **Limits and notice:** 5 minutes valid, one open invite, at most 3 manage actions per night shared with removals, a persistent notice (one quiet notification, no alarm sound) on the baby device and the other parent after "Add". Recommended: as listed.

## Rule: Only a connected, trusted parent device with an unlocked screen can ask for an invite

### Examples

- proposed (new, depends on `parent-manager-role` question 3): Dad's phone is connected and unlocked but is not a manager; "Invite a parent device" is not offered and a request from it is ignored by the baby device.
- proposed: Mum is connected, the monitor is open and the phone is unlocked; she taps "Invite a parent device"; a QR code with a 5-minute countdown appears and the baby device is not touched.
- proposed: Mum's phone shows the monitor over the lock screen (`monitor-over-lock-screen`) at 03:00; "Invite a parent device" asks to unlock first; after the unlock the invite is created.
- proposed (failure): Mum's invite QR is on screen at 03:00:00; she presses the power key at 03:00:20; the QR disappears, the invite is cancelled, and waking the phone shows no code.
- proposed (failure): Mum's link is down (no connection to the baby device); "Invite a parent device" is not offered and says "Connect to the baby device first".
- proposed (failure): A parent device that is paired but has not been trusted in this session (never verified) cannot ask: the baby device ignores the request and shows nothing.
- proposed (attack): A device holding only mum's PSK, not her parent secret, sends `invite_request`; the baby device ignores it.
- proposed: On the web client there is no "Invite a parent device" action.

### Seam

Core and simulation for who may ask (hub and link); Kotlin acceptance DSL for the unlock rule and the cancel on lock; emulator gate for the real keyguard.

## Rule: The invite is physical, short-lived and single-use

### Examples

- proposed: The QR code is valid for 5 minutes; at 5:00 it disappears and a scan of it afterwards is rejected as expired.
- proposed: Grandma's tablet scans the code at 02:10 and pairs; the same code scanned by a third device at 02:11 is refused.
- proposed: The invite screen has no "Copy" and no "Share"; screenshots of the screen are blocked.
- proposed: The invite text and its PSK are never written to disk on mum's phone, in a log, an Intent or a URL; closing the screen clears them from memory.
- proposed (attack): A bystander photographs the code and scans it at 02:12 before grandma; mum's phone shows "Unknown tablet wants to join" and mum taps "Not this device"; nothing is stored on the baby device.
- proposed: The code carries the same fields as a baby-made invite (`v`, `k`, `m`, `x`), at most 300 bytes, with the baby device's own mailboxes, including a LAN mailbox when the baby offers one.

### Seam

Core (invite codec, expiry, single use); simulation (scan after pin); Kotlin acceptance DSL for the screen rules (no copy, `FLAG_SECURE`).

## Rule: The new parent device gets its own pairing, never a copy of the inviter's secrets

### Examples

- proposed: The baby device builds a fresh PSK for the invite; mum's phone only displays it; grandma's tablet pairs with it, pins its own random parent secret, and mum's pairing keeps its PSK, room and pin.
- proposed: Later mum's pairing is forgotten on the baby device; grandma still connects without a new scan.
- proposed (attack): Mum's PSK and parent secret are not part of the invite, the offer message or any log line; a log-canary scan of the simulation finds neither.
- proposed (attack): Grandma's tablet cannot connect with the invite PSK alone after the pin was stored, without its own parent secret (existing "Parent pin").

### Seam

Core and simulation (pairing, pin, canary scan).

## Rule: The inviter confirms the joiner; an unconfirmed device leaves no trace

### Examples

- proposed: Grandma's tablet pairs at 02:10; mum's phone shows "Grandma's tablet wants to join"; mum taps "Add"; the baby device stores the pairing and grandma connects (or gets "places full" when mum and dad hold both places).
- proposed: Mum taps "Not this device"; the baby device discards the pin, stores nothing, opens no microphone path; grandma's tablet says "The invite was not accepted" and she can scan a new code.
- proposed (failure): Mum does not answer within 2 minutes; same result as "Not this device".
- proposed (failure): Mum's phone loses the network after the scan and before "Add"; the unconfirmed pin is dropped when the invite window ends; nothing is stored.
- proposed: While waiting for the confirmation, the new device receives no audio, no alert and no device status.
- proposed: The baby device restarts between the scan and "Add"; the pending pin is gone and the new device is told to scan again.

### Seam

Core (hub: pending link, no microphone path before confirmation, nothing persisted) and simulation; Kotlin acceptance DSL for the confirm dialog.

## Rule: The joiner shows a check code and a second device burns the invite

### Examples

- proposed: Grandma's tablet shows the code 4821 after it scanned; mum's phone shows "Grandma's tablet wants to join" with the same code; mum compares and taps "Add".
- proposed (attack): A stranger with a photo of the QR code pairs under the name "Grandma's tablet"; its code differs; mum taps "Not this device".
- proposed (attack): Two devices prove the same invite within seconds; the invite is burned, nothing is stored and mum sees "Two devices tried to join. Start again."
- proposed (failure): A device sends an empty name; it is refused.
- proposed: After "Not this device" the new device deletes its prepared pairing and offers "Try again" at most 3 times.
- proposed (failure): Mum is on the lock screen; the action asks to unlock and sends nothing; after the unlock she taps it again.
- proposed (failure): The baby unit is too old; the action says "Update the baby device to use this".

### Seam

Core and simulation (burn rule, refusal); Kotlin acceptance DSL for the code, the lock rule and the capability bit.

## Rule: Limits and places

### Examples

- proposed: The baby device holds 10 saved parent pairings; "Invite a parent device" says "10 parent devices are saved. Forget one on the baby device first, or ask a manager to remove one that is not connected." and creates no invite.
- proposed: The baby device holds 4 pairings; one open invite counts as the fifth place, so a second request while it is open is refused with "An invite is already open".
- proposed: The 4th invite request in one session (after three offered, even cancelled ones) is ignored and the parent sees "No more invites tonight"; a new session starts a new count.
- proposed: Mum and dad are connected and grandma's tablet joins; grandma gets "places full" (existing notice) and the inviter's screen said before the scan "It connects when one of you disconnects".
- proposed (attack): A trusted parent device requests an invite every 10 seconds all night; at most 3 invites are ever offered and no further mailbox is opened.
- proposed: The baby device is a web baby device (single parent); the action is not offered.

### Seam

Core and simulation (limits and counts); Kotlin acceptance DSL for the messages.

## Rule: Everyone else can see that a parent device was added, and the baby device can remove it

### Examples

- proposed: After "Add", the baby kiosk shows "2 parent devices saved" (no name on the lock screen) and dad's phone shows "A parent device was added" without a sound.
- proposed: The person at the cot taps "Not my device" on the baby device; the new pairing is forgotten and its device must be invited again.
- proposed (failure guard): No notification, lock-screen text or log line contains the new device's name or any part of the invite.

### Seam

Kotlin acceptance DSL (notice, names off the lock screen); core for the notice message.
