# Spec Delta

## MODIFIED Requirements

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

#### Scenario: Names stay off the monitor over the lock screen (failure guard)

- **WHEN** a session runs with a connection named "Nursery" and the monitor, the kiosk or the alert screen shows over the lock screen
- **THEN** that screen does not contain "Nursery", and the name shows again after an unlock
