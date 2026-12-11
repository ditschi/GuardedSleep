# Spec Delta

## Purpose

Let the baby device give chosen parent devices the permission to manage it: a connected, unlocked manager removes saved parent devices that are not connected, the removed device is told, and nothing running is interrupted.

## ADDED Requirements

### Requirement: Manager permission is set only on the baby device

Each saved parent pairing SHALL carry a manager permission, off by default. Only the unlocked baby device SHALL grant or revoke it, through a switch "May manage this baby device" in its parent list. The first parent pairing saved while the saved parent list is empty SHALL get it on. No message from a parent SHALL change it, and a running link SHALL pick up a change through a hub input.

#### Scenario: Grant on the baby device

- **WHEN** the user turns on "May manage this baby device" for Dad's phone in the unlocked parent list
- **THEN** Dad's phone offers "Manage places" at its next verified connection

#### Scenario: First parent on an empty list

- **WHEN** the first parent device is saved on a baby device with no saved parent device
- **THEN** it is a manager, and the second parent device saved later is not

#### Scenario: Last manager forgotten

- **WHEN** the only manager is forgotten and a new parent device is saved while another parent device remains
- **THEN** the new device is not a manager

#### Scenario: Parent tries to grant itself (attack)

- **WHEN** a parent link sends a message that tries to set its own permission
- **THEN** the baby device ignores it and the permission is unchanged

#### Scenario: Revoked during use (failure)

- **WHEN** the permission is revoked on the baby device while the parent shows "Manage places"
- **THEN** the parent's next action is refused and its screen closes

### Requirement: Managers remove saved parent devices that are not connected

A manager parent device that is connected over a trusted link SHALL be able to remove a saved parent device that is not a manager, is not connected and holds no grace claim. The baby core SHALL decide it and the platform SHALL only relay the request. It SHALL refuse a manager, the requester, a connected device and a device in grace with a plain reply on that channel.

#### Scenario: Remove a parent device that is offline

- **WHEN** mum, a connected manager, removes Grandma's tablet, which has been offline for two days
- **THEN** the baby unit removes its pairing from the saved list and mum's list updates

#### Scenario: Dad is listening (failure)

- **WHEN** mum tries to remove dad's phone while it is connected
- **THEN** the baby unit refuses and nothing changes

#### Scenario: Remove a manager (failure)

- **WHEN** a request names another manager or the requester
- **THEN** the baby unit refuses with "Only the baby device can do that"

#### Scenario: Not a manager (failure)

- **WHEN** a parent that is not a manager sends a removal request
- **THEN** the baby unit ignores it and offers it no screen

#### Scenario: Request without the parent secret (attack)

- **WHEN** a device with mum's PSK but not her parent secret sends a removal request
- **THEN** the baby unit ignores it

### Requirement: A removal leaves nothing behind

A removal SHALL delete the removed parent's stored pairing, name and permission, end any pause or quiet state that parent set, and free its saved slot. It SHALL NOT end a session, alert, claim or talk-back, because the target is offline by definition.

#### Scenario: Pause set by the removed parent

- **WHEN** grandma paused alerts, went offline, and a manager removes her tablet
- **THEN** her pause no longer applies and the other parents are alerted as usual

#### Scenario: Slot is free

- **WHEN** a baby unit holds 10 saved parent devices and a manager removes one
- **THEN** a new parent device can be added

### Requirement: The baby unit keeps a bounded tombstone

After a removal the baby unit SHALL keep a tombstone of the pairing for at most 30 days or until delivered, at most 10 at a time, sealed like a pairing, holding only what is needed to answer one outcome "removed". It SHALL count neither as a saved parent nor towards the places. Delivery, expiry or "forget all" SHALL purge it.

#### Scenario: Delivered

- **WHEN** the removed tablet connects at 19:02 in the baby unit's join window
- **THEN** the baby unit answers "removed", offers the tablet nothing else, and deletes the tombstone

#### Scenario: Expires

- **WHEN** 30 days pass without a delivery
- **THEN** the tombstone and its key material are gone

#### Scenario: Not a saved parent, not a place (failure guard)

- **WHEN** 10 parent devices are saved and 3 tombstones exist
- **THEN** the baby unit still counts 10 saved, 2 places at most, and no tombstone receives audio, alerts or status

#### Scenario: Forged removed notice (attack)

- **WHEN** a device without the parent secret answers a parent's attempt with "removed"
- **THEN** the parent ignores it and keeps its pairing

### Requirement: A tombstone answers only "removed"

