# Spec Delta

## ADDED Requirements

### Requirement: Invite built for a trusted parent

The baby unit SHALL build an invite on the request of a trusted parent link (`parent-invite`) exactly as it builds its own: payload v4, 5 minutes, a fresh PSK from its own CSPRNG, its own mailboxes. It SHALL hand the invite only to the requesting parent over the verified DataChannel and SHALL close it once the first parent has proved the pairing.

#### Scenario: Own pairing per parent device

- **WHEN** mum invites grandma's tablet and mum adds it
- **THEN** the baby unit holds three independent pairings with three PSKs, rooms and pins, and forgetting mum's pairing leaves grandma's connection working

#### Scenario: Inviter's secrets stay out (attack)

- **WHEN** a simulation runs the invite with a known PSK and parent secret for mum
- **THEN** the log canary finds neither in any log, in any encoding, and the invite text contains neither

#### Scenario: Single use

- **WHEN** grandma's tablet proved the pairing and a second device scans the same code
- **THEN** the invite is burned, nothing is stored and both devices are told it was not accepted

### Requirement: The new pairing shares nothing with the inviter's

The PSK of an invited pairing SHALL NOT be derived from, or reuse, the requester's PSK or parent secret. The pin of the new parent SHALL stay in memory until the inviter confirmed it (`parent-invite`); persisting it follows "Pairing persisted only after verification".

#### Scenario: Pin waits in memory

- **WHEN** grandma's tablet proved the pairing and mum has not answered yet
- **THEN** the baby unit holds the pin in memory only and has stored no pairing

### Requirement: The pin carries an optional check code

The pin message of a first-pairing parent SHALL carry its 4-digit check code in the optional field `check`, which a receiver without invite support ignores. The code SHALL be drawn at the start of the pairing, shown on the joining device from the scan on, and SHALL carry no key material. A baby unit holding a pending invite SHALL refuse a pin without it.

#### Scenario: Older joining app (failure guard)

- **WHEN** a joining app that sends no `check` field scans an invite
- **THEN** the baby unit refuses it as unsupported and stores nothing, while the same app still pairs through the ordinary join window

### Requirement: No remote pairing

An invite SHALL remain a physical scan or a paste on the new device. The baby unit and the inviting parent device SHALL NOT send an invite to any address, account, messenger or relay on behalf of the user, and the invite SHALL NOT be derivable from any identifier of the new device.

#### Scenario: No send action

- **WHEN** the invite screen of a parent device is shown
- **THEN** it offers no action that sends the invite anywhere

#### Scenario: Pasted text still works

- **WHEN** the new device receives the invite text by any means outside the app and pastes it within 5 minutes
- **THEN** it pairs as for a scan, and the inviter still has to confirm it
