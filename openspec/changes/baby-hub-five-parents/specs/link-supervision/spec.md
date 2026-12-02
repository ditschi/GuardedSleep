# Spec Delta

## MODIFIED Requirements

### Requirement: Baby hub

While monitoring, the baby unit SHALL run one core `Link` per saved parent pairing, at most 5, under one sans-IO core baby hub that owns every rule between them, and SHALL trust at most 2 parent links at the same time. Platforms SHALL feed and execute the hub's link-tagged inputs and actions and SHALL NOT start, stop or prioritise links on their own. A parent link counts as trusted only while its attempt is pin-proven and alive.

#### Scenario: Two saved parents

- **WHEN** a baby unit with two saved parent pairings starts monitoring
- **THEN** the hub creates two links, each with its own room and mailboxes

#### Scenario: Grandma alone

- **WHEN** a baby unit with 4 saved parent pairings monitors and only grandma connects
- **THEN** grandma is trusted and hears alerts, and nothing was chosen on the baby unit

#### Scenario: Mum and dad connect

- **WHEN** a baby unit with 5 saved parent pairings monitors and mum and dad connect at 21:00
- **THEN** mum and dad are trusted and both receive alerts

### Requirement: Released link

The hub SHALL release a link by closing its attempt and mailboxes without a stop notice, so the parent treats it as an outage and escalates on its own phone. A released link SHALL open its mailboxes for 60 seconds every 10 minutes, and every 90 seconds while 2 places are held, so its parent can reconnect or receive "places full" without help; a parent that connects in that time SHALL be accepted as on rejoin when a place is free.

#### Scenario: Release sends no stop notice

- **WHEN** the hub releases parent B's link
- **THEN** no stop notice is sent, and B's link escalates as a lost link

#### Scenario: Parent returns by itself

- **WHEN** parent B's network returns 8 minutes after its link was released and a place is free
- **THEN** B reconnects at the next 60-second opening, within 10 minutes

#### Scenario: Answer before the vibration stage

- **WHEN** mum and dad hold both places and grandma starts monitoring at any moment
- **THEN** grandma's device receives "places full" within 40 seconds, before its 60-second escalation stage

### Requirement: Parent grace period

When a trusted parent link goes down while another parent link is trusted, the hub SHALL keep its place for 5 minutes and then release it. When the last trusted parent link goes down, the hub SHALL NOT release any link and SHALL hold no place for a link that is down, so the first parent link whose proof verifies gets a place.

#### Scenario: One parent's phone leaves

- **WHEN** both parents are connected and parent B's phone loses the network for 6 minutes
- **THEN** B's link is released after 5 minutes, parent A stays connected, and B's own link escalates the outage on B's phone

#### Scenario: Back within the grace period

- **WHEN** parent B's phone returns after 3 minutes
- **THEN** B's link verifies a new attempt and both parents are connected again

#### Scenario: Last parent drops

- **WHEN** parent A is the only connected parent and loses the network
- **THEN** the baby unit keeps retrying A's link, and B's link reopens

#### Scenario: Grace keeps dad's place

- **WHEN** mum and dad are trusted, dad's network drops at 22:00, grandma starts at 22:02 and again at 22:06
- **THEN** grandma receives "places full" at 22:02 and connects at 22:06

#### Scenario: Nobody listening, first one wins (failure guard)

- **WHEN** mum and dad both lose the network at 22:00, grandma starts at 22:01, mum returns at 22:03 and dad at 22:04
- **THEN** grandma connects at once, mum takes the second place, and dad receives "places full"

## ADDED Requirements

### Requirement: Places full

When 2 places are held, the hub SHALL answer a further parent link whose pairing proof verified with a "places full" outcome and release that link. The outcome SHALL carry the same proof the baby unit gives for its pinned pairing, and a parent SHALL accept it only after verifying that proof. An attempt whose pairing proof did not verify SHALL receive no "places full".

#### Scenario: Grandma starts while mum and dad listen

- **WHEN** mum and dad are trusted and grandma's device starts monitoring the same baby device at 21:05
- **THEN** grandma's device receives "places full" and stops monitoring, without a connection alarm and without escalation

#### Scenario: Forged places full from an old pairing (attack)

- **WHEN** a device holding an old pairing of the baby device acts as the baby device and sends "places full" to dad's device
- **THEN** dad's device ignores it, keeps trying to connect and escalates as usual if the real baby device does not answer

#### Scenario: Stranger probes a full baby device (attack)

- **WHEN** both places are held and a device without a valid pairing proof joins the room of a saved pairing
- **THEN** it receives no "places full" and no message that reveals how many parent devices are connected

### Requirement: Places full ends only a session that never connected

A parent link SHALL treat "places full" as the end of its session only when it has not been verified in this session; it SHALL then stop without escalation and SHALL NOT retry by itself, as the one exception to "Never give up while monitoring" besides the hub's release. A parent link that was verified in this session SHALL ignore it and escalate a lost connection as usual.

#### Scenario: Grandma stays on Home

- **WHEN** grandma's device received "places full" and dad stops monitoring at 23:00
- **THEN** grandma's device stays on Home, and it connects only when grandma starts it again

#### Scenario: Mum was already listening (failure guard)

- **WHEN** mum's device was connected at 21:00, lost the network at 22:00 for 7 minutes, and grandma took the free place at 22:06
- **THEN** mum's device escalates as a lost connection when it returns and never shows the quiet notice

### Requirement: Forgetting a parent link that is not connected

While monitoring, the hub SHALL drop a parent link that is not trusted when its pairing is forgotten: it SHALL close that link's attempt and mailboxes for good and SHALL never accept that parent again, while every other link stays unchanged. A trusted link SHALL NOT be dropped this way.

#### Scenario: Forget B while A keeps listening

- **WHEN** the baby hub trusts parent A, parent B is saved but not connected, and the user forgets B
- **THEN** B's link is closed for good, B's pairing and key are deleted, and A stays trusted without interruption

#### Scenario: Forgotten parent can no longer connect (failure)

- **WHEN** parent B, forgotten while the baby device monitors, starts monitoring again in the same session or later
- **THEN** the baby device never accepts B, and B escalates as a lost connection and shows the troubleshooter

#### Scenario: Connected parent is not dropped

- **WHEN** the platform asks the hub to drop parent A while A is trusted
- **THEN** the hub refuses, and A stays trusted
