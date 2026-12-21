# Spec Delta

## ADDED Requirements

### Requirement: Event numbers per link

Each link's gate SHALL give that link a new event number for every loud episode. Parents SHALL NOT be correlated through an acknowledgement of a noise event; a parent device is silenced by another parent only through a child state (`link-supervision` "Child state lease in the baby hub").

#### Scenario: Event numbers are per link

- **WHEN** A's gate opens and B's opens 4 s later in the same sound
- **THEN** each alert carries its own link's event number

#### Scenario: Missed-events log per link

- **WHEN** a released parent B returns after A's gate raised events that B's own gate never opened
- **THEN** B is told only of events its own gate raised, each with its own time and level, and its gate kept running while it was released or offline

### Requirement: A re-report continues the event of its link

A re-report SHALL carry the event number of the link's latest full alarm, start no new missed-events entry on a trusted link and send a `noise_alert` with the re-report marker. A re-report on a link that is not trusted SHALL count as a missed sound in the missed-events report (count, maximum level, offset).

#### Scenario: Re-report during an outage is a missed sound

- **WHEN** the link to the parent is down at 50.9 s and the gate re-reports there
- **THEN** the missed-events report counts the sound (count, maximum level, offset) and the parent sees it after the recovery
- **WHEN** the link comes up while the gate is loud from that re-report
- **THEN** the baby sends a normal noise event, and a missed-events report first

### Requirement: A sustained sound after an alert gives a full alarm

The loud time and the noisy stretch SHALL keep counting through the re-report. The baby SHALL send a normal `noise_alert` without the marker, a full alarm, when either the old rule holds (stretch lasted the hold, loud samples cover half of the last hold) or the loud time since the gate turned quiet reaches the hold, whichever comes first. The 30-second limit SHALL NOT hold it back.

#### Scenario: Sustained cry after an alert gives a re-report and then a full alarm

- **WHEN** the hold time is 5 seconds, a cry from 0 to 8 s opened the gate at 4.9 s, the gate turned quiet at 9.9 s, and a cry of 6 seconds starts at 50 s
- **THEN** the parent receives a `noise_alert` with the re-report marker at 50.9 s, and a normal `noise_alert` without the marker at 54.9 s, when the loud time since the gate turned quiet reaches 5.0 seconds
- **WHEN** the cry lasts only 4.5 seconds
- **THEN** only the re-report at 50.9 s is sent

#### Scenario: Dense sound after an alert upgrades as today

- **WHEN** the hold time is 5 seconds, the window is 30 seconds, an alert happened, the gate has turned quiet, and a sound of 2 seconds on and 1.5 seconds off starts at t0 (loud samples t0+0.0 to t0+1.9, t0+3.5 to t0+5.4)
- **THEN** the parent receives the re-report at t0+0.9 s, and a normal `noise_alert` without the marker at t0+5.0 s, where the old rule holds (the stretch lasted the hold and loud samples cover at least half of the last hold), the same offset as in "Dense sound opens as today (union)"
- **THEN** the loud time alone would reach the hold only at t0+7.9 s, so the upgrade does not wait for it

#### Scenario: A cry of minutes inside the event window always reaches a full alarm (failure guard)

- **WHEN** an alert with its last loud sample at 7.9 s was followed by a re-report at 50.9 s, the gate turned quiet at 53.1 s, and a continuous cry of 3 minutes starts at 60 s, where the 30-second limit still holds back a re-report
- **THEN** the limit does not hold it back and a full alarm is sent at 64.9 s, when the loud time since the gate turned quiet reaches 5.0 seconds

## MODIFIED Requirements

### Requirement: Ongoing noise when the link comes up

When a link to the parent becomes trusted (the first link or a recovery) while the noise gate is loud, the baby unit SHALL send a noise event in the same tick (the same core clock value), after the missed-events report. The missed-events report and the live noise event SHALL both reach the parent; neither replaces the other. The baby unit SHALL send nothing extra while the gate is quiet, and SHALL send one event, not one per tick, while the room stays loud on a trusted link.

#### Scenario: Baby still crying when the link comes up

- **WHEN** the noise gate turned loud at level 0.5 while no trusted link existed and the gate is still loud when the link becomes trusted
- **THEN** the baby unit sends exactly one noise event with level 0.5 to the parent, the parent receives it with `probe` false, and the parent alerts

#### Scenario: Noise stopped before the link comes up

- **WHEN** the gate was loud, then turned quiet, and the link becomes trusted afterwards
- **THEN** the parent receives no noise event

#### Scenario: Hold time not over when the link comes up

- **WHEN** a loud level has begun but the gate is not yet loud when the link becomes trusted
- **THEN** the baby unit sends no event at trust, and exactly one noise event follows when the gate turns loud

#### Scenario: Noise through an outage

- **WHEN** the baby loses its network for 45 s, hears level 0.5 for 3 s during the outage, still hears it when the network returns, and the link recovers
- **THEN** the parent receives the missed-events report and then the noise event (level 0.5) in the same tick, in that order; the missed-events notice and the noise alert are both visible in the parent's state, and the parent alerts once: the active alert setting's channel sequence starts once

#### Scenario: Paused parent

- **WHEN** Quiet runs on the parent device, the room turns loud on a trusted link, and Quiet has neither reached its shown time nor ended by a breakthrough
- **THEN** the parent receives the noise event and starts no alert channel for it (no display alert, vibration or sound)

#### Scenario: Loud room on a trusted link

- **WHEN** the room stays at level 0.5 for 60 s on a trusted link
- **THEN** the parent receives exactly one noise event, from the quiet-to-loud change

