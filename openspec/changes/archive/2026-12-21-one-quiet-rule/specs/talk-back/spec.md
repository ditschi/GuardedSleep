# Spec Delta

## ADDED Requirements

### Requirement: A Listen follows the release of the talk control

Releasing the talk control SHALL end sending at once, whatever the hold length, and SHALL start a Listen of 60 seconds with the buttons "+1 min" and "Stop" (`audio-monitoring` "Listen mode"). A refused talk SHALL start no Listen. There SHALL be no cooldown between two talks. Locking the phone SHALL NOT end the Listen. The browser parent SHALL behave the same.

#### Scenario: Hold 12 s during an alert

- **WHEN** a noise alert runs and Anna holds Talk for 12 s
- **THEN** tone and vibration are silent while she holds, at the release a Listen of 60 s starts by itself with "+1 min" and "Stop", and the alert, still running, goes on after the release

#### Scenario: Hold 5 s without an alert

- **WHEN** no alert runs, Anna holds Talk for 5 s and releases
- **THEN** a Listen of 60 s starts, and she can hold Talk again at once, after the usual 500 ms hold

#### Scenario: Refused talk starts no Listen (failure)

- **WHEN** the baby device refuses the talk because the budget is used up while an alert runs
- **THEN** the alert goes on unchanged with tone, vibration and audio as before, and no Listen starts

#### Scenario: Locked phone keeps listening

- **WHEN** the parent locks the phone 30 s into the Listen
- **THEN** the Listen goes on until 60 s

### Requirement: A release during a running Listen never shortens it

If a Listen already runs at the release of the talk control, it SHALL end at the later of its current end and the release time plus 60 seconds. The buttons "+1 min" and "Stop" stay.

#### Scenario: Release near the end of a Listen

- **WHEN** Anna taps Listen at 21:00:00, holds Talk at 21:00:40 and releases at 21:00:50
- **THEN** the Listen ends at 21:01:50, 60 s after the release, and not at 21:01:00

#### Scenario: Release far from the end of a Listen

- **WHEN** Anna taps Listen at 21:00:00, taps "+1 min" four times, holds Talk at 21:01:00 and releases at 21:01:20
- **THEN** the Listen still ends at 21:05:00, because that is later than 21:02:20

## MODIFIED Requirements

### Requirement: Half duplex

While the parent holds the talk button, the parent unit SHALL NOT play the baby's audio and SHALL keep showing the live level meter. After release it SHALL resume the previous listening state; if the parent was not listening, a Listen of 60 seconds SHALL start so the parent hears the child's reaction (requirement "A Listen follows the release of the talk control").

#### Scenario: Parent was listening

- **WHEN** the parent listens with the lock on, holds the talk button and releases it
- **THEN** the baby's audio is silent on the parent unit while the button is held and plays again after the release, in the Listen that follows the release

#### Scenario: Reaction after the talk

- **WHEN** the parent was not listening and releases the talk button
- **THEN** a Listen of 60 seconds starts, and it ends by itself unless the parent extends it with "+1 min" or stops it earlier

### Requirement: Alerts take precedence over talk

A talk press SHALL silence the tone and vibration of the running noise alert only while the talk control is held; it SHALL NOT be a lasting acknowledgment. Any alert sound or vibration on the parent unit SHALL end a running talk first and then play at its normal level. A test alert SHALL be unavailable while a talk runs. After a talk, the parent unit's alert audio SHALL play on the same output at the same level as before.

#### Scenario: Alert is silent only while the talk is held

- **WHEN** a noise alert runs and Anna holds Talk for 12 s
- **THEN** tone and vibration are silent while she holds, and the alert goes on after the release because it was still running

#### Scenario: Battery warning during a talk

- **WHEN** a baby battery warning with sound is due on the parent unit while the parent holds the talk button
- **THEN** the talk ends, the microphone closes, and then the warning plays

#### Scenario: Alert audio after a talk (failure)

- **WHEN** a noise alert plays on the parent unit after a talk ended
- **THEN** it plays on the same output and at the same level as before the talk

### Requirement: Talk never silences other parents or fault alarms

Neither a talk nor the Listen that follows it SHALL silence noise alerts on another parent device beyond the noise pause of the talk itself, and neither SHALL delay or silence a connection alarm or a battery warning.

#### Scenario: Other parent keeps alerts

- **WHEN** parent A talks and then listens after the talk, and a cry starts 5 s after A's release
- **THEN** parent B, who does not listen, gets a noise alert for that cry

#### Scenario: Link loss during the after-talk listen (failure)

- **WHEN** the link of parent A drops during the Listen that follows A's talk
- **THEN** the connection status and alarm apply at once, as without a listen

#### Scenario: Battery warning during the after-talk listen

- **WHEN** a baby battery warning with sound is due during the Listen that follows a talk
- **THEN** it plays as without a listen

## REMOVED Requirements

### Requirement: After-talk listening is shown apart from sending

**Reason**: The separate "60 s after the talk" rule goes; the Listen that follows the release is the same Listen as `audio-monitoring` "Listen mode" (one tile, one Stop, "+1 min").

**Migration**: See "A Listen follows the release of the talk control" and `audio-monitoring` "Listen mode".

### Requirement: After-talk listening does not acknowledge

**Reason**: No Listen acknowledges an event any more, and a talk press silences the alert only while held (`talk-back` "Alerts take precedence over talk").

**Migration**: See "Alerts take precedence over talk" and `parent-alerts` for what a running alert does during Listen.

### Requirement: After-talk listen is felt at its end and survives the lock

**Reason**: A Listen ends silently, without a vibration (`audio-monitoring` "Listen mode").

**Migration**: The lock behaviour is kept in "A Listen follows the release of the talk control" ("Locked phone keeps listening").
