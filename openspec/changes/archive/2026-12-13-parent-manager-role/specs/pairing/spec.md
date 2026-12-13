# Spec Delta

## ADDED Requirements

### Requirement: Manager flag stored with the pairing

The manager permission of a parent pairing SHALL be stored encrypted with that pairing on the baby device, SHALL be removed with it, and SHALL NOT be restored from a backup, sent to a relay or logged. The baby unit SHALL send it only to the parent it belongs to, over that parent's verified DataChannel.

#### Scenario: Forget removes the permission

- **WHEN** a manager's pairing is forgotten on the baby device
- **THEN** no trace of the permission remains and a new pairing of that device starts without it

#### Scenario: Flag stays off the wire (failure guard)

- **WHEN** a simulation runs with managers and non-managers
- **THEN** no relay frame, log line or message to another parent contains a permission value

### Requirement: Managers see the parent's own device name

The name a manager sees for a parent device SHALL be the device name that parent itself sent in its parent pin. The baby device's own local connection name for a parent SHALL NOT be sent to any other device.

#### Scenario: Names on the Manage places screen

- **WHEN** the baby device calls a parent "Hall tablet" locally and that parent sent "Grandma's tablet"
- **THEN** a manager sees "Grandma's tablet"

### Requirement: A removed pairing may leave a tombstone

A tombstone SHALL be stored sealed with the same Keystore key as a pairing, hold only the material needed to verify the removed device once and answer "removed", live at most 30 days, at most 10 at a time, and SHALL be excluded from backups and never logged.

#### Scenario: Tombstone is purged

- **WHEN** it was delivered, expired or "forget all" ran
- **THEN** no tombstone and no related key material is left

### Requirement: The removed notice reuses the places-full key

The baby's "removed" notice SHALL reuse the places-full key and label: that one key covers both refusal outcomes, separated by a fixed trailing outcome byte in the MAC input (none for "places full", `0x01` for "removed"), so a tag of one outcome never verifies as the other and no new key label exists. A removed notice SHALL bind the fresh DTLS fingerprint pair of the attempt it answers, so an old notice cannot be replayed on another attempt.

#### Scenario: A tag of one outcome never verifies as the other

- **WHEN** a "places full" tag is presented as a "removed" notice, or the reverse
- **THEN** it does not verify

## MODIFIED Requirements

### Requirement: One baby unit and one parent unit

A pairing SHALL connect exactly one baby unit and one parent unit; a baby unit with several parent devices holds one pairing per parent. The invite SHALL close once the baby unit has pinned the first parent, and our relay SHALL refuse a second parent in the room with `PARENT_CAP`. A second parent device SHALL join a baby unit only through its own pairing, with its own invite and PSK.

#### Scenario: Second parent in the room

- **WHEN** a second parent unit joins a room that already has a parent
- **THEN** the relay refuses it with `PARENT_CAP` and the existing pairing is unaffected

#### Scenario: Several parents on one baby unit

- **WHEN** an Android baby unit has stored several parent pairings
- **THEN** it stores at most 10 and serves at most 2 connected parents at once, each through its own pairing, while a web baby unit stays single

#### Scenario: Second parent device

- **WHEN** a baby unit that holds a parent pairing is paired with a second parent device
- **THEN** it shows a new invite with a fresh PSK, and the first pairing keeps its PSK, room and pin

### Requirement: Saved pairings and connection names

A parent device SHALL keep at most 5 saved baby devices and a baby unit at most 10 saved parent devices, each as an independent pairing. Every saved pairing SHALL have a local connection name of 1 to 30 characters that the user can change. The name SHALL be stored encrypted with its pairing and SHALL NOT be sent to any peer or relay, and it SHALL NOT appear on the lock screen, in a notification, in a log or in a text form of the pairing. Forgetting SHALL delete exactly one saved pairing.

#### Scenario: Third baby device on a parent device

- **WHEN** a parent device with 2 saved baby devices sets up a new device
- **THEN** the scan screen opens and a third baby device is saved next to the first two

#### Scenario: Babysitter as fifth parent device

- **WHEN** a baby device with 4 saved parent devices (mum, dad, grandma, grandpa) pairs the babysitter's device
- **THEN** 5 parent devices are saved and none of the 4 was replaced

#### Scenario: New pairing never replaces a saved one (failure)

- **WHEN** a baby device with 10 saved parent devices is asked to pair another parent device
- **THEN** it shows no code and keeps all 10 pairings until the user forgets one

#### Scenario: Forget one parent device

- **WHEN** the user forgets one of two parent pairings on the baby unit
- **THEN** that pairing is deleted and the other parent still connects without a new scan

#### Scenario: Both directions paired

- **WHEN** phone A paired as baby unit with phone B, and later B paired as baby unit with A
- **THEN** each phone holds two pairings and either can start monitoring in either role without a new scan

#### Scenario: Third parent device

- **WHEN** the baby unit holds two parent pairings and asks for a third invite
- **THEN** an invite is created and the third parent device is saved next to the first two

#### Scenario: Renamed connection

- **WHEN** the user renames a connection to "Home – old phone"
- **THEN** the name is shown in lists and status lines on this device, and no message to the peer contains it

#### Scenario: Connection names stay off the lock screen (failure guard)

- **WHEN** a session runs with a connection named "Nursery" while the phone is locked
- **THEN** no notification, lock-screen text, log line or text form of the pairing contains "Nursery"