### Requirement: Listen mode

The parent SHALL start Listen with one tap. It is a check of 60 seconds, reads "Listening, 60 s" with the buttons "+1 min" and "Stop", and each "+1 min" adds 60 seconds without an upper limit. The core SHALL own the timer and send listen-off to the baby at the end; a resume after a reconnect uses the remaining time. Listen ends without a vibration, counts as a reaction (`parent-alerts` "Listen does not silence alerts") and is unavailable while not connected.

#### Scenario: Forgotten open microphone

- **WHEN** Anna taps Listen at 21:00:00 and forgets it
- **THEN** the room audio plays, the line reads "Listening, 60 s" with the buttons "+1 min" and "Stop", and at 21:01:00 the audio stops by itself and nothing vibrates, and the core has sent listen-off to the baby

#### Scenario: One tap at 3 AM

- **WHEN** the parent taps Listen once while connected
- **THEN** the child's audio plays and the line reads "Listening, 60 s" with the buttons "+1 min" and "Stop"

#### Scenario: Extending Listen

- **WHEN** Anna taps "+1 min" four times while listening from 21:00:00
- **THEN** the room audio runs until 21:05:00, and there is no upper limit, because every minute needs a tap

#### Scenario: Listen does not hide the connection alarm (failure)

- **WHEN** the media connection fails for 30 s while Anna listens
- **THEN** the connection alarm follows its own rules and Listen does not hide it

### Requirement: Audio tail cap

The audio tail SHALL end at the latest 3 minutes after the gate turned quiet, however often sounds restart it. A gate that turns loud again SHALL start a new run, a loud gate SHALL never be cut, and a parent who is listening SHALL keep the audio running past the tail and the cap.

#### Scenario: Cap on the tail

- **WHEN** the audio tail is 60 seconds, the gate turned quiet at 100 s and a short sound comes every 30 seconds
- **THEN** audio stops at 280 s although the last sound came at 270 s, the gate and the parent's alerts are unaffected, and a short sound at 290 s does not reopen the audio

#### Scenario: Cap boundary

- **WHEN** the gate turned quiet at 100 000 ms and a short sound keeps restarting the tail
- **THEN** audio still runs at 279 999 ms and is off at 280 000 ms

#### Scenario: A long cry is not cut by the cap

- **WHEN** the gate stays loud for 10 minutes
- **THEN** audio streams the whole time, because the cap counts only tail time behind a quiet gate

#### Scenario: Listening goes on past the tail (failure guard)

- **WHEN** the parent taps Listen during the tail and the tail ends or the cap is reached
- **THEN** audio keeps flowing until Listen ends

### Requirement: Paused levels do not reach the parent

During a talk's noise pause the baby unit SHALL send heartbeats without a level and mark the pause in its status, and the parent SHALL NOT let levels from the pause extend or restart a noise event.

#### Scenario: Talk does not keep a noise event alive (failure)

- **WHEN** a noise event is running, the baby falls quiet and a parent then talks loudly for 30 seconds
- **THEN** the levels during the talk neither extend the event nor start an alert when Quiet ends

### Requirement: The count restarts only when the gate turns quiet

The gate SHALL turn quiet as before, 2 seconds after the last sample at or above the threshold, and the audio tail and the loud flag in the heartbeat SHALL end at the same moments as before. The count SHALL restart when the gate turns quiet and after a talk-back restart, and SHALL NOT restart when the noisy stretch expires without the gate being loud.

#### Scenario: Loud time is not counted again after the gate turns quiet

- **WHEN** a cry from 0 to 6 s opened the gate (last loud sample at 5.9 s, event window until 125.9 s), the gate turned quiet at 7.9 s, and a cry of 2 seconds follows at 130 s
- **THEN** the gate stays quiet, because the loud time of the first cry was dropped when the gate turned quiet and the sound is after the event window

#### Scenario: Stretch expiry keeps the loud time

- **WHEN** the hold time is 5 seconds, the window is 30 seconds and the child cries 2 seconds on and 3 seconds off from 0 s, so that the noisy stretch expires in every pause
- **THEN** the loud time is not cleared by the expiry and the gate turns loud at 10.9 s

#### Scenario: Gate still turns quiet after 2 seconds

- **WHEN** the gate is loud and no sample reaches the threshold for 2 seconds
- **THEN** the gate turns quiet at that sample, whatever the window

## REMOVED Requirements

### Requirement: A re-report continues the event

**Reason**: Rewritten as "A re-report continues the event of its link": the scenario "Re-report keeps the claim calm" described the per-event claim, which the child state replaces, and has no confirmed example.

**Migration**: See "A re-report continues the event of its link".

### Requirement: A sustained sound after an alert is a full alarm

**Reason**: Rewritten as "A sustained sound after an alert gives a full alarm": no claim silences a parent any more; the scenario "Sustained cry after an alert rings the silenced parent" has no confirmed example.

**Migration**: See "A sustained sound after an alert gives a full alarm".

### Requirement: Event numbers per link, correlated by the claim

**Reason**: The per-event claim (180 s, `noise_ack`) is replaced by the child state of `link-supervision` "Child state lease in the baby hub". The two scenarios that do not depend on the claim move to the new requirement "Event numbers per link".

**Migration**: Use "Event numbers per link" for the event number and the missed-events log. The claim scenarios (acknowledging ends the other's alert, a gate opening after the acknowledgement, claim ended, reopening after its own quiet, a new sound after silence, only one parent's gate opened) have no replacement.
