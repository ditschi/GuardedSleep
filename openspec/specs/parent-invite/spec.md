# parent-invite Specification

## Purpose

Let a connected parent device invite another parent device to a baby device from its own unlocked screen, without touching the baby device, while the pairing stays physical (a QR code scanned in the same room), with its own pairing per device and a confirmation by the inviter. The unlocked baby device can open the same kind of invite itself while it monitors and confirms it on its own screen.

## Requirements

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

A device that cannot report its lock state, or has no secure screen lock, SHALL NOT offer the action and SHALL say "Set a screen lock to invite a parent device". Over the lock screen the action SHALL ask the system to unlock first and do nothing more; after the unlock the user taps it again, and no request is kept waiting. The rule binds an inviting parent device only (the baby unit cannot verify it); the baby unit's own invite needs no screen lock.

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

The baby unit SHALL keep at most one open invite, and SHALL count an open invite as one of the saved parent places (10 per baby unit, `parent-manager-role`). It SHALL refuse a request when 10 parent pairings are saved. A refusal to a parent device SHALL be an authenticated answer bound to the request, a refusal at the baby unit is shown on its own screen, and the inviter SHALL see the reason in plain words.

#### Scenario: Ten parent devices saved

- **WHEN** the baby unit holds 10 saved parent pairings and mum asks for an invite
- **THEN** it creates none, keeps all 10 pairings, and mum is told to forget one on the baby device first, or ask a manager to remove one that is not connected

#### Scenario: Invite already open

- **WHEN** an invite is open and dad asks for another
- **THEN** the baby unit refuses with "An invite is already open"

#### Scenario: Both places held

- **WHEN** mum and dad are connected and mum invites grandma
- **THEN** the invite is created and mum's screen says it connects when a place is free

### Requirement: Notices after a parent device was added

After "Add", on a parent device or on the baby unit, the baby unit and every other connected parent device SHALL show a notice that a parent device was added until it is acknowledged, with one quiet notification and "Tonight: N changes" on the baby unit. The notice SHALL NOT contain the new device's name on a lock screen, in a notification or in a log. "Forget" on its row of the baby unit's Parent devices list SHALL remove the new pairing as for any other, once that device is not connected.

#### Scenario: Dad sees it

- **WHEN** mum added grandma's tablet while dad's phone is connected
- **THEN** dad's phone shows "A parent device was added or removed" until he acknowledges it, with one quiet notification

#### Scenario: Removed at the cot

- **WHEN** the new device is not connected and the person at the baby device taps "Forget" on its row in Parent devices
- **THEN** it is forgotten and that device needs a new invite

#### Scenario: Names stay off the lock screen (failure guard)

- **WHEN** the notice appears while a phone is locked
- **THEN** no notification, lock-screen text or log line contains the new device's name

#### Scenario: Added at the baby unit

- **WHEN** grandma's tablet was added at the baby unit at 19:31 while mum's phone is connected
- **THEN** mum's phone shows "A parent device was added or removed" until she acknowledges it, with one quiet notification, neither containing "Grandma", and the baby unit shows "Tonight: 1 change"

#### Scenario: Babysitter adds her own phone

- **WHEN** a babysitter adds her phone at 23:14 on a baby phone without a screen lock while mum and dad are connected
- **THEN** both phones show the notice, and the baby unit's row for that phone says "Added today at 23:14"

### Requirement: Invites need a capable baby unit

The baby unit SHALL report a capability bit when it can build invites. A parent SHALL offer "Invite a parent device" only when it is set, and otherwise say "Update the baby device to use this". No timer SHALL be used to guess.

#### Scenario: Old baby unit

- **WHEN** mum's phone connects to a baby unit that reports no capability
- **THEN** the action says "Update the baby device to use this" and sends no request

### Requirement: Invite opened at the baby unit

While it monitors, an Android baby unit SHALL offer "Add parent device" on its unlocked "Parent devices" list, and the core SHALL then open an invite with the baby unit as the inviter, under the limits of any invite (one use, 5 minutes, a fresh PSK). The action SHALL be reachable only through the kiosk unlock; a baby phone without a screen lock SHALL offer it after hold-and-slide. Monitoring SHALL continue unchanged while the invite is open. The web baby SHALL NOT offer the action.