A tombstone SHALL open only in the join window and in a rejoin window, and SHALL send the outcome "removed" authenticated with the existing places-full tag, with the outcome inside the authenticated input and no new key derivation.

#### Scenario: Answers in the join window only

- **WHEN** the removed tablet tries at 14:00, outside any window
- **THEN** the baby unit opens nothing for it and the tombstone stays

### Requirement: The removed device learns it and cleans up

A parent device that receives a verified "removed" SHALL delete that baby from its own list, show a card "{name} removed this device from the baby device. To listen again, add it on the baby device." until dismissed, and, if its app is running, send one notification that sounds once. Nothing SHALL be pushed through a third party.

#### Scenario: Offline when removed

- **WHEN** grandma's tablet was off when it was removed and connects the next morning in the join window
- **THEN** it shows the card once, deletes the baby from its list, and raises no alarm

#### Scenario: App was off

- **WHEN** the app was not running at delivery time
- **THEN** it shows the card at its next start and no notification was sent

### Requirement: An unreachable baby unit is shown calmly

A parent that has reached no answer from a baby unit for 24 hours SHALL show "Can't reach the baby device. Check that it is on and still paired.", never an alarm, and keep its pairing.

#### Scenario: Baby unit never reached (hint)

- **WHEN** 24 hours pass without any answer
- **THEN** the parent shows the hint and raises no alarm

### Requirement: Manage places on the manager's device

A manager parent device SHALL offer "Manage places" while its link is trusted and connected. It SHALL list the saved parent devices with the parent-supplied device name (never the baby's local connection name), "Connected" or "Not connected", and "Manager" where set, and offer Remove only for devices the baby would accept. It SHALL say how many are saved and connected.

#### Scenario: Looking at the places

- **WHEN** mum opens "Manage places"
- **THEN** it shows "Mum's phone (this device) · Manager · Connected", "Dad's phone · Connected", "Grandma's tablet · Not connected" with Remove only on the tablet

#### Scenario: Empty device name

- **WHEN** a parent device sent no name
- **THEN** the list shows "Parent device 3"

### Requirement: A removal needs one confirmation

A removal SHALL need one dialog that names the device and says it cannot be undone and can only come back with a new code from the baby device. "Keep" and "Remove" SHALL be side by side with equal size, nothing pre-selected, "Remove" in the theme error colour and never in the safety colours.

#### Scenario: Dialog text

- **WHEN** a manager taps Remove on "Grandma's tablet"
- **THEN** the dialog asks "Remove Grandma's tablet?", says "This can't be undone" and offers equal "Keep" and "Remove" buttons

### Requirement: Managing places needs an unlocked device

The screen, the list request and the confirmation SHALL work only while the device is unlocked with its screen on and has a secure screen lock, checked at call time like `monitor-over-lock-screen`, and SHALL fail closed. Over the lock screen the action SHALL ask for an unlock first and do nothing more; after the unlock the user taps again. A device without a secure lock SHALL NOT offer it.

#### Scenario: Unlock first

- **WHEN** a manager opens "Manage places" over the lock screen
- **THEN** the system asks to unlock, and nothing is listed or sent until the user taps the action again

#### Scenario: No screen lock set (failure guard)

- **WHEN** the device has no secure screen lock
- **THEN** "Manage places" says "Set a screen lock to manage places" and sends nothing

### Requirement: One budget of manage actions per night

The baby core SHALL allow at most 3 manage actions per running session in total, removals and invites together, across all managers, and SHALL refuse a further one with a plain reply "No more changes tonight".

#### Scenario: Removal loop (attack)

- **WHEN** a compromised manager removes parents and asks for invites in a loop
- **THEN** the fourth action is refused and the baby unit shows how many changes were made tonight

### Requirement: Notices after a removal stay until seen

After a removal the baby unit kiosk and every other connected parent device SHALL show "A parent device was removed" and "Tonight: N changes" until acknowledged, and other parents SHALL receive one quiet notification. The notice SHALL NOT contain a device name on a lock screen, in a notification or in a log.

#### Scenario: Dad's phone is dark

- **WHEN** mum removed Grandma's tablet while dad's phone is on the night stand
- **THEN** dad's phone shows one quiet notification without a name and the banner until he acknowledges it

### Requirement: Manage features need a capable baby unit

The baby unit SHALL report a capability bit when it can manage and invite. A parent SHALL offer manage or invite only when it is set; otherwise it SHALL say "Update the baby device to use this" and use no timer to guess.

#### Scenario: Old baby unit

- **WHEN** a manager connects to a baby unit that reports no capability
- **THEN** "Manage places" says "Update the baby device to use this"
