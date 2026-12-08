# Spec Delta

## MODIFIED Requirements

### Requirement: Reaction to an alert

Only Pause, Listen, a talk press or a going-to-the-baby claim SHALL count as a reaction to a noise alert on the phone where it is made. Until a reaction or the end of the event, the alert SHALL continue its steps and repeat its tone, except that `noise_acked_elsewhere` for the event SHALL stop its tone and vibration until the claim ends (expiry, lapse, or a new event); it is no reaction there. Opening the app or unlocking the phone SHALL NOT be a reaction.

#### Scenario: Opening the app is no reaction (failure)

- **WHEN** an alert runs and the parent unlocks the phone and opens the app without tapping Pause, Listen or the claim
- **THEN** the steps and the repeating tone continue

#### Scenario: Parent talks to the crying child

- **WHEN** a noise alert is running and the parent presses the talk button
- **THEN** the event counts as acknowledged and no channel that has not started yet starts

#### Scenario: Other parent claimed

- **WHEN** parent A claims "I'm going to the baby" and parent B's alert for the same event is running
- **THEN** B's tone and vibration stop, B's screen alert and escalation level continue, and Listen stays one tap away

### Requirement: Test alert

The parent SHALL be able to run a test alert. The baby unit SHALL inject a digital test event into its alert pipeline and SHALL open the asking parent's link microphone only for a 3-second probe tone written into that audio stream, playing nothing on the baby phone. The parent SHALL run the active setting's noise alert labelled as a test, name that setting, compress every delay and volume step interval to 3 seconds, ask whether the user heard and felt it, and store the time of the last test.

#### Scenario: Test before going to bed

- **WHEN** the parent runs a test alert while connected
- **THEN** the parent phone runs the full alert marked as a test, the parent hears 3 seconds of room audio together with the probe tone, and the baby phone stays silent

#### Scenario: Test with a vibrate-only setting

- **WHEN** the parent runs a test alert while the active setting is "Vibrate only"
- **THEN** the test sheet names "Vibrate only", the phone vibrates and shows the test alert, and no alert tone plays

#### Scenario: Test compresses the delays

- **WHEN** the parent runs a test alert while the active setting is "Vibrate first" with sound after 1 minute
- **THEN** the tone plays 3 s after the test starts and the test ends within 30 s

#### Scenario: Test does not count as noise

- **WHEN** the parent runs a test alert in a quiet room
- **THEN** the baby unit raises no noise event and the probe tone does not move its noise level

## ADDED Requirements

### Requirement: Going-to-the-baby claim

During a running noise alert and only while a second parent device is connected, the alert screen and the alert notification SHALL offer one tap, usable from the lock screen, to claim "I'm going to the baby". The claim SHALL stop the claimer's own alarm as a reaction does and SHALL be sent over the claimer's trusted link for the current event.

#### Scenario: Claim during an alert

- **WHEN** both parents are connected, both ring, and parent A taps the claim
- **THEN** A's alarm stops and a claim for the event id goes to the baby unit

#### Scenario: Single parent connected

- **WHEN** a noise alert runs and only one parent device is connected
- **THEN** neither the alert screen nor the notification offers the claim

#### Scenario: Claim from the lock screen

- **WHEN** the phone is locked and the parent taps the claim in the alert notification
- **THEN** the claim is made without unlocking the phone

### Requirement: Claim relay and expiry

The baby hub SHALL forward a claim for the current event to the other trusted parent links as `noise_acked_elsewhere`, which stops their tone and vibration and shows who is going to the baby and since when. The claim SHALL expire after `CLAIM_TTL_MS` (180000 ms) on the hub's clock; if the event still runs then, the other phone SHALL alert again as its next escalation step. A claim SHALL lapse at once when the claimer's link drops and never survives a hub restart.

#### Scenario: Other phone goes quiet

- **WHEN** parent A claims during an event
- **THEN** parent B's tone and vibration stop and B shows "<pairing name or 'The other parent device'> is going to the baby" with the time

#### Scenario: Claim expires while still loud

- **WHEN** a claim is 3 minutes old and the noise event is still running
- **THEN** parent B's phone alerts again as its next escalation step

#### Scenario: Claimer link drops

- **WHEN** parent A claimed and A's link drops 1 minute later
- **THEN** the claim lapses at once and B's alert resumes

#### Scenario: New event after a claim

- **WHEN** a new noise event starts after a claim
- **THEN** both parents are alerted normally

### Requirement: Limits of the claim

Only the claim SHALL send `noise_ack`; Listen and Pause SHALL NOT, and Pause stays private to its phone. A claim for an unknown or earlier event id SHALL be ignored. Connection and link-loss alarms and test alerts SHALL never be silenced through the other parent. The claimer SHALL see "delivered" or "not delivered" once the baby unit answers or fails to. The baby unit shows nothing of a claim.

#### Scenario: Pause is not shared

- **WHEN** parent A pauses noise alerts
- **THEN** parent B keeps receiving noise alerts and its alarm keeps ringing

#### Scenario: Listen is not a claim

- **WHEN** parent A taps Listen during an alert
- **THEN** no claim is sent and parent B keeps ringing

#### Scenario: Claim from before a baby restart is ignored

- **WHEN** a claim made before the baby unit restarted reaches it during a new event
- **THEN** it is ignored because its event id carries the earlier start's nonce

#### Scenario: Connection alarm stays

- **WHEN** parent B's link is down and parent A claims during a noise alert
- **THEN** B's connection alarm keeps escalating on B's phone

#### Scenario: Claim not delivered

- **WHEN** parent A taps the claim but it does not reach the other phone
- **THEN** A's screen shows "not delivered"

#### Scenario: Claim delivered

- **WHEN** the other phone received the claim
- **THEN** A's screen shows "delivered"
