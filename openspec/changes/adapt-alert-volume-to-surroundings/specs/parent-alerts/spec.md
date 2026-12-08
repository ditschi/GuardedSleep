# Spec Delta

## ADDED Requirements

### Requirement: Alert start step follows the surroundings

When the sound channel of a new full noise alert starts on the phone speaker with the setting "Adapt start volume to surroundings" on, the parent core SHALL derive an ambient level from one measurement (the 20th percentile by nearest rank of its ten 100 ms frames, so one bang does not count) and start the alert audio at a step from it: the minimum step for a quiet room, higher steps for louder surroundings, never below the minimum step and never at the maximum step. Escalation SHALL continue from that step.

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

When the measurement is off, not allowed, silent (all frames below 1e-6, or all frames equal), invalid or not answered within 1 500 ms of the measure request (sent when the sound channel is due), the parent core SHALL start the alert audio at the fixed start level, a setting that defaults to the minimum step, is never below it and at most the maximum step. The alert SHALL NOT wait longer than 1 500 ms for a measurement, and a later answer SHALL be ignored.

#### Scenario: Microphone permission denied (failure)

- **WHEN** the setting is on, the microphone permission is not granted and an alert starts
- **THEN** no measurement is attempted and the alert audio starts at the fixed start level without delay

#### Scenario: Capture silenced by the system (failure)

- **WHEN** all ten measured frames are 0.0, or all are 1e-7
- **THEN** the measurement counts as unavailable and the alert audio starts at the fixed start level

#### Scenario: Constant frames (failure)

- **WHEN** all ten measured frames are 0.01
- **THEN** the measurement counts as unavailable, because a live microphone never gives a variance of 0, and the alert audio starts at the fixed start level

#### Scenario: Quiet room is not silence

- **WHEN** nine measured frames are 1e-6 and one is 2e-6
- **THEN** the ambient level is 1e-6 and the alert audio starts at the minimum step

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

- **WHEN** the sound of an alert starts while the output route is headphones (wired) or Bluetooth
- **THEN** no measurement is requested and the alert audio starts at the minimum step

#### Scenario: Event continues

- **WHEN** noise returns within 2 minutes after an event ended
- **THEN** the same event continues and no new measurement is requested

### Requirement: Adapted start keeps the safety net

An adapted start step SHALL NOT delay the safety net: full volume SHALL still be reached at the latest 90 s after the sound channel starts, a higher start step SHALL reach full volume no later than the minimum step would, and the warning tone SHALL repeat at every step until a reaction without a new measurement.

#### Scenario: Adapted start reaches full volume sooner

- **WHEN** the alert audio starts at step 2 with steps 0 to 4 at the 20 s marks after the sound starts
- **THEN** step 3 follows at 20 s and full volume at 40 s, while from the minimum step full volume would come at 80 s

#### Scenario: Tone repeats at the step level

- **WHEN** the step rises while the parent has not reacted
- **THEN** the warning tone repeats at the level of that step and no measurement is requested

### Requirement: Measured loudness stays local

The ambient level and the raw frame values SHALL be held only in memory until the alert event ends. No audio SHALL be recorded or stored, and neither SHALL appear in any message (none goes to the baby unit), log line, notification, stored file, saved state or pairing material. The acknowledgement of a noise message SHALL be sent on receipt, not after the measurement.

#### Scenario: Level never leaves the device (failure)

- **WHEN** a simulated alert runs with a known ambient level and known raw frames
- **THEN** neither the level nor any frame value appears in any outgoing message, log line, notification text or stored file in any encoding

#### Scenario: Level is dropped with the event

- **WHEN** the alert event has ended and a new alert starts
- **THEN** the old level is gone and a new measurement is requested

#### Scenario: Acknowledgement not delayed by the measurement

- **WHEN** a noise message arrives and a measurement follows
- **THEN** the acknowledgement leaves at receipt, at the same time as without the setting

### Requirement: The measurer holds nothing

The platform measurer SHALL hold only the ten frame values, SHALL use no log, file or MediaRecorder, SHALL be the only `AudioRecord` user for the room measurement (talk-back keeps its own capture, and the core never requests a measurement while a talk holds the microphone), and SHALL be reachable only from the core's measure request: no exported component, intent or other IPC SHALL start it. The band SHALL reach the contract model only for the test alert sheet, SHALL NOT enter saved state and SHALL be cleared when the sheet closes.

#### Scenario: Measurer holds ten values

- **WHEN** the measurer source and the manifest are checked
- **THEN** no log, file, MediaRecorder or second `AudioRecord` use exists, only ten floats are held, and no exported component can start it

#### Scenario: Band cleared with the sheet

- **WHEN** the test alert sheet closes or the screen is rotated
- **THEN** the band is not in saved state and is gone from the contract model once the sheet is closed

### Requirement: Adaptation setting and disclosure

The setting "Adapt start volume to surroundings" SHALL be off by default and stored on the parent device only, never in pairing material, a preset, Custom or the session-only quick switch. Turning it on SHALL show a disclosure: the phone listens to the room for about 1 s when sound starts, keeps no sound, the microphone indicator shows for that second and the system privacy dashboard logs it. It SHALL request the permission then, never during an alert, offer the setting once and never nag.

#### Scenario: Turn on without permission

- **WHEN** the parent turns the setting on and the microphone permission is missing
- **THEN** the disclosure is shown and the permission is requested, and a refusal leaves the setting off with a note

#### Scenario: Do not ask again

