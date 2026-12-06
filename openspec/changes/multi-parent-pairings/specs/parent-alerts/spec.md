# Spec Delta

## MODIFIED Requirements

### Requirement: Reaction to an alert

Only Pause or Listen SHALL count as a reaction to a noise alert. Until a reaction or the end of the event, the alert SHALL continue its steps and repeat its tone, except that `noise_acked_elsewhere` for the event SHALL stop its tone and vibration until the next step; it is no reaction. Opening the app or unlocking the phone SHALL NOT be a reaction.

#### Scenario: Opening the app is no reaction (failure)

- **WHEN** an alert runs and the parent unlocks the phone and opens the app without tapping Pause or Listen
- **THEN** the steps and the repeating tone continue

#### Scenario: Other parent acknowledged

- **WHEN** parent A taps Listen and parent B's alert for the same event is running
- **THEN** B's tone and vibration stop, B's screen alert and escalation level continue, and the tone returns at B's next step

## ADDED Requirements

### Requirement: Shared noise acknowledgment

Only an explicit tap that starts Listen on a trusted link SHALL send `noise_ack` with the event id, never an automatic Listen or one that failed to start. The baby unit SHALL forward it to the other trusted parent link only for the current event, which shows that it was acknowledged on the other parent device. This is no reaction there: its escalation keeps running and continuing noise alerts it again.

#### Scenario: Mother acknowledges

- **WHEN** both parents get a noise alert and parent A taps Listen
- **THEN** parent B's alert stops and shows "Acknowledged on the other parent device"

#### Scenario: Noise continues

- **WHEN** parent A acknowledged and the noise continues past parent B's escalation
- **THEN** parent B is alerted again

### Requirement: Limits of shared acknowledgment

Pause SHALL NOT send `noise_ack`. Acknowledgments for an unknown or earlier event id SHALL be ignored. Connection alarms and test alerts SHALL never be acknowledged through the other parent.

#### Scenario: Ack from before a baby restart is ignored

- **WHEN** a `noise_ack` created before the baby unit restarted reaches it during a new event
- **THEN** it is ignored because its event id carries the earlier start's nonce

#### Scenario: Listen that failed to start

- **WHEN** parent A taps Listen but the audio cannot start
- **THEN** no `noise_ack` is sent and parent B keeps ringing

#### Scenario: Stale acknowledgment

- **WHEN** an acknowledgment for an earlier event reaches the baby unit during a new event
- **THEN** it is not forwarded and the new alert keeps ringing on both parents

#### Scenario: Pause is not shared

- **WHEN** parent A pauses noise alerts
- **THEN** parent B keeps receiving noise alerts

#### Scenario: Connection alarm stays

- **WHEN** parent B's link is down and parent A acknowledges a noise alert
- **THEN** B's connection alarm keeps escalating on B's phone