#### Scenario: Grandma is added at the cot

- **WHEN** mum's phone is connected at 19:30 and someone unlocks the baby unit, opens "Parent devices" and taps "Add parent device"
- **THEN** the baby unit shows a QR code with "Open GuardedSleep on the new device and scan this code." and a 5-minute countdown, and mum's phone stays connected and keeps getting alerts

#### Scenario: Both places held

- **WHEN** mum and dad are connected and someone taps "Add parent device"
- **THEN** the code is shown with "Two devices are connected; only two can be at once." above it, and after "Add" grandma's tablet is saved, its row says "Not connected. Two devices are connected; only two can be at once.", and mum and dad stay connected

#### Scenario: Ten parent devices saved (failure)

- **WHEN** the baby unit holds 10 saved parent pairings and someone taps "Add parent device"
- **THEN** no code is shown, the screen says "This device already has 10 parent devices" and that one must be forgotten first, and all 10 pairings stay

#### Scenario: No parent device is connected

- **WHEN** mum's phone, the only parent device, ran out of battery at 22:00 and at 22:10 someone taps "Add parent device" on the unlocked baby unit
- **THEN** the code is shown and stays valid for its 5 minutes, and a friend's phone that scans it and is confirmed connects and gets alerts

#### Scenario: A parent device drops while the code shows

- **WHEN** the baby unit shows its code and dad's phone loses its connection
- **THEN** the code stays valid, and dad's phone reconnects under the usual rules

#### Scenario: A rejoin window is open

- **WHEN** someone tapped "Allow" at 22:10 and taps "Add parent device" at 22:11
- **THEN** the code is shown, the rejoin window runs until 22:12 as before, and the waiting new device takes none of the two places before "Add"

#### Scenario: Over the system lock screen (failure guard)

- **WHEN** the baby phone has a screen lock and the kiosk shows over the lock screen
- **THEN** "Add parent device" is not shown, and opening "Parent devices" asks for the system unlock first

#### Scenario: Baby phone without a screen lock

- **WHEN** the baby phone has no screen lock and someone unlocks the kiosk with hold-and-slide
- **THEN** "Add parent device" is offered and works

#### Scenario: Web baby

- **WHEN** a browser is the baby unit
- **THEN** "Add parent device" is not offered while it monitors

### Requirement: One open invite across the baby unit and the parent devices

The baby unit SHALL keep at most one open invite, whoever opened it. A request at the baby unit while a parent device's invite is open, and a parent device's request while the baby unit's invite is open, SHALL be refused with "An invite is already open" and SHALL leave the open invite untouched.

#### Scenario: Mum's invite is open (failure)

- **WHEN** mum opened an invite on her phone at 19:29 and someone taps "Add parent device" on the baby unit at 19:30
- **THEN** the baby unit shows no code and says "An invite is already open", and mum's code still works

#### Scenario: The baby unit's invite is open (failure)

- **WHEN** the baby unit asked for or shows its code since 19:30 and mum taps "Invite a parent device" on her phone at 19:31
- **THEN** mum's phone says "An invite is already open" and the baby unit's code still works

### Requirement: Confirmation at the baby unit

After a new device proved a baby-unit invite, the baby unit SHALL show "<device name> wants to join" with the check code, "Add" and "Not this device" for 2 minutes, and SHALL store nothing and send the new device no audio, alert or status before "Add". Only the baby unit SHALL answer an invite it opened, and it SHALL NOT answer one a parent device opened. The burn rule and the refusal of a device without a name or check code apply as for any invite.

#### Scenario: Add

- **WHEN** grandma's tablet scans at 19:31 and shows the code 4721, the baby unit shows "Grandma's tablet wants to join" with "Code: 4721", and the person at the baby unit taps "Add"
- **THEN** the pairing is stored, grandma's tablet connects, and the list shows "Grandma's tablet · Connected now."

#### Scenario: A stranger scanned a photo of the code (attack)

- **WHEN** a phone nobody in the room holds proves the code and the baby unit shows "Pixel 8 wants to join" with "Code: 8806"
- **THEN** the person taps "Not this device", that phone says "Not accepted. This device was not added. Ask for a new invite.", and the baby unit stores nothing

#### Scenario: Two devices on one code (attack)