- **WHEN** the parent refuses with "Don't ask again"
- **THEN** the setting is off and shows a note with a link to the system settings, and the app asks no more

#### Scenario: Offered once

- **WHEN** the parent dismisses the offer on the test alert sheet
- **THEN** the offer does not appear again

#### Scenario: Turn off

- **WHEN** the setting is off and an alert starts
- **THEN** the microphone is not opened

#### Scenario: Permission revoked later (failure)

- **WHEN** the setting is on, the permission is revoked in the system settings and an alert starts
- **THEN** the alert audio starts at the fixed start level and the setting shows that the microphone is not allowed

### Requirement: Test alert names the start volume

The test alert SHALL run the measurement when the setting is on and the sheet SHALL name the start volume it chose in words, one per band of the ambient level (below 0.01 quiet, below 0.05 normal, below 0.15 loud, otherwise very loud), say that the start volume is fixed when the setting is off, or say that the microphone is not working when capture was silent or constant, never "quiet".

#### Scenario: Test shows the start volume

- **WHEN** the parent runs a test alert with the setting on and an ambient level of 0.08
- **THEN** the sheet says the alert would start at the "loud" volume

#### Scenario: Test shows capture not working (failure)

- **WHEN** the parent runs a test alert and all measured frames are 1e-7
- **THEN** the sheet says the microphone is not working and does not call the room quiet

#### Scenario: Test with the setting off

- **WHEN** the parent runs a test alert with the setting off
- **THEN** the sheet says the start volume is fixed

### Requirement: Measurement requests are limited

The core SHALL emit `measure_ambient` at most once per alert event and at most once per 60 s overall, SHALL NOT emit it for a duplicate or replayed noise message (the replay state of `signaling-mailboxes` "Replay state per run" drops those) or for a soft start, and a test alert SHALL count against the 60 s.

#### Scenario: Test alert counts against the limit

- **WHEN** the parent runs a test alert that measures and runs a second one within 60 s
- **THEN** the second test emits no request

#### Scenario: One request per event

- **WHEN** an event has had its measurement and noise messages keep arriving
- **THEN** no second request is emitted for that event

#### Scenario: Sixty seconds between requests

- **WHEN** a request was emitted and a new event starts 59 s later, and in another run at 60 s
- **THEN** the first uses the fixed start level without a request and the second emits a request

#### Scenario: Replayed noise message (failure)

- **WHEN** a captured noise message is resent within the run
- **THEN** it is dropped, no event starts and no request is emitted

#### Scenario: Soft start never measures

- **WHEN** a soft start begins its sound (soft re-arm, breakthrough, or a pause ending with noise)
- **THEN** the alert audio starts at the minimum step and no request is emitted

### Requirement: Platform accepts only a bounded measure request

The platform SHALL accept a measure request only while the core's alert-in-flight state is set, SHALL use a fixed window of 1 000 ms and ignore `window_ms`, SHALL drop a request while one is open, and SHALL check the audio route before opening the microphone so a Bluetooth headset is not switched to the call profile. While the audio mode is in a call or in communication it SHALL answer unavailable without opening the microphone, request no audio focus and change no mode.

#### Scenario: No measurement during a call

- **WHEN** a measure request arrives while the phone is in a call
- **THEN** the platform opens no microphone and answers unavailable, so the alert starts at the fixed start level

#### Scenario: Request without an alert (failure)

- **WHEN** a measure request arrives while no alert is in flight
- **THEN** the platform opens no microphone

#### Scenario: Second request while one is open (failure)

- **WHEN** a second request arrives during a running measurement
- **THEN** it is dropped and one measurement answers

#### Scenario: Window is fixed

- **WHEN** a request carries a window of 60 000 ms
- **THEN** the capture lasts 1 000 ms

#### Scenario: Route checked first

- **WHEN** a Bluetooth headset is the output route and a request arrives
- **THEN** the route is seen before any capture and no capture opens

### Requirement: Local user only for the test alert measurement

The measurement of a test alert SHALL start only from the local user's action on the parent device. A test event that arrives from the baby unit SHALL run the alert chain without measuring.

#### Scenario: Test alert from outside (failure)

- **WHEN** the baby unit injects a test event
- **THEN** the alert chain runs at the fixed start level and no measurement is requested

### Requirement: Service type follows setting and permission

The parent monitoring service SHALL start with foreground-service type `microphone` only while the setting is on and `RECORD_AUDIO` is granted at that moment, and otherwise without the type and with the fixed start level. It SHALL re-evaluate the type at every start and restart after a later grant or when the setting is turned off.

#### Scenario: Service type follows setting and permission

- **WHEN** the service starts with the setting on and the permission granted, and in another start with the permission missing
- **THEN** the first has type `microphone` and the second starts without it and does not fail

#### Scenario: Permission granted later

- **WHEN** the permission is granted while the service runs without the type
- **THEN** the service restarts with the type

#### Scenario: Setting turned off while running

- **WHEN** the setting is turned off while the service runs with the type
- **THEN** the service restarts without the type

#### Scenario: Restart deferred during alert

- **WHEN** the setting or the permission changes while an alert is in flight
- **THEN** the service restart waits until the event ends and the alert is never interrupted

#### Scenario: Type refused, monitoring continues (failure)

- **WHEN** the service start with type `microphone` throws
- **THEN** the service starts without the type, the fixed start level applies and monitoring continues, and a system-started service counts as "no type" until the next foreground start
