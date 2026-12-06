## ADDED Requirements

### Requirement: A stale level is never reported

The baby core SHALL send a heartbeat without `rms` when no capture buffer arrived for 3 s (`STALE_LEVEL_MS`), and SHALL report `mic_silent` after 30 s without any capture buffer, counted from the later of the last buffer and the start of the current trusted connection. Without a trusted connection `mic_silent` SHALL NOT be set. A returning buffer SHALL clear `mic_silent` in the same step. Time SHALL come from the platform tick. A talk noise pause SHALL NOT count as a missing buffer.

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

#### Scenario: Outage is not a silent microphone

- **WHEN** no buffer arrives for 60 s without a trusted connection (an outage, or a parent that first connects 60 s after the baby started), and the first buffer arrives 1 s after the trusted connection starts
- **THEN** the baby sends no `mic_silent` true around the connection

#### Scenario: Talk pause is not a stale microphone

- **WHEN** a parent's talk pauses noise detection while buffers keep arriving
- **THEN** `mic_silent` stays false
