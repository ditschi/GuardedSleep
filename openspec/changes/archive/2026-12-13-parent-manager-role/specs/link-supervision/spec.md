# Spec Delta

## ADDED Requirements

### Requirement: A removed pairing leaves a tombstone, not a place

When a manager removes a parent that is not connected, the hub SHALL delete that parent's pairing from the saved list, end any pause that parent set, and keep a tombstone (`parent-manager`). A tombstone SHALL hold no place, SHALL receive no media, alert or status, and SHALL open only where a saved pairing would: the join window and a rejoin window. A verified attempt on a tombstone SHALL end in the existing refusal phase with the outcome "removed" and then release the link, never in a session.

#### Scenario: Tombstone answers once

- **WHEN** the removed tablet reaches the baby unit in the join window
- **THEN** the hub answers "removed" through the refusal phase, drops the tombstone and releases the link

#### Scenario: No place, no audio (failure guard)

- **WHEN** a tombstone exists and the baby makes noise
- **THEN** the tombstone receives nothing and holds no place

#### Scenario: Removal does not touch running links (failure guard)

- **WHEN** mum removes grandma's tablet while mum and dad are connected
- **THEN** mum's and dad's links, claims and alerts continue without a break

### Requirement: Join-window links open in waves

The hub SHALL open at most 5 links at once in the join window, and open the next saved pairings, in order, as soon as one has answered or after 20 seconds, so that up to 10 saved pairings never exceed the signaling limits of one address. Links trusted tonight keep the open-for-60-seconds-every-10-minutes rule and are not part of a wave.

#### Scenario: Ten saved, one mailbox

- **WHEN** 10 parent devices are saved and the join window opens
- **THEN** the hub opens 5 links first and the next 5 within 20 seconds, and no room limit of the project server is hit

#### Scenario: Nobody answers

- **WHEN** the first wave of 5 gets no answer
- **THEN** the second wave opens after 20 seconds

## MODIFIED Requirements

### Requirement: Baby hub

While monitoring, the baby unit SHALL run one core `Link` per saved parent pairing, at most 10, under one sans-IO core baby hub that owns every rule between them, and SHALL trust at most 2 parent links at the same time. Platforms SHALL feed and execute the hub's link-tagged inputs and actions and SHALL NOT start, stop or prioritise links on their own. A parent link counts as trusted only while its attempt is pin-proven and alive.

#### Scenario: Two saved parents

- **WHEN** a baby unit with two saved parent pairings starts monitoring
- **THEN** the hub creates two links, each with its own room and mailboxes

#### Scenario: Grandma alone

- **WHEN** a baby unit with 4 saved parent pairings starts at 19:00 and only grandma connects at 19:01
- **THEN** grandma is trusted and hears alerts, and nothing was chosen on the baby unit

#### Scenario: Mum and dad connect

- **WHEN** a baby unit with 5 saved parent pairings starts and mum and dad connect in the join window at 21:00
- **THEN** mum and dad are trusted and both receive alerts

#### Scenario: Two parent pairings

- **WHEN** a baby unit with two parent pairings starts monitoring
- **THEN** the hub creates two links, each with its own room and mailboxes
