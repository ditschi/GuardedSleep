# Spec Delta

## ADDED Requirements

### Requirement: Pending invite link

A running hub SHALL accept one pending invite link next to its saved parent pairings, opened by an invite request of a trusted parent link (`parent-invite`), on the mailboxes of the invite only. The pending link SHALL count as one of the saved parent places (10) and SHALL be closed when the invite window ends. It SHALL carry a stable link id that the hub never reuses within a session, so that a later removal or the platform's list cannot hit another device.

#### Scenario: Hub with four pairings

- **WHEN** a hub holds 9 saved parent pairings and mum asks for an invite
- **THEN** the pending link is the tenth place and a further request is refused until it ends

#### Scenario: Invite window ends

- **WHEN** no parent proved the pairing within 5 minutes
- **THEN** the pending link and its mailboxes are closed and no pairing is stored

### Requirement: Pending link takes no part before confirmation

Until the inviter confirmed it, the pending link SHALL NOT count towards the 2 connected places and SHALL be excluded from the grace rules, the rejoin limits, the shared noise gate and every alert fan-out. After the confirmation it SHALL become a normal parent link in its own pairing: it follows the join and places rules, a rejoin window is not needed for its first connection, and a "places full" outcome keeps the pairing.

#### Scenario: Pending link is silent (failure guard)

- **WHEN** a noise event happens while a new device waits for the inviter's answer
- **THEN** the event reaches only the saved pairings and the new device receives nothing

#### Scenario: Confirmed device and places full

- **WHEN** mum and dad are trusted, mum invites grandma and adds her tablet
- **THEN** grandma's tablet receives "places full", keeps its pairing, and connects when a place is free
