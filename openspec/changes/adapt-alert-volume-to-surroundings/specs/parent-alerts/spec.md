# Spec Delta

## ADDED Requirements

### Requirement: Alert start step follows the surroundings

When the sound channel of a new full noise alert starts on the phone speaker with the setting "Adapt start volume to surroundings" on, the parent core SHALL derive an ambient level from one measurement and start the alert audio at a step from it: the minimum step for a quiet room, higher steps for louder surroundings, never below the minimum step and never at the maximum step. Escalation SHALL continue from that step.

#### Scenario: Silent bedroom

- **WHEN** a noise alert starts in a silent bedroom and the ambient level is 0.002
- **THEN** the alert audio starts at the minimum step

#### Scenario: Party

- **WHEN** a noise alert starts at a party and the ambient level is 0.08
- **THEN** the alert audio starts 2 steps above the minimum step and rises from there

#### Scenario: Band edges

- **WHEN** the ambient level is 0.0099, 0.01, 0.0499, 0.05, 0.1499 and 0.15 in turn
- **THEN** the start step is 0, 1, 1, 2, 2 and 3 steps above the minimum step

#### Scenario: Very loud surroundings stay below the maximum

- **WHEN** the ambient level is 0.5 and the highest step is step 2
- **THEN** the alert audio starts at step 1, so the alert still has a step left to rise

#### Scenario: Single bang

- **WHEN** nine of the ten measured frames are 0.002 and one frame is 0.9
- **THEN** the ambient level is 0.002 and the alert audio starts at the minimum step

### Requirement: Fixed start level without a usable measurement

When the measurement is off, not allowed, silenced, invalid or not answered within 1 500 ms of the alert start, the parent core SHALL start the alert audio at the fixed start level, a setting that defaults to the minimum step and is never below it. The alert SHALL NOT wait longer than 1 500 ms for a measurement, and a later answer SHALL be ignored.

#### Scenario: Microphone permission denied (failure)

- **WHEN** the setting is on, the microphone permission is not granted and an alert starts
- **THEN** no measurement is attempted and the alert audio starts at the fixed start level without delay

#### Scenario: Capture silenced by the system (failure)

- **WHEN** all ten measured frames are exactly 0.0
- **THEN** the measurement counts as unavailable and the alert audio starts at the fixed start level

#### Scenario: Measurement too late (failure)

- **WHEN** the platform answers 1 499 ms after the alert start, and in another alert only at 1 501 ms
- **THEN** the first answer is used, and in the second alert the audio starts at the fixed start level at 1 500 ms and the late answer is ignored

#### Scenario: Invalid frames (failure)

- **WHEN** the answer holds a NaN, a negative value, a value above 1.0 or fewer than 5 frames
- **THEN** the measurement counts as unavailable and the alert audio starts at the fixed start level

#### Scenario: Manual start level

- **WHEN** the fixed start level is step 2 and the measurement is off
- **THEN** the alert audio starts at step 2

### Requirement: Measure before the parent's own sound

The parent core SHALL request the measurement when the sound channel of a new alert is due, before the warning tone and the audio, so the parent's own speaker is not measured. It SHALL NOT measure when sound is off, when parent audio is already playing, when the output route is not the phone speaker, or when an event continues under the 2-minute quiet rule. Vibration and the screen SHALL NOT wait for it.

#### Scenario: Measure before the tone

- **WHEN** an alert starts with the setting on
- **THEN** the measurement is requested first, the warning tone and the audio follow its answer or the timeout, and vibration and the screen start at once

#### Scenario: Sound after a delay

- **WHEN** the preset is "Vibrate first" and an alert starts
- **THEN** screen and vibration start at once without a measurement, and the measurement is requested at 60 s when the sound is due

#### Scenario: Sound is off

- **WHEN** sound is off and an alert starts
- **THEN** the microphone is not opened

#### Scenario: Already listening

- **WHEN** an alert starts while the parent is listening and audio is playing
- **THEN** no measurement is requested and the playing level is kept

#### Scenario: Headphones connected

- **WHEN** the sound of an alert starts while the output route is headphones or Bluetooth
- **THEN** no measurement is requested and the alert audio starts at the minimum step

#### Scenario: Event continues

- **WHEN** noise returns within 2 minutes after an event ended
- **THEN** the same event continues and no new measurement is requested

### Requirement: Adapted start keeps the safety net

An adapted start step SHALL NOT delay the safety net: full volume SHALL still be reached at the latest 90 s after the sound channel starts, a higher start step SHALL reach full volume no later than the minimum step would, and the warning tone SHALL repeat at every step until a reaction without a new measurement.

#### Scenario: Adapted start reaches full volume sooner

- **WHEN** the alert audio starts at step 2 with steps 0 to 4 every 30 s
- **THEN** step 3 follows at 30 s and full volume at 60 s, and from the minimum step full volume would still come at 90 s

#### Scenario: Tone repeats at the step level

- **WHEN** the step rises while the parent has not reacted
- **THEN** the warning tone repeats at the level of that step and no measurement is requested

### Requirement: Measured loudness stays local

The ambient level SHALL be held only in memory until the alert event ends. No audio SHALL be recorded or stored, and the level SHALL NOT appear in any message, log line, notification, stored file or pairing material.

#### Scenario: Level never leaves the device (failure)

- **WHEN** a simulated alert runs with a known ambient level
- **THEN** the level appears in no outgoing message, log line, notification text or stored file in any encoding

#### Scenario: Level is dropped with the event

- **WHEN** the alert event has ended and a new alert starts
- **THEN** the old level is gone and a new measurement is requested

### Requirement: Adaptation setting and disclosure

The setting "Adapt start volume to surroundings" SHALL be off by default and stored on the parent device only, never in pairing material, a preset, Custom or the session-only quick switch. Turning it on SHALL show a disclosure that the phone briefly listens to the room when an alert starts, measures the loudness and keeps no sound, and SHALL request the microphone permission then, never during an alert.

#### Scenario: Turn on without permission

- **WHEN** the parent turns the setting on and the microphone permission is missing
- **THEN** the disclosure is shown and the permission is requested, and a refusal leaves the setting off with a note

#### Scenario: Turn off

- **WHEN** the setting is off and an alert starts
- **THEN** the microphone is not opened

#### Scenario: Permission revoked later (failure)

- **WHEN** the setting is on, the permission is revoked in the system settings and an alert starts
- **THEN** the alert audio starts at the fixed start level and the setting shows that the microphone is not allowed

### Requirement: Test alert names the start volume

The test alert SHALL run the measurement when the setting is on and the sheet SHALL name the start volume it chose in words (quiet, normal, loud, very loud), or say that the start volume is fixed when the setting is off or the measurement failed.

#### Scenario: Test shows the start volume

- **WHEN** the parent runs a test alert with the setting on and an ambient level of 0.08
- **THEN** the sheet says the alert would start at the "loud" volume

#### Scenario: Test with the setting off

- **WHEN** the parent runs a test alert with the setting off
- **THEN** the sheet says the start volume is fixed
