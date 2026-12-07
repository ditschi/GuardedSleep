## MODIFIED Requirements

### Requirement: Noise event lifecycle in the core

The parent core SHALL track its current noise event from non-probe noise alerts and loud peer heartbeats. A peer heartbeat SHALL count as loud when the baby's noise gate is loud at sending time, which the baby SHALL state in every heartbeat, or when its level is at or above the threshold. The event SHALL end after 2 minutes without a loud signal, and the next noise alert SHALL start a new event with a fresh count and no acknowledgment.

#### Scenario: New event after quiet

- **WHEN** an escalated event ended after 2 quiet minutes and noise returns
- **THEN** a new event starts and escalates only after the delay passes again

#### Scenario: Quiet boundary

- **WHEN** the last loud signal arrived at L and the next noise alert arrives at L + 119 999 or at L + 120 000
- **THEN** at L + 119 999 it belongs to the same event and starts no new alert sequence, and at L + 120 000 a new event starts

#### Scenario: Loud heartbeat extends the event

- **WHEN** loud baby heartbeats keep arriving without a new noise alert
- **THEN** the event stays open and its alert sequence continues

#### Scenario: Short knocks never reach the parent

- **WHEN** two sounds of under 1 s each occur 30 s apart in the baby's room
- **THEN** no noise alert is sent and no noise event starts

#### Scenario: Crying in bursts after a pause ends (failure guard)

- **WHEN** noise alerts were paused, the child keeps crying in bursts with the gate loud throughout, and the pause ends while a heartbeat falls into a breath between bursts
- **THEN** the parent still treats the noise as ongoing and alerts

## ADDED Requirements

### Requirement: Acknowledging a deliberate stop

The parent core SHALL accept an acknowledgment of a deliberate baby stop and SHALL stop monitoring for it only while the link is still `peer_stopped`. If the baby announced a new session and the link left `peer_stopped` before the acknowledgment, the acknowledgment SHALL be ignored and monitoring SHALL continue. No notification action SHALL send this acknowledgment.

#### Scenario: Baby stopped on purpose

- **WHEN** the link is `peer_stopped` and the parent acknowledges the stop
- **THEN** the parent stops monitoring

#### Scenario: Baby restarted before the tap (failure)

- **WHEN** the baby restarted monitoring and the link is connecting or connected again when the parent's acknowledgment arrives
- **THEN** the parent keeps monitoring

### Requirement: Baby waits after a parent stop

After an authenticated stop notice from the parent ("Deliberate stop is not an outage"), the baby unit SHALL keep monitoring with the microphone on and its link waiting for the parent, SHALL NOT stop itself on a timer, and SHALL say in plain words that the parent device stopped and that this device keeps listening and waits for it. When the parent starts again, the link SHALL connect without any action on the baby unit.

#### Scenario: Parent stops for a while

- **WHEN** the parent stops monitoring on purpose
- **THEN** the baby unit shows that the parent device stopped and that it waits with the microphone on, and it keeps running

#### Scenario: Parent resumes

- **WHEN** the parent taps Start on the same connection after a deliberate stop
- **THEN** the link connects and nobody has to touch the baby unit
