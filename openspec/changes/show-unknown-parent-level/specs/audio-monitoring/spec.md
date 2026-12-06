## ADDED Requirements

### Requirement: The parent shows an unknown level apart from silence

The parent SHALL treat a heartbeat without `rms`, and a last heartbeat older than 12 s while no audio streams, as an unknown level, not as 0. The sound strip SHALL show the hatched no-sound look while the level is unknown. The strip SHALL NOT switch to that look while the parent itself is talking. "All quiet since" SHALL NOT be shown while the level is unknown. The browser parent SHALL behave the same, with the same texts.

#### Scenario: Heartbeat without a level

- **WHEN** the parent drew bars from a heartbeat at 60.0 s and the heartbeat at 70.0 s carries no level
- **THEN** from 70.0 s the strip shows the no-sound look and no bar height

#### Scenario: Level comes back

- **WHEN** a heartbeat with level 0.02 arrives while the level was unknown
- **THEN** the strip draws bars again from the next tick

#### Scenario: Heartbeat missing for 12 s

- **WHEN** the last heartbeat carried 0.4 at 0 s and no audio streams
- **THEN** the bar height holds until 11.999 s and from 12.0 s the strip shows the no-sound look

#### Scenario: Own talk keeps the strip

- **WHEN** the parent holds the talk button and the heartbeats carry no level during the noise pause
- **THEN** the strip does not switch to the no-sound look

#### Scenario: Unknown level is not all quiet

- **WHEN** the level has been unknown since 70.0 s and no noise event ran
- **THEN** "All quiet since" is not shown

#### Scenario: Before the first heartbeat

- **WHEN** the parent is connected and has received no heartbeat and no level yet
- **THEN** the level counts as unknown and the strip shows the hatched no-sound look

#### Scenario: Web shows an unknown level

- **WHEN** the browser parent receives a heartbeat without a level
- **THEN** its strip shows the no-sound look as the Android parent does
