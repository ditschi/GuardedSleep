# Spec Delta

## Purpose

Let a connected parent device invite another parent device to a baby device from its own unlocked screen, without touching the baby device, while the pairing stays physical (a QR code scanned in the same room), with its own pairing per device and a confirmation by the inviter.

## ADDED Requirements

### Requirement: Who may ask for an invite

A parent device SHALL be offered "Invite a parent device" only while its link to the baby device is trusted and connected and its manager permission is on (`parent-manager`), and the baby unit SHALL answer an invite request only from a trusted parent link with that permission whose pairing proof and pin verified in this session. The baby unit SHALL ignore a request from any other source without an answer visible to it. The web client SHALL NOT offer the action.

#### Scenario: Mum invites from her own phone

- **WHEN** mum's phone is connected, unlocked and in front, and she taps "Invite a parent device"
- **THEN** the baby unit builds an invite and mum's phone shows its QR code with a 5-minute countdown, without any action on the baby unit

#### Scenario: Not a manager

- **WHEN** dad's phone is connected and unlocked but does not have the manager permission
- **THEN** "Invite a parent device" is not offered, and a request from it is ignored by the baby unit

#### Scenario: Link down

- **WHEN** mum's link to the baby unit is not connected
- **THEN** "Invite a parent device" is not offered and says to connect to the baby device first

#### Scenario: Request from a device without the parent secret (attack)

- **WHEN** a device that holds mum's PSK but not her parent secret sends an invite request
- **THEN** the baby unit ignores it and opens no mailbox

#### Scenario: Web client

- **WHEN** a parent uses the web client
- **THEN** the action is not offered, and the device can still be invited by scan or paste

### Requirement: Unlocked device only

The platform SHALL answer at call time, through the same gate as `monitor-over-lock-screen`, whether the device is unlocked with its screen on and has a secure screen lock, and the core SHALL send an invite request, keep an invite offer on screen and accept "Add" only while that answer is true. An unknown answer is false. When the device locks, the screen turns off or the invite screen leaves the front, the core SHALL cancel the invite, tell the baby unit and clear the invite from memory.

#### Scenario: Locked while the code shows (failure)

- **WHEN** the QR code is on screen and the user presses the power key
- **THEN** the code disappears, the invite is cancelled on the baby unit, and waking the phone shows no code

### Requirement: Lock state unknown or over the lock screen

A device that cannot report its lock state, or has no secure screen lock, SHALL NOT offer the action and SHALL say "Set a screen lock to invite a parent device". Over the lock screen the action SHALL ask the system to unlock first and do nothing more; after the unlock the user taps it again, and no request is kept waiting. The baby unit cannot verify the lock state; the rule binds the parent device only.

#### Scenario: Monitor over the lock screen

- **WHEN** the monitor shows over the lock screen and the user taps "Invite a parent device"
- **THEN** the system asks to unlock first, no request is sent, and the invite is created only when the user taps the action again after the unlock

#### Scenario: No secure screen lock (failure guard)

- **WHEN** the device has no secure screen lock
- **THEN** "Invite a parent device" says "Set a screen lock to invite a parent device" and sends nothing

#### Scenario: Unlock state unknown (failure guard)

- **WHEN** the platform cannot tell whether the device is unlocked
- **THEN** no invite request is sent

### Requirement: Invite shown as a QR code only

The inviting parent device SHALL show the invite only as a QR code on a screen that blocks screenshots and screen recording, inverted like the baby unit's invite, with a countdown and a "Cancel" action. It SHALL NOT offer to copy, share, save or print the invite, and SHALL NOT write it to disk, a log, an Intent, a URL or a notification. It SHALL clear it from memory when the screen closes or the invite ends.

#### Scenario: No copy, no share

- **WHEN** the invite screen is shown
- **THEN** it has no "Copy", "Share" or "Save" action and the system blocks screenshots of it

#### Scenario: Code expires

- **WHEN** 5 minutes pass after the baby unit built the invite
- **THEN** the code disappears and a scan of it is rejected as expired

#### Scenario: Invite never persisted (failure guard)

- **WHEN** an invite was shown and the screen closed
- **THEN** no log line, Intent, notification or stored record of the parent device contains the PSK or any part of the invite text

### Requirement: Confirmation by the inviter

After the new parent device proved the pairing and sent a non-empty device name, the baby unit SHALL hold its pin in memory only and tell the inviter, and the inviter's device SHALL show "<device name> wants to join" with "Add" and "Not this device" for 2 minutes. Until "Add", the baby unit SHALL open no microphone path to the new device, send it no alert or status, and store nothing. A device that sends an empty name SHALL be refused.

#### Scenario: Mum adds grandma's tablet

- **WHEN** grandma's tablet pairs at 02:10, shows the code 4821, mum's phone shows "Grandma's tablet wants to join" with the code 4821, and mum taps "Add"
- **THEN** the baby unit stores the pairing and grandma's tablet connects, or receives "places full" while two other parent devices hold both places

#### Scenario: Name spoof (attack)

- **WHEN** a stranger with a photo of the code pairs under the name "Grandma's tablet" and its code differs from the one on grandma's screen
- **THEN** mum sees a code nobody in the room can read out and taps "Not this device"

### Requirement: The joiner shows a check code

