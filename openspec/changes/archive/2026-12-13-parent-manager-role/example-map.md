# Example map

**Status: owner-confirmed 2026-12-11.** The owner answered every question below with the recommended answer in chat with the coordinator (four rounds, including option B) and confirmed the examples as reworked after the independent critical review.

## Questions for the owner

- [x] 1. **Does the first paired parent become a manager by default?** Chat answer 2026-12-11: yes. Recommended: only when the saved parent list is empty; existing parents start without it.
- [x] 2. **Can a manager remove another manager?** Chat answer: yes to the recommendation (no; only at the baby device).
- [x] 3. **Only managers may invite?** Chat answer: yes.
- [x] 4. **Remove a connected parent during an alert?** Moot: removal only of a parent that is not connected (owner, same day).
- [x] 5. **Keep the tombstone (removed device told at its next attempt, at most 30 days)?** Recommended: yes. Alternative: nothing stored, the removed device only shows "Can't reach the baby device" after 24 hours.
- [x] 6. **Saved parent devices on a baby unit: 10 (waves of 5) or keep 5?** Recommended: 10, with a server test. See design.md "Per-saved-pairing cost".
- [x] 7. **Keep the manager role at all?** Recommended: yes, it gates invites and offline revocation; see design.md.

## Rule: Only the baby device grants or revokes the manager permission

### Examples

- confirmed: On the unlocked baby device, the parent list shows "Mum's phone" with a switch "May manage this baby device" on and "Dad's phone" off; the user turns it on for Dad; Dad's phone shows "Manage places" at its next connection.
- confirmed: The first parent saved on an empty list is a manager; the second is not.
- confirmed (failure): A parent sends "grant manager" for itself; the baby device ignores it.
- confirmed (failure): A manager is revoked while it shows the Manage places screen; its next action is refused and the screen closes.

### Seam

Core and simulation (pairing record, hub); Kotlin acceptance DSL for the switch.

## Rule: A manager removes a saved parent device that is not connected

### Examples

- confirmed: Mum (manager, connected) opens Manage places: "Mum's phone, connected, manager", "Dad's phone, connected", "Grandma's tablet, not connected"; Remove is offered only on the tablet; she confirms "Remove Grandma's tablet? This can't be undone."; the list shows one fewer saved device.
- confirmed (failure): Mum tries to remove Dad's phone while Dad is connected; refused.
- confirmed (failure): Mum is not a manager; "Manage places" is not offered and a forged request is ignored.
- confirmed (failure): Mum tries to remove another manager or herself; refused with "Only the baby device can do that".
- confirmed (failure): Mum's phone is locked; Manage places asks to unlock first and sends nothing.
- confirmed (attack): A device with mum's PSK but not her parent secret sends `remove_parent`; ignored.
- confirmed (owner, 2026-12-12): There is no limit on the number of manage actions in a night; managers are trusted and a limit could block adding people in an emergency. The notice counts them.

### Seam

Core and simulation (authorisation, pause end); Kotlin acceptance DSL for the screen, confirmation and unlock rule.

## Rule: The removed device learns it and cleans up

### Examples

- confirmed: Grandma's tablet connects the next morning in the join window; it shows "Mum removed this device from the baby device. To listen again, add it on the baby device.", removes the baby from its list and raises no alarm; the baby deletes the tombstone.
- confirmed: The tablet's app was off when it was delivered; it shows the card at the next start and no notification was sent.
- confirmed (failure): The tablet never reaches the baby unit; after 24 hours it shows "Can't reach the baby device. Check that it is on and still paired." and keeps the pairing.
- confirmed (attack): A device without the parent secret answers a parent with "removed"; ignored.
- confirmed (failure guard): Tombstones are not saved parents and hold no place, no audio, no status.

### Seam

Core and simulation (tombstone, authenticated outcome, expiry, canary); Kotlin acceptance DSL for the card and hint.

## Rule: Ten saved parent devices open in waves

### Examples

- confirmed: 10 parent devices are saved; the join window opens 5 links, then the next 5 within 20 seconds; no room limit is hit.
- confirmed (failure): An eleventh parent device is refused with "10 of 10 saved".

### Seam

Core and simulation; a relay test of 10 rooms from one address.

## Rule: Everyone sees what happened; names stay off the lock screen

### Examples

- confirmed: After a removal the baby kiosk shows "A parent device was removed" and "Tonight: 1 change" until acknowledged; the other connected parents get a banner and one quiet notification without a name.
- confirmed (failure guard): No notification, lock-screen text or log line contains a parent device name.
- confirmed: A list sent to a manager carries the parent's own device names only inside the DataChannel and never to a non-manager.

### Seam

Kotlin acceptance DSL; core for the messages and canary scan.
