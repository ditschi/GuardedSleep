# Spec Delta

## ADDED Requirements

### Requirement: The Android baby unit waits on its own listener

While its LAN listener is open, during monitoring and while it shows an invite, the Android baby unit SHALL be a member of its pairing's room on that listener, so a parent unit that joins there meets it without internet. It SHALL join inside the process, without a socket, and SHALL answer the same admission challenge as any other member. The listener's limits on connections SHALL count only connections from the network. The baby unit's own membership SHALL NOT count as proof that signaling or the recovery path works, because it is always reachable. It SHALL end when the listener stops, and move with the listener's address.

A baby unit whose platform does not offer this path (the PC in local mode, which waits on the same relay over loopback) SHALL NOT open its own listener address.

#### Scenario: Both units meet on the baby's listener

- **WHEN** no internet server can be reached and the parent unit knows the baby unit's LAN address
- **THEN** both units connect over the baby unit's listener

#### Scenario: Pairing by QR code without internet

- **WHEN** the Android baby unit shows an invite and no internet server can be reached
- **THEN** it waits in the invite's room on its own listener, and a parent unit that scans the code there completes the pairing

#### Scenario: Own listener moves to a new address

- **WHEN** the listener's address changes while the units are not connected
- **THEN** the baby unit waits at the new address and no longer at the old one

#### Scenario: Own listener stops

- **WHEN** the listener stops
- **THEN** the baby unit leaves its own room and does not join again until the listener is open

#### Scenario: Own listener hides no server outage

- **WHEN** the baby unit reaches only its own listener and no internet server
- **THEN** the cause it reports and its recovery path check are the same as without the listener

#### Scenario: PC baby unit keeps off its own address

- **WHEN** a PC in local mode reports its LAN address as the listener's
- **THEN** the core opens no mailbox at that address