The new device SHALL generate a 4-digit check code and show it on its own screen, and the inviter's confirmation SHALL show the same code beside the name, so that the people in the room compare what they see. The code SHALL carry no key material.

#### Scenario: Check code at scan time

- **WHEN** a parent device starts a first pairing, before any pin is sent
- **THEN** it shows its 4-digit check code at once, and the same code goes to the baby unit with the pin

#### Scenario: Invitee waits for the inviter

- **WHEN** the baby unit holds the joining device's pin and the inviter has not decided yet
- **THEN** the joining device's proof deadline does not run out while it waits

#### Scenario: Codes differ

- **WHEN** the code on the inviter's dialog is not the one shown on the device in the room
- **THEN** the inviter taps "Not this device" and nothing is stored

#### Scenario: Device without a name (failure guard)

- **WHEN** the joining device sends an empty name
- **THEN** the baby unit refuses it as unusable, stores nothing and tells the inviter that the device has no name

#### Scenario: Device without a check code (failure guard)

- **WHEN** the joining device sends no check code, as an older app does
- **THEN** the baby unit refuses it as unsupported, stores nothing and never relays an empty code to the inviter

### Requirement: A second device burns the invite

If a second device proves the pairing while one is pending, the baby unit SHALL burn the invite, discard both and tell the inviter "Two devices tried to join. Start again."

#### Scenario: Two devices race (attack)

- **WHEN** two devices prove the same invite within seconds
- **THEN** the invite is burned, nothing is stored and mum is told to start again

### Requirement: Refusal and timeout leave no trace

On "Not this device", at the timeout, when the inviter's link ends, when the invite window ends or when the baby unit restarts, the baby unit SHALL discard the pin and tell the new device that the invite was not accepted, and the new device SHALL delete the pairing it had prepared for this baby unit and offer "Try again" at most 3 times (a new invite is needed). On "Add" it SHALL store the pairing like any other.

#### Scenario: Not this device

- **WHEN** an unknown tablet pairs with the code and mum taps "Not this device"
- **THEN** the baby unit stores nothing, opens no microphone path to it, and that tablet is told the invite was not accepted

#### Scenario: No answer (failure)

- **WHEN** mum does not answer within 2 minutes
- **THEN** the result is the same as "Not this device"

#### Scenario: Add after the pin window (failure)

- **WHEN** mum taps "Add" after the window in which the baby unit may still pin a new parent device has ended
- **THEN** the result is the same as "Not this device": nothing is stored and no unpinned link stays

#### Scenario: Waiting device hears nothing (failure guard)

- **WHEN** the new device waits for mum's answer while the baby makes noise
- **THEN** it receives no audio, no alert and no device status

### Requirement: Invite limits

The baby unit SHALL keep at most one open invite, SHALL count an open invite as one of the saved parent places (10 per baby unit, `parent-manager-role`), and SHALL count every invite request, also a cancelled or expired one, in the one per-night budget of 3 manage actions it shares with removals. It SHALL refuse a request when 10 parent pairings are saved. A refusal SHALL be an authenticated answer bound to the request, and the inviter SHALL see the reason in plain words.

#### Scenario: Ten parent devices saved

- **WHEN** the baby unit holds 10 saved parent pairings and mum asks for an invite
- **THEN** it creates none, keeps all 10 pairings, and mum is told to forget one on the baby device first, or ask a manager to remove one that is not connected

#### Scenario: Invite already open

- **WHEN** an invite is open and dad asks for another
- **THEN** the baby unit refuses with "An invite is already open"

#### Scenario: Invites all night (attack)

- **WHEN** a trusted parent device asks for an invite every 10 seconds all night
- **THEN** the baby unit builds at most 3 together with any removals of that night and refuses every later request with "No more changes tonight"

#### Scenario: Both places held

- **WHEN** mum and dad are connected and mum invites grandma
- **THEN** the invite is created and mum's screen says it connects when a place is free

### Requirement: Notices after a parent device was added

After "Add", the baby unit and every other connected parent device SHALL show a plain notice that a parent device was added until it is acknowledged, with one quiet notification and a line "Tonight: N changes" on the baby unit. The notice SHALL NOT contain the new device's name on a lock screen, in a notification or in a log. "Not my device" on the baby unit SHALL remove the new pairing as for any other.

#### Scenario: Dad sees it

- **WHEN** mum added grandma's tablet while dad's phone is connected
- **THEN** dad's phone shows "A parent device was added" until he acknowledges it, with one quiet notification

#### Scenario: Removed at the cot

- **WHEN** the person at the baby device taps "Not my device" for the new pairing
- **THEN** it is forgotten and that device needs a new invite

#### Scenario: Names stay off the lock screen (failure guard)

- **WHEN** the notice appears while a phone is locked
- **THEN** no notification, lock-screen text or log line contains the new device's name

### Requirement: Invites need a capable baby unit

The baby unit SHALL report a capability bit when it can build invites. A parent SHALL offer "Invite a parent device" only when it is set, and otherwise say "Update the baby device to use this". No timer SHALL be used to guess.

#### Scenario: Old baby unit

- **WHEN** mum's phone connects to a baby unit that reports no capability
- **THEN** the action says "Update the baby device to use this" and sends no request
