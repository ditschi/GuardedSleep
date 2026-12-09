# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: One stored pairing per role`
- TO: `### Requirement: Saved pairings and connection names`

## MODIFIED Requirements

### Requirement: Saved pairings and connection names

A device SHALL keep at most 5 saved pairings as parent unit and at most 2 as baby unit, each stored and encrypted as an independent pairing. Every saved pairing SHALL have a local connection name of 1 to 30 characters that the user can change. The name SHALL be stored encrypted with its pairing and SHALL NOT be sent to any peer or relay, and it SHALL NOT appear on the lock screen, in a notification, in a log or in a text form of the pairing. Forgetting SHALL delete exactly one saved pairing.

#### Scenario: Third baby device on a parent device

- **WHEN** a parent device with 2 saved baby devices sets up a new device
- **THEN** the scan screen opens and a third baby device is saved next to the first two

#### Scenario: New pairing never replaces a saved one (failure)

- **WHEN** a baby device with 2 saved parent devices is asked to pair another parent device
- **THEN** it shows no code and keeps both pairings until the user forgets one

#### Scenario: Forget one parent device

- **WHEN** the user forgets one of two parent pairings on the baby unit
- **THEN** that pairing is deleted and the other parent still connects without a new scan

#### Scenario: Both directions paired

- **WHEN** phone A paired as baby unit with phone B, and later B paired as baby unit with A
- **THEN** each phone holds two pairings and either can start monitoring in either role without a new scan

#### Scenario: Third parent device

- **WHEN** the baby unit holds two parent pairings and asks for a third invite
- **THEN** no invite is created, the saved pairings are unchanged and monitoring can start with the two

#### Scenario: Renamed connection

- **WHEN** the user renames a connection to "Home – old phone"
- **THEN** the name is shown in lists and status lines on this device, and no message to the peer contains it

#### Scenario: Connection names stay off the lock screen (failure guard)

- **WHEN** a session runs with a connection named "Nursery" while the phone is locked
- **THEN** no notification, lock-screen text, log line or text form of the pairing contains "Nursery"

### Requirement: Forget pairing

"Forget" SHALL delete the stored pairing and the peer name of exactly one saved connection, cancel an open invite and, when the device has no saved pairing left in the role, cancel snooze and restore the phone's Do Not Disturb state if the app had changed it. Forgetting a connection SHALL NOT affect another saved connection. The pairings of the other role SHALL be kept.

#### Scenario: Forget on the baby unit

- **WHEN** the user forgets the only pairing on a baby unit that silenced the phone
- **THEN** the baby pairing is deleted and the previous Do Not Disturb state is restored

#### Scenario: Other role kept

- **WHEN** the user forgets the pairing as parent unit on a phone that also has a baby pairing
- **THEN** the baby pairing is still stored

#### Scenario: Forgetting one connection leaves the others

- **WHEN** the parent has stopped monitoring and forgets the saved connection "Grandma's"
- **THEN** "Grandma's" is deleted and the saved connection "Nursery" still connects without a new scan

### Requirement: Parent pin

At the first verification the parent unit SHALL send a random 32-byte parent secret and its device name only over the verified DTLS DataChannel, and the baby unit SHALL pin that secret. The device name SHALL be the setting "Name of this device", never the phone model, and empty SHALL be accepted. Later the baby unit SHALL open its microphone path only for a parent that proves the secret, bound to both DTLS fingerprints, and refuse every other parent with a security warning.

#### Scenario: Attacker holds the PSK and every relayed envelope

- **WHEN** someone who photographed the invite and recorded every envelope ever relayed tries to connect to the baby unit while the real parent unit is offline
- **THEN** the baby unit never opens its microphone path for them, its core raises a security warning, and the real parent unit still escalates the outage

#### Scenario: Man in the middle after pairing

- **WHEN** a PSK holder relays between two separate DTLS sessions to the baby unit and the parent unit
- **THEN** the parent proof fails because the fingerprints differ, and the baby unit refuses the attempt

#### Scenario: Forget on the baby device

- **WHEN** the user forgets the pairing on the baby device
- **THEN** the pinned parent secret is deleted and a new invite can pair a new parent device

#### Scenario: Parent without a device name

- **WHEN** a parent unit with an empty "Name of this device" completes the first verification
- **THEN** the baby unit pins the parent secret, accepts the empty name, and the pairing works as with a name

## ADDED Requirements

### Requirement: Default connection name

