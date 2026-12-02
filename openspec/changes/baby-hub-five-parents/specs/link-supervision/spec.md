# Spec Delta

## MODIFIED Requirements

### Requirement: Baby hub

While monitoring, the baby unit SHALL run one core `Link` per saved parent pairing, at most 5, under one sans-IO core baby hub that owns every rule between them, and SHALL trust at most 2 parent links at the same time. Platforms SHALL feed and execute the hub's link-tagged inputs and actions and SHALL NOT start, stop or prioritise links on their own. A parent link counts as trusted only while its attempt is pin-proven and alive.

#### Scenario: Two saved parents

- **WHEN** a baby unit with two saved parent pairings starts monitoring
- **THEN** the hub creates two links, each with its own room and mailboxes

#### Scenario: Grandma alone

- **WHEN** a baby unit with 4 saved parent pairings starts at 19:00 and only grandma connects at 19:01
- **THEN** grandma is trusted and hears alerts, and nothing was chosen on the baby unit

#### Scenario: Mum and dad connect

- **WHEN** a baby unit with 5 saved parent pairings starts and mum and dad connect in the join window at 21:00
- **THEN** mum and dad are trusted and both receive alerts

### Requirement: Join window

The join window SHALL open when the baby unit starts monitoring and close at the later of 2 minutes after the start and 2 minutes after the first parent link became trusted. When it closes, every link that has not been trusted in this session SHALL be released and stay closed until a rejoin. While no parent link is trusted, no link SHALL be released, released links SHALL reopen, and the next trusted link SHALL start a new join window.

#### Scenario: Second parent stays away

- **WHEN** parent A is trusted 30 s after the start and parent B never connects
- **THEN** B's link is released 2 min 30 s after the start

#### Scenario: Nobody connects

- **WHEN** no parent is trusted within 2 minutes
- **THEN** both links keep waiting until a parent is trusted

#### Scenario: Grandma after the window

- **WHEN** the window closed at 19:02:30 with mum trusted and grandma starts at 21:00
- **THEN** the baby unit does not answer grandma until a rejoin opens her link

#### Scenario: Mum lets grandma join

- **WHEN** mum asks the baby unit at 21:01 to let another parent device join
- **THEN** grandma's link opens for 2 minutes and grandma connects

#### Scenario: Join from the baby device

- **WHEN** the user asks the unlocked baby unit to let another parent device join
- **THEN** every link that has not joined opens for 2 minutes

### Requirement: Released link

The hub SHALL release a link by closing its attempt and mailboxes without a stop notice, so the parent treats it as an outage on its own phone. A released link that was trusted in this session SHALL open its mailboxes for 60 seconds every 10 minutes, so its parent can reconnect without help; a released link that was never trusted in this session SHALL stay closed until a rejoin.

#### Scenario: Release sends no stop notice

- **WHEN** the hub releases parent B's link
- **THEN** no stop notice is sent, and B's link treats it as a lost link

#### Scenario: Parent returns by itself

- **WHEN** dad was connected at 19:01, lost the network at 22:00 for 8 minutes and his grace ran out, and a place is free
- **THEN** dad reconnects at the next 60-second opening, within 10 minutes, without anyone asking

#### Scenario: No search for parents who never joined (failure)

- **WHEN** mum is connected all night and grandma, grandpa and the babysitter never joined
- **THEN** the baby unit never opens their links by itself after the join window

### Requirement: Parent grace period

When a trusted parent link goes down while another parent link is trusted, the hub SHALL keep its place for 5 minutes and then release it. When the last trusted parent link goes down, the hub SHALL NOT release any link and SHALL hold no place for a link that is down, so the first parent link whose proof verifies gets a place.

#### Scenario: One parent's phone leaves

- **WHEN** both parents are connected and parent B's phone loses the network for 6 minutes
- **THEN** B's link is released after 5 minutes, parent A stays connected, and B's own link treats it as a lost link

#### Scenario: Back within the grace period

- **WHEN** parent B's phone returns after 3 minutes
- **THEN** B's link verifies a new attempt and both parents are connected again

