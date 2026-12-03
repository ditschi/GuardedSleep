# Spec Delta

## MODIFIED Requirements

### Requirement: Saved pairings and connection names

A device SHALL keep at most 5 saved pairings per role, each stored and encrypted as an independent pairing. Every saved pairing SHALL have a local connection name of 1 to 30 characters, by default the peer's device name where the device learns one, that the user can change. The name SHALL be stored encrypted with its pairing and SHALL NOT be sent to any peer, relay or log. Forgetting SHALL delete exactly one saved pairing.

#### Scenario: Third baby device on a parent device

- **WHEN** a parent device with 2 saved baby devices sets up a new device
- **THEN** the scan screen opens and a third baby device is saved next to the first two

#### Scenario: Babysitter as fifth parent device

- **WHEN** a baby device with 4 saved parent devices (mum, dad, grandma, grandpa) pairs the babysitter's device
- **THEN** 5 parent devices are saved and none of the 4 was replaced

#### Scenario: New pairing never replaces a saved one (failure)

- **WHEN** a baby device with 5 saved parent devices is asked to pair another parent device
- **THEN** it shows no code and keeps all 5 pairings until the user forgets one

#### Scenario: Forget one parent device

- **WHEN** the user forgets one of two parent pairings on the baby unit
- **THEN** that pairing is deleted and the other parent still connects without a new scan

#### Scenario: Default name on the parent unit

- **WHEN** a parent unit saves a pairing, whose protocol carries no baby device name
- **THEN** the connection shows a numbered default such as "Baby unit 1" until the user renames it

#### Scenario: Renamed connection

- **WHEN** the user renames a connection to "Home – old phone"
- **THEN** the name is shown in lists and status lines on this device, and no message to the peer contains it
