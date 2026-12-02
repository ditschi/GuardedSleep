# Spec Delta

## MODIFIED Requirements

### Requirement: Baby hub

While monitoring, the baby unit SHALL run one core `Link` per saved parent pairing, at most 5, under one sans-IO core baby hub that owns every rule between them, and SHALL trust at most 2 parent links at the same time. Platforms SHALL feed and execute the hub's link-tagged inputs and actions and SHALL NOT start, stop or prioritise links on their own. A parent link counts as trusted only while its attempt is pin-proven and alive.

#### Scenario: Two saved parents

- **WHEN** a baby unit with two saved parent pairings starts monitoring
- **THEN** the hub creates two links, each with its own room and mailboxes

#### Scenario: Five saved, two connect

- **WHEN** a baby unit with 5 saved parent pairings monitors and parent A and parent B connect at 21:00
- **THEN** A and B are trusted and both receive alerts

## ADDED Requirements

### Requirement: Third parent device is told it is not listening

When 2 parent links hold places (trusted, or in their grace period), the hub SHALL answer a further parent's pin-proven attempt with a busy outcome and release that link. The parent receiving it SHALL stop monitoring without escalation and show "Not listening: two other parent devices are listening to {name}." with OK, which returns to Home. It SHALL NOT retry by itself.

#### Scenario: Third parent starts

- **WHEN** parent A and parent B are trusted and parent C starts monitoring the same baby device at 21:05
- **THEN** C shows "Not listening: two other parent devices are listening to {name}." with OK, raises no connection alarm and does not escalate

#### Scenario: Busy parent never looks monitored (failure)

- **WHEN** parent C has received the busy outcome
- **THEN** C never shows the monitoring screen or "Connected" for that baby device

#### Scenario: After OK

- **WHEN** parent C taps OK on the busy screen
- **THEN** C shows Home and is not monitoring

#### Scenario: A place becomes free

- **WHEN** parent B stops monitoring at 23:00 after C received the busy outcome
- **THEN** C stays on Home, and C connects only when the user starts it again

### Requirement: Busy outcome only after the pairing proof

The baby unit SHALL send the busy outcome only on an attempt whose pairing proof verified. An attempt without a valid proof SHALL receive no busy outcome and SHALL learn nothing about how many parent devices are connected.

#### Scenario: Stranger probes a full baby device (attack)

- **WHEN** two parents are trusted and a device without a valid pairing proof joins the room of a saved pairing
- **THEN** it receives no busy outcome and no message that reveals the number of connected parents

### Requirement: Forgetting a parent link in place

On the baby unit, forgetting a parent pairing while monitoring SHALL close only that parent's link, delete its pairing and key, and leave every other link unchanged; when it was the only trusted link, the baby SHALL stop monitoring only through "Stop and forget". The baby SHALL never accept a forgotten parent's later attempts.

#### Scenario: Forget B while A keeps listening

- **WHEN** the baby hub trusts parent A and parent B and the user forgets B
- **THEN** B's link closes, B's pairing and key are deleted, and A's link stays trusted without interruption

#### Scenario: Forgotten parent can no longer connect (failure)

- **WHEN** parent B, forgotten on the baby device, tries to connect again
- **THEN** the baby device never accepts them, and B escalates as a lost connection and shows the troubleshooter