#### Scenario: Last parent drops

- **WHEN** parent A is the only connected parent and loses the network
- **THEN** the baby unit keeps retrying A's link, and B's link reopens

#### Scenario: Grace keeps dad's place

- **WHEN** mum and dad are trusted, dad's network drops at 22:00, and grandma connects in a rejoin window at 22:02 and again at 22:06
- **THEN** grandma receives "places full" at 22:02 and connects at 22:06

#### Scenario: Nobody listening, first one wins (failure guard)

- **WHEN** mum and dad both lose the network at 22:00, grandma connects in a rejoin window at 22:01, mum returns at 22:03 and dad at 22:04
- **THEN** grandma connects at once, mum takes the second place, and dad receives "places full"

## ADDED Requirements

### Requirement: Places full

When 2 places are held, the hub SHALL answer a further parent link whose pairing proof verified, including the first connection after pairing, with a "places full" outcome bound to that attempt and carrying the proof the baby unit gives for its pinned pairing, and SHALL then close that link's window. A parent SHALL accept it only after verifying that proof for the current attempt. An attempt without a valid pairing proof SHALL receive no "places full".

#### Scenario: Grandma joins while mum and dad listen

- **WHEN** mum and dad are trusted and grandma connects in a rejoin window at 21:05
- **THEN** grandma's device receives "places full" and stops monitoring, without a connection alarm and without escalation

#### Scenario: New parent paired a minute ago (failure)

- **WHEN** two parents hold both places and a parent device paired a minute ago makes its first connection
- **THEN** it receives "places full" and is not trusted

#### Scenario: Forged places full from an old pairing (attack)

- **WHEN** a device holding an old pairing of the baby device acts as the baby device and sends "places full" to dad's device
- **THEN** dad's device ignores it and keeps trying to connect

#### Scenario: Replayed places full (attack)

- **WHEN** a relay replays a "places full" from an earlier attempt to dad's device
- **THEN** dad's device ignores it

#### Scenario: Stranger probes a full baby device (attack)

- **WHEN** both places are held and a device without a valid pairing proof joins the room of a saved pairing
- **THEN** it receives no "places full" and no message that reveals how many parent devices are connected

### Requirement: Places full ends only a session that never connected

A parent link SHALL treat "places full" as the end of its session only when it has not been connected since the user started monitoring, counting a resumed run as connected; it SHALL then stop without escalation and SHALL NOT retry by itself, as an exception to "Never give up while monitoring". A parent link connected since its start SHALL keep retrying and escalating as usual.

#### Scenario: Grandma stays on Home

- **WHEN** grandma's device received "places full" and dad stops monitoring at 23:00
- **THEN** grandma's device stays on Home, and it connects only when grandma starts it again in a join or rejoin window

#### Scenario: Mum after a restart (failure guard)

- **WHEN** mum's device was connected at 21:00, the app was killed at 01:00 and resumed by itself, and grandma took the free place in the meantime
- **THEN** mum's device ignores "places full" and escalates as a lost connection

### Requirement: Forgetting a parent link that is not connected

While monitoring, the hub SHALL drop a parent link that is not trusted when its pairing is forgotten: it SHALL close that link's attempt, mailboxes, project-server room and LAN admission for good and SHALL never accept that parent again, while every other link stays unchanged. A trusted link SHALL NOT be dropped this way.

#### Scenario: Forget B while A keeps listening

- **WHEN** the baby hub trusts parent A, parent B is saved but not connected, and the user forgets B
- **THEN** B's link is closed for good, B's pairing and key are deleted, and A stays trusted without interruption

#### Scenario: Forgotten parent can no longer connect (failure)

- **WHEN** parent B, forgotten while the baby device monitors, tries to connect again over the internet or the LAN, in the same session or later
- **THEN** the baby device never accepts B

#### Scenario: Connected parent is not dropped

- **WHEN** the platform asks the hub to drop parent A while A is trusted
- **THEN** the hub refuses, and A stays trusted
