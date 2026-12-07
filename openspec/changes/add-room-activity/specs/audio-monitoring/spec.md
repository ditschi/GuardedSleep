## ADDED Requirements

### Requirement: Room activity measure

The baby core SHALL treat the room as active while at least 6 000 ms of the last 60 000 ms of samples were at or above the noise-gate threshold. A sample SHALL cover the time since the previous one, at most 1 000 ms; time without samples counts as quiet. A threshold change SHALL apply from the next sample and SHALL NOT switch activity by itself.

#### Scenario: Two knocks against the cot

- **WHEN** the baby hears two loud stretches of 300 ms each within 60 s
- **THEN** the room is not active and the heartbeat carries no `active` field

#### Scenario: Child walks around

- **WHEN** 6 000 ms of the last 60 000 ms were loud, spread over many short sounds
- **THEN** the room is active
- **AND** with 5 900 ms loud it is not

#### Scenario: Room quiet again

- **WHEN** the last loud sample came at L
- **THEN** the room stops being active as soon as the window holds less than 6 000 ms loud, at the latest at L + 60 000 ms

#### Scenario: Threshold changed

- **WHEN** the threshold changes while samples keep their level
- **THEN** activity is evaluated with the new threshold from the next sample, and the change alone switches nothing

#### Scenario: Sample gap counts as quiet (failure)

- **WHEN** no samples arrive for a while, for example after a restart or during a talk pause
- **THEN** the gap counts as quiet and no sample covers more than 1 000 ms

### Requirement: Room activity transport

While the room is active the baby heartbeat SHALL carry `active: true`; an absent field means false, and a change SHALL NOT send an extra heartbeat. The parent core SHALL report the flag with each peer heartbeat and SHALL treat the room as not active while the link is down. A heartbeat from a parent SHALL NOT carry activity to the baby.

#### Scenario: Activity reaches the parent

- **WHEN** the baby room is active
- **THEN** the next baby heartbeat carries `active: true` and the parent core emits `peer_heartbeat` with `active: true`, within one heartbeat interval

#### Scenario: Activity ends with the link

- **WHEN** the parent loses the link while the room was active
- **THEN** the parent no longer reports the room active until a heartbeat arrives after recovery

#### Scenario: Parent heartbeat with active is ignored (failure)

- **WHEN** a parent heartbeat carries `active: true`
- **THEN** the baby ignores the field

### Requirement: Room activity is calm

Activity SHALL NOT start an escalation, extend a noise event, appear in the missed-events report or produce sound, vibration or a notification.

#### Scenario: Activity is no alarm

- **WHEN** the room is active for 10 minutes without a noise alert
- **THEN** no escalation, no noise event, no sound, vibration or notification follow, and the missed-events report does not count it

### Requirement: Room activity line

While connected, the baby room is active and no noise alert runs, the parent screen SHALL show the calm line "Activity in the room since {time}" (test id `room_activity`) in normal colours, never safety colours. A running noise alert SHALL take precedence over the activity line. The baby device SHALL NOT show the activity line.

#### Scenario: Parent sees room activity

- **WHEN** the baby room becomes active and no noise alert runs
- **THEN** the parent screen shows "Activity in the room since {time}" instead of "All quiet since", without sound, vibration or notification

#### Scenario: Noise alert takes precedence

- **WHEN** a noise alert runs while the room is active
- **THEN** the parent sees the alert, not the activity line
- **AND** after the alert ends, with the room still active, the activity line returns

#### Scenario: Baby shows nothing

- **WHEN** the baby room is active
- **THEN** the baby device shows no activity line

## MODIFIED Requirements

### Requirement: Parent monitoring screen

While connected, the parent screen SHALL show the last minute of sound against the alert threshold line, the baby unit's battery and charging state, and "All quiet since {time}" when there was no recent noise and the room activity line (requirement "Room activity line") is not shown. "All quiet" SHALL NOT be shown while disconnected, while the microphone is silent or the baby unit stopped, or after a recovery unless the missed-events report covers the whole outage; after a talk it SHALL restart.

#### Scenario: Reconnected after the baby process restarted

- **WHEN** the link recovers and the missed-events report is incomplete
- **THEN** the parent does not see "All quiet since" for the outage

#### Scenario: Microphone hears nothing (failure)

- **WHEN** the core reports `mic_silent` while the link is connected
- **THEN** the parent screen says it can't hear the room, shows no "All quiet", and the sound strip shows that no sound comes in

#### Scenario: After a talk

- **WHEN** the parent's talk ends at 02:10 after a quiet night
- **THEN** the screen shows "All quiet since 02:10", because detection was paused during the talk
