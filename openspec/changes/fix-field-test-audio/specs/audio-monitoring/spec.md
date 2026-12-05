## ADDED Requirements

### Requirement: A stale level is never reported

The baby core SHALL send a heartbeat without `rms` when no capture buffer arrived for 3 s (`STALE_LEVEL_MS`), and SHALL report `mic_silent` after 30 s without any capture buffer, counted from the later of the last buffer and the start of monitoring. A returning buffer SHALL clear `mic_silent` in the same step. Time SHALL come from the platform tick. A talk noise pause SHALL NOT count as a missing buffer.

#### Scenario: Capture stops after a quiet start

- **WHEN** buffers arrive until 60.0 s with a last level of 0.0312 and none after that
- **THEN** the heartbeat at 60.0 s carries 0.0312, the heartbeat at 70.0 s carries no level, `mic_silent` is false at 89.9 s and the baby sends `mic_silent` true at 90.0 s

#### Scenario: A gap under 3 s is not stale

- **WHEN** buffers stop for 2.9 s and resume
- **THEN** a heartbeat inside the gap carries the last level, and a heartbeat at exactly 3.0 s without a buffer carries none

#### Scenario: Buffers return

- **WHEN** `mic_silent` was reported at 90.0 s and a buffer with level 0.02 arrives at 95.0 s
- **THEN** the baby sends `mic_silent` false in that step and the next heartbeat carries 0.02

#### Scenario: No buffer ever arrives

- **WHEN** monitoring starts at 0 s and the capture never delivers a buffer
- **THEN** the heartbeats at 10 s and 20 s carry no level and the baby sends `mic_silent` true at 30.0 s

#### Scenario: Talk pause is not a stale microphone

- **WHEN** a parent's talk pauses noise detection while buffers keep arriving
- **THEN** `mic_silent` stays false

### Requirement: The parent shows an unknown level apart from silence

The parent SHALL treat a heartbeat without `rms`, and a last heartbeat older than 12 s while no audio streams, as an unknown level, not as 0. The sound strip SHALL show the no-sound look while the level is unknown. The strip SHALL NOT switch to that look while the parent itself is talking. "All quiet since" SHALL NOT be shown while the level is unknown. The browser parent SHALL behave the same, with the same texts.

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

#### Scenario: Web shows an unknown level

- **WHEN** the browser parent receives a heartbeat without a level
- **THEN** its strip shows the no-sound look as the Android parent does
