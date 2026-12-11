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
