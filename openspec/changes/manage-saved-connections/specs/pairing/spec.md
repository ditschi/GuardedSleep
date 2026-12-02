# Spec Delta

## MODIFIED Requirements

### Requirement: Saved pairings and connection names

A device SHALL keep at most 5 saved pairings as parent unit and at most 2 as baby unit, each stored and encrypted as an independent pairing. Every saved pairing SHALL have a local connection name of 1 to 30 characters, by default the peer's device name where the device learns one, that the user can change. The name SHALL be stored encrypted with its pairing and SHALL NOT be sent to any peer, relay or log. Forgetting SHALL delete exactly one saved pairing.

#### Scenario: Third baby device on a parent device

- **WHEN** a parent device with 2 saved baby devices sets up a new device
- **THEN** the scan screen opens and a third baby device is saved next to the first two

#### Scenario: New pairing never replaces a saved one (failure)

- **WHEN** a baby device with 2 saved parent devices is asked to pair another parent device
- **THEN** it shows no code and keeps both pairings until the user forgets one

#### Scenario: Forget one parent device

- **WHEN** the user forgets one of two parent pairings on the baby unit
- **THEN** that pairing is deleted and the other parent still connects without a new scan

#### Scenario: Default name on the parent unit

- **WHEN** a parent unit saves a pairing, whose protocol carries no baby device name
- **THEN** the connection shows a numbered default such as "Baby unit 1" until the user renames it

#### Scenario: Renamed connection

- **WHEN** the user renames a connection to "Home – old phone"
- **THEN** the name is shown in lists and status lines on this device, and no message to the peer contains it

### Requirement: Forget pairing

"Forget" SHALL delete the stored pairing and the peer name of exactly one saved connection, cancel an open invite and, when the device has no saved pairing left in the role, cancel snooze and restore the phone's Do Not Disturb state if the app had changed it. Forgetting a connection that is not in use SHALL NOT affect monitoring. The pairings of the other role SHALL be kept.

#### Scenario: Forget on the baby unit

- **WHEN** the user forgets the only pairing on a baby unit that silenced the phone
- **THEN** the baby pairing is deleted and the previous Do Not Disturb state is restored

#### Scenario: Other role kept

- **WHEN** the user forgets the pairing as parent unit on a phone that also has a baby pairing
- **THEN** the baby pairing is still stored

#### Scenario: Forget a connection that is not in use

- **WHEN** the parent monitors "Nursery" and forgets the saved connection "Grandma's"
- **THEN** "Grandma's" is deleted and monitoring of "Nursery" continues without interruption

## ADDED Requirements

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

The device SHALL offer to forget all saved connections of both roles at once. It SHALL delete every pairing record and its key, including records that cannot be read at that moment, cancel an open invite and snooze, restore Do Not Disturb as a single forget does, and keep the app settings. It SHALL report success only when every record and key is gone. It SHALL NOT run while monitoring.

#### Scenario: Device given away

- **WHEN** a device with 2 saved parent devices and 3 saved baby devices forgets all connections
- **THEN** all 5 pairing records and their keys are deleted, and the app settings are unchanged

#### Scenario: Unreadable record deleted too (failure)

- **WHEN** one of the saved pairing records cannot be read at the moment the user forgets all connections
- **THEN** that record and its key are deleted as well, and no pairing remains

#### Scenario: Deletion that fails is reported (failure)

- **WHEN** one pairing file cannot be deleted while the user forgets all connections
- **THEN** the device says that not every connection could be forgotten and does not report success

#### Scenario: Forget all while monitoring

- **WHEN** the user tries to forget all connections while monitoring
- **THEN** the device says to stop monitoring first and deletes nothing