The connection name SHALL be chosen and stored with the pairing when it is saved and SHALL NOT be derived from the list position. On either unit it SHALL be the peer's device name, cut to its first 30 characters, if the peer sent a non-empty one that no saved connection of the role uses, otherwise the first free of "Baby device", "Baby device 2" … (parent unit) or "Parent device", "Parent device 2" … (baby unit).

#### Scenario: Default name on the parent unit

- **WHEN** a parent unit saves its first pairing, then a second one, and the baby devices sent no name
- **THEN** the connections are stored as "Baby device" and "Baby device 2" until the user renames them

#### Scenario: Default name from the baby device

- **WHEN** a parent unit saves a baby device that sent "Nursery", then one that sent no name
- **THEN** the connections are stored as "Nursery" and "Baby device"

#### Scenario: Baby name already used

- **WHEN** a parent unit holds a baby device saved as "Nursery" and a second baby device sends "Nursery"
- **THEN** the second connection is stored as "Baby device"

#### Scenario: Default name does not follow the list

- **WHEN** a parent unit holds "Baby device" and "Baby device 2", forgets "Baby device" and saves a new pairing
- **THEN** "Baby device 2" keeps its name and the new connection is stored as "Baby device"

#### Scenario: Default name on the baby unit

- **WHEN** a baby unit saves a parent that sent "Dad's phone", then one that sent no name, then another that sent no name
- **THEN** the connections are stored as "Dad's phone", "Parent device" and "Parent device 2"

#### Scenario: Peer name already used

- **WHEN** a baby unit already holds a parent saved as "Mum" and a second parent sends "Mum"
- **THEN** the second connection is stored as "Parent device"

### Requirement: Baby device name

At the first verification the baby unit SHALL send its device name ("Name of this device", never the phone model, empty meaning none) to the parent unit only over the verified DTLS DataChannel, like the parent's name. The name SHALL NOT be part of any proof, and the parent unit SHALL read it only at the first verification. It SHALL NOT reach a relay in the clear or appear in a log, a notification or a text form.

#### Scenario: Baby device with a name

- **WHEN** a baby unit with "Name of this device" set to "Nursery" completes the first verification
- **THEN** the parent unit receives "Nursery" inside the DataChannel and offers it as the connection name

#### Scenario: Baby device without a name

- **WHEN** a baby unit with an empty "Name of this device" completes the first verification
- **THEN** the parent unit accepts the empty name, stores the numbered default and the pairing works as before

#### Scenario: Old baby device without the field

- **WHEN** a baby unit that sends no name field completes the first verification
- **THEN** the parent unit accepts the reply and stores the numbered default

#### Scenario: Baby device name never leaves the channel (failure guard)

- **WHEN** a simulation pairs with a baby device named with a known canary name and captures every log line, relay envelope and notification
- **THEN** the canary appears in none of them in any encoding

### Requirement: Last used day

Each saved pairing SHALL record the local calendar day on which a monitoring session last had a verified link with its peer, also when the date changes during a session, stored only inside the encrypted pairing record and only as a day, never a time of day. The day SHALL NOT be sent to any peer or relay and SHALL NOT appear in any log.

#### Scenario: Last used updated by a verified session

- **WHEN** a monitoring session first verifies the link with "Nursery" today
- **THEN** the saved pairing "Nursery" records today as its last used day

#### Scenario: Night across midnight

- **WHEN** a session with "Nursery" started at 22:00 yesterday and is still verified at 07:00 today
- **THEN** the saved pairing "Nursery" records today as its last used day

#### Scenario: Last used day stays private (failure guard)

- **WHEN** a session verifies the link and writes the last used day
- **THEN** the day appears in no log line, no text form of the pairing and no message to the peer or a relay

### Requirement: Forget all connections

The device SHALL offer to forget all saved connections of both roles at once. It SHALL delete every pairing record and its key, including records that cannot be read at that moment, cancel an open invite and snooze, restore Do Not Disturb as a single forget does, and keep the app settings. It SHALL report success only when every record and key is gone. The controller SHALL refuse it while a session is active.

#### Scenario: Device given away

- **WHEN** a device with 2 saved parent devices and 3 saved baby devices forgets all connections
- **THEN** all 5 pairing records and their keys are deleted, and the app settings are unchanged

#### Scenario: Unreadable record deleted too (failure)

- **WHEN** one of the saved pairing records cannot be read at the moment the user forgets all connections
- **THEN** that record and its key are deleted as well, and no pairing remains

#### Scenario: Deletion that fails is reported (failure)

- **WHEN** one pairing file cannot be deleted while the user forgets all connections
- **THEN** the device says that not every connection could be forgotten and does not report success