- **WHEN** two devices prove the same baby-unit invite within seconds
- **THEN** the invite is burned, nothing is stored, and the baby unit says "Two devices tried to join. Start again." with "Show new code"

#### Scenario: A parent device cannot confirm it (failure guard)

- **WHEN** the baby unit opened the invite, grandma's tablet proved it, and mum's connected manager phone sends a confirmation
- **THEN** mum's phone showed no confirmation for it, the message changes nothing, and only "Add" on the baby unit stores the pairing

#### Scenario: Nameless device at the baby unit (failure guard)

- **WHEN** the joining device sends an empty name
- **THEN** the baby unit stores nothing and says "That device has no name. Name it on that device and start again."

#### Scenario: Nobody answers (failure)

- **WHEN** grandma's tablet proved the code at 19:31:00 and nobody taps until 19:33:00
- **THEN** the result is the same as "Not this device": nothing is stored and the tablet says "Not accepted. This device was not added. Ask for a new invite."

#### Scenario: Device waiting for the baby unit hears nothing (failure guard)

- **WHEN** the new device waits for the answer while the baby makes noise
- **THEN** it receives no audio, no alert and no device status

### Requirement: Baby-unit invite screen

The baby unit SHALL show its invite only as a QR code on a screen that blocks screenshots and screen recording, with a countdown and "Cancel". It SHALL NOT offer to copy, share, save or print it, and SHALL NOT write it to disk, a log, an Intent, a URL or a notification.

#### Scenario: No copy, no share (failure guard)

- **WHEN** the code screen is shown
- **THEN** it has no "Copy", "Share" or "Save" action, the system blocks screenshots of it, and no log line, Intent, notification or stored record of the baby unit contains the invite text

### Requirement: Ends of a baby-unit invite

The platform SHALL tell the core at least every 5 s that the invite screen is in front on the unlocked kiosk, and SHALL cancel the invite when the kiosk locks, the screen turns off or the invite screen leaves the front. The core SHALL end the invite and clear the pending pin when the code runs out, on that cancel and after 15 s without that sign, and SHALL accept "Add" only while the sign is fresh. An invite SHALL NOT survive the end of monitoring or an app restart.

#### Scenario: Code runs out

- **WHEN** the code is shown at 19:30:00 and nobody scans it
- **THEN** at 19:35:00 the code disappears, the screen says "The invite ran out. Start again." with "Show new code", and a later scan of that code is rejected

#### Scenario: Baby unit locked while the code shows (failure)

- **WHEN** the code is on screen at 19:31 and someone locks the baby unit with the kiosk lock or the power key
- **THEN** the invite is cancelled, unlocking shows neither code nor confirmation, and a scan of the old code is rejected

#### Scenario: The screen stops reporting (failure guard)

- **WHEN** grandma's tablet proved the code at 19:31:00, the platform's last sign that the invite screen is in front came at 19:31:05, and an "Add" reaches the core at 19:31:25
- **THEN** the invite ended at 19:31:20, the "Add" stores nothing, and the tablet says "Not accepted. This device was not added. Ask for a new invite."

#### Scenario: Monitoring stops (failure)

- **WHEN** someone stops monitoring on the baby unit while the code or the confirmation shows
- **THEN** the invite is gone, nothing is stored, and a device that waited is not added

#### Scenario: App restarts (failure)

- **WHEN** the app on the baby unit restarts while the code or the confirmation shows
- **THEN** the invite is gone, nothing is stored, and a device that had scanned ends with its own timeout

### Requirement: A browser joins a baby-unit invite by its own scanner

The web client SHALL join a baby-unit invite the same way as any invite: the user scans the code with the scanner of the web client's parent pairing screen (there is no text to paste), the browser shows its check code and waits for the answer. The invite code SHALL NOT be a link, so scanning it with a camera app opens nothing.

#### Scenario: Friend joins in the browser

- **WHEN** a friend opens the web client, chooses the parent role, scans the baby unit's code and the person at the baby unit taps "Add" for her browser's name and code
- **THEN** her browser is connected, and after she closes the tab no pairing stays on her phone while her row stays on the baby unit until it is forgotten

#### Scenario: Camera app (failure guard)

- **WHEN** someone scans the baby unit's code with the phone's own camera app
- **THEN** no page opens and no pairing starts
