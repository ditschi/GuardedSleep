# Spec Delta

## MODIFIED Requirements

### Requirement: One baby unit and one parent unit

A pairing SHALL connect exactly one baby unit and one parent unit. The invite SHALL close once the baby unit has pinned the first parent, and our relay SHALL refuse a second parent in the room with `PARENT_CAP`. A second parent device SHALL join a baby unit only through its own pairing, with its own invite and PSK.

#### Scenario: Second parent in the room

- **WHEN** a second parent unit joins a room that already has a parent
- **THEN** the relay refuses it with `PARENT_CAP` and the existing pairing is unaffected

#### Scenario: Second parent device

- **WHEN** a baby unit that holds a parent pairing is paired with a second parent device
- **THEN** it shows a new invite with a fresh PSK, and the first pairing keeps its PSK, room and pin

### Requirement: One stored pairing per role

A device SHALL store each pairing as an independent pairing with its own PSK, invite and pins, under every other requirement of this capability, and only pairings of the current role SHALL be used. The baby unit SHALL hold at most 2 parent pairings, one per parent device, and SHALL refuse a third before monitoring starts.

#### Scenario: Both directions paired

- **WHEN** phone A paired as baby unit with phone B, and later B paired as baby unit with A
- **THEN** each phone holds two pairings and either can start monitoring in either role without a new scan

#### Scenario: Forget one parent device

- **WHEN** the baby unit holds two parent pairings and one is forgotten
- **THEN** monitoring stops as for any forget and only that pairing is deleted; the other pairing stays saved

#### Scenario: Third parent device

- **WHEN** the baby unit holds two parent pairings and asks for a third invite
- **THEN** no invite is created, the saved pairings are unchanged and monitoring can start with the two
