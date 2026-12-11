# Example map

**Status: NOT owner-confirmed.** Confirmed input is only the owner follow-up of 2026-12-11: limits stay (2 connected, 5 saved, "places full"); the baby device can give parent devices the permission to manage it; a manager can e.g. remove other parent devices that cannot manage themselves, to free a place in an emergency; good UX. Everything below is `proposed`.

## Questions for the owner

- [ ] 1. **Does the first paired parent become a manager by default?** Recommended: yes, but only when the baby device has no manager yet; every later parent starts without it, and it is changed only on the baby device. Otherwise nobody could use the feature before someone visits the baby device. Existing saved parents start without it.
- [ ] 2. **Can a manager remove another manager?** Recommended: no (a stolen manager phone could not strip the other parent), and nobody removes themselves through this screen (they use their normal "Forget"). A manager is demoted or removed only at the baby device. Alternative: managers may remove each other with a second confirmation.
- [ ] 3. **Only managers may invite (`parent-invites-parent`)?** Recommended: yes. It limits the stolen-phone risk (R1) to manager phones and keeps one clear rule: managers manage places, including adding.
- [ ] 4. **May a manager remove a parent device that is connected right now, even in a night with a running alert?** Recommended: yes (that is the emergency: both places held); if the removed parent holds a noise claim, the claim ends and the alert continues; the removed device is told at once; the confirmation dialog names the device and says it cannot be undone.

## Rule: Only the baby device grants or revokes the manager permission

### Examples

- proposed: On the unlocked baby device, the parent list shows "Mum's phone" with a switch "May manage this baby device" on and "Dad's phone" off; the user turns it on for Dad; Dad's phone shows "Manage places" at its next connection.
- proposed: The first parent paired on a fresh baby device is a manager; the second is not.
- proposed (failure): A parent sends "grant manager" for itself; the baby device has no such message and ignores it.
- proposed (failure): A manager is revoked on the baby device while it shows the Manage places screen; its next action is refused and the screen closes.

### Seam

Core and simulation (pairing record, hub); Kotlin acceptance DSL for the switch.

## Rule: A manager can remove a non-manager parent, from its own unlocked device

### Examples

- proposed: Mum (manager, connected) opens Manage places: "Mum's phone, connected, manager", "Dad's phone, connected", "Grandma's tablet, not connected"; she taps Remove on Grandma's tablet, confirms "Remove Grandma's tablet? It can't listen any more. It can only come back with a new code from the baby device. This cannot be undone."; the baby device deletes the pairing and 4 saved become 3 in the list.
- proposed: Mum removes Dad's phone while Dad is connected; Dad's phone shows "Mum removed this device from the baby device. To listen again, add it on the baby device" and stops; his place is free at once.
- proposed (failure): Mum's phone is locked; Manage places asks to unlock first; a remove request sent with the device locked is never sent.
- proposed (failure): Mum is not a manager; "Manage places" is not offered and a forged `remove_parent` from her link is ignored.
- proposed (failure): Mum tries to remove Dad, who is also a manager; the Remove button is missing and a forged request is refused with "Only the baby device can do that".
- proposed (attack): A device with mum's PSK but not her parent secret sends `remove_parent`; ignored.
- proposed (attack): A compromised manager removes parents in a loop; after the third removal in a session the baby device refuses with "No more removals tonight".
- proposed: The removed device had a noise claim at the moment of removal; the claim ends and the other parent's alert continues.

### Seam

Core and simulation (authorisation, limits, claim end, authenticated removed notice); Kotlin acceptance DSL for the screen, confirmation and unlock rule.

## Rule: A manager can free a place straight from "places full"

### Examples

- proposed: Mum and dad are connected, grandma (a manager) starts monitoring and gets "places full"; her screen offers "Free a place"; she sees mum and dad, removes dad's phone (not a manager) after confirming, and then taps "Connect"; she is listening within 20 seconds.
- proposed: The management session lasts 2 minutes, carries no audio, no alerts and no status; a non-manager in "places full" sees only today's notice.
- proposed (failure): Grandma, a manager, waits 3 minutes; the management session is closed and "places full" is shown as today.
- proposed (attack): Someone holding an old pairing of the baby device sends a forged "manage allowed"; the parent ignores it because it is not authenticated for the current attempt.

### Seam

Core and simulation (management-only link, places); Kotlin acceptance DSL for the notice.

## Rule: Everyone sees what happened; names stay off the lock screen

### Examples

- proposed: After a removal the baby kiosk shows "1 parent device removed" and the other connected parents get a silent notice "A parent device was removed"; none contains the removed device's name on a lock screen.
- proposed (failure guard): No notification, lock-screen text or log line contains a parent device name or the removed device's secret.
- proposed: A list sent to a manager carries device names only inside the DataChannel and never to a non-manager.

### Seam

Kotlin acceptance DSL; core for the messages and canary scan.
