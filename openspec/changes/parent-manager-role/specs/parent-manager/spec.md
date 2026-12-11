# Spec Delta

## Purpose

Let the baby device give chosen parent devices the permission to manage its saved parent list, so that such a parent can remove other parent devices that cannot manage themselves and free a place in an emergency, while the permission can only be changed at the baby device.

## ADDED Requirements

### Requirement: Manager permission is set only on the baby device

Each saved parent pairing SHALL carry a manager permission, off by default. Only the unlocked baby device SHALL grant or revoke it, through a switch "May manage this baby device" in its parent list. The first parent pairing saved on a baby device that has no manager SHALL get it on. No message from a parent SHALL grant, revoke or change it, and the baby device SHALL tell a parent whether it is a manager only over that parent's own verified link.

#### Scenario: Grant on the baby device

- **WHEN** the user turns on "May manage this baby device" for Dad's phone in the unlocked parent list
- **THEN** Dad's phone offers "Manage places" at its next verified connection

#### Scenario: First parent on a fresh baby device

- **WHEN** the first parent device is saved on a baby device without a manager
- **THEN** it is a manager, and the second parent device saved later is not

#### Scenario: Parent tries to grant itself (attack)

- **WHEN** a parent link sends a message that tries to set its own permission
- **THEN** the baby device ignores it and the permission is unchanged

#### Scenario: Revoked during use (failure)

- **WHEN** the permission is revoked on the baby device while the parent shows "Manage places"
- **THEN** the parent's next action is refused and its screen closes

### Requirement: Managers remove non-manager parents

A manager parent SHALL be able to remove any saved parent device that is not a manager, connected or not. The baby unit SHALL decide and enforce it in its core, accepting only a request from a trusted parent link whose manager permission is on at that moment. It SHALL NOT remove a manager or the requester, and SHALL refuse with an authenticated answer bound to the request.

#### Scenario: Remove a parent that is not connected

- **WHEN** mum, a manager, removes Grandma's tablet, which is saved but not connected
- **THEN** the baby device deletes that pairing and mum stays connected

#### Scenario: Remove a connected parent

- **WHEN** mum removes Dad's phone while Dad is connected and both places are held
- **THEN** Dad's link closes, his place is free, and a third parent can connect

#### Scenario: Remove a manager (failure)

- **WHEN** a request names a parent whose permission is on
- **THEN** the baby device refuses with "Only the baby device can do that" and deletes nothing

#### Scenario: Not a manager (failure)

- **WHEN** a parent whose permission is off sends a removal request
- **THEN** the baby device ignores it and deletes nothing

#### Scenario: Request without the parent secret (attack)

- **WHEN** a device holding the PSK but not the parent secret sends a removal request
- **THEN** the baby device ignores it

#### Scenario: Removal loop (attack)

- **WHEN** a manager removes parents repeatedly
- **THEN** the baby device refuses the fourth removal of the session with "No more removals tonight"

### Requirement: A removal takes effect at once

A removal SHALL delete that pairing and its pin on the baby device, close its link, end any noise claim it held and free its place.

#### Scenario: Place free at once

- **WHEN** a manager removes dad while mum and dad hold both places
- **THEN** dad's pairing is gone and his place is free for the next device

### Requirement: The removed device is told

The baby unit SHALL send the removed parent an authenticated notice bound to its pairing, if its link is open, before closing the link. A parent SHALL accept it only after verifying it, SHALL then delete nothing locally but keep the pairing marked "removed", and SHALL show "{name} removed this device from the baby device. To listen again, add it on the baby device." without an alarm and without escalation.

#### Scenario: Dad is connected

- **WHEN** mum removes Dad's phone
- **THEN** Dad's phone shows the removal notice, stops monitoring and raises no connection alarm

#### Scenario: Forged removal notice (attack)

- **WHEN** a device with an old pairing sends a removal notice to Dad's phone
- **THEN** Dad's phone ignores it and keeps trying to connect

### Requirement: A removed device that was offline is told later

A removed device that was not connected SHALL learn it at its next connection attempt, which the baby unit answers with the same verified notice.

#### Scenario: Offline when removed

- **WHEN** grandma's tablet was off when it was removed and connects the next morning
- **THEN** it shows the removal notice and does not raise an alarm

### Requirement: Manage places on the manager's device

A manager parent device SHALL offer "Manage places" while its link is trusted and connected, and in the management session after "places full". It SHALL list the saved parent devices as "{name}", "Connected" or "Not connected", and "Manager" where set, and offer Remove only for non-managers.

#### Scenario: Looking at the places

- **WHEN** mum opens Manage places
- **THEN** it lists Mum's phone (connected, manager), Dad's phone (connected) and Grandma's tablet (not connected), with Remove for the last two

#### Scenario: Confirm dialog

- **WHEN** mum taps Remove for Grandma's tablet
- **THEN** the dialog "Remove Grandma's tablet?" opens, nothing is removed until she confirms, and there is no undo afterwards

#### Scenario: Locked phone (failure)

- **WHEN** mum's phone is locked
- **THEN** no list or removal request is sent and the screen asks to unlock first

### Requirement: A removal needs one confirmation

A removal SHALL need one confirmation dialog that names the device, says it cannot be undone and that it can only return with a new code from the baby device, and shows "Keep" and "Remove" side by side with equal size, nothing pre-selected.

#### Scenario: Dialog text

- **WHEN** a manager taps Remove on "Grandma's tablet"
- **THEN** the dialog asks "Remove Grandma's tablet?", says it can't be undone and offers equal "Keep" and "Remove" buttons

### Requirement: Managing places needs an unlocked device

The screen and the dialog SHALL work only while the device is unlocked with its screen on, and SHALL ask the system to unlock first over the lock screen.

#### Scenario: Unlock first

- **WHEN** a manager opens "Manage places" over the lock screen
- **THEN** the system asks to unlock and nothing is listed until it is unlocked

### Requirement: Free a place after "places full"

A parent that is a manager and receives "places full" SHALL stay in a management-only session with the baby unit for 2 minutes. The session SHALL carry no audio, alert or status, and SHALL offer "Free a place" with the same list and rules as "Manage places". After a removal the parent SHALL be able to connect at once. At the end of the 2 minutes the session SHALL close and the "places full" notice SHALL show as today. A parent that is not a manager SHALL get no management session.

#### Scenario: Grandma frees a place

- **WHEN** mum and dad are connected, grandma, a manager, gets "places full" and removes dad's phone
- **THEN** grandma connects and listens, and dad's phone is told

#### Scenario: Waiting too long

- **WHEN** grandma does nothing for 2 minutes
- **THEN** the session closes and grandma sees the normal "places full" notice

#### Scenario: Non-manager

- **WHEN** a parent that is not a manager gets "places full"
- **THEN** it sees today's notice and no "Free a place"

### Requirement: Notices after a removal

After a removal the baby unit and every other connected parent device SHALL show a plain silent notice that a parent device was removed. The notice SHALL NOT contain the removed device's name on a lock screen, in a notification or in a log. The baby unit SHALL show the notice on its kiosk without a name.

#### Scenario: Dad's phone is gone

- **WHEN** mum removed Grandma's tablet
- **THEN** the baby kiosk and every other connected parent show "A parent device was removed", without a sound and without a name on a lock screen
