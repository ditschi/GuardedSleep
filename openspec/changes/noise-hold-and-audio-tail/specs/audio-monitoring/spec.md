# Spec Delta

## MODIFIED Requirements

### Requirement: Sensitivity settings

The baby unit SHALL let the user set the threshold with a slider and a live level preview, and the hold time to 1, 2, 3, 5, 10 or 15 seconds (default 5). The slider SHALL move in even steps of loudness (decibels) from about −55 dBFS at its sensitive end to about −15 dBFS; its default SHALL detect normal talking at about 2 metres on a reference phone without firing in a quiet room. Every threshold the slider can set SHALL be accepted by both devices in every message that carries it.

#### Scenario: Setting up a noisy room

- **WHEN** the user moves the threshold slider while the room is quiet
- **THEN** the live preview shows the current level against the new threshold

#### Scenario: Slider halfway

- **WHEN** the user sets the slider to its middle
- **THEN** the threshold is halfway between both ends in decibels, not in linear level

#### Scenario: Most sensitive setting reaches the parent (failure guard)

- **WHEN** the user sets the most sensitive threshold
- **THEN** the parent still receives and shows the baby unit's status, including battery and microphone state

#### Scenario: Short hold times are offered

- **WHEN** a fresh baby unit shows the hold choices
- **THEN** they are 1, 2, 3, 5, 10 and 15 seconds, and 5 seconds is selected

#### Scenario: Hold of 1 second catches a short cry

- **WHEN** the hold time is 1 second and a cry of 1.2 seconds stays above the threshold
- **THEN** the gate turns loud 1.0 second after the first loud sample and the parent receives one noise event

#### Scenario: Cough shorter than the hold time

- **WHEN** the hold time is 1 second and a single cough of 0.8 seconds is above the threshold
- **THEN** the gate stays quiet, the parent receives no noise event and no audio leaves the baby unit

#### Scenario: Changing the hold time fires no alert (failure guard)

- **WHEN** the user changes the hold time from 5 seconds to 1 second while the room is quiet
- **THEN** no noise event starts from the change alone

### Requirement: Audio only on demand

The baby unit SHALL send audio only while the noise gate is loud, the audio tail runs, the parent is listening, or a test alert runs. Otherwise it SHALL detach the microphone track from the audio sender, so no RTP packets are sent, and SHALL keep the track disabled as well, so a failed detach can only send silence. Capture SHALL keep running while the track is detached, so the noise gate keeps hearing the room.

#### Scenario: Quiet night

- **WHEN** the room is quiet and the parent is not listening
- **THEN** the baby unit sends no RTP packets, and the noise gate keeps receiving microphone buffers

#### Scenario: Noise after a quiet hour is detected

- **WHEN** the room was quiet for an hour with the track detached and a baby cries
- **THEN** the core raises the noise event within the hold time

#### Scenario: Audio starts quickly after a quiet hour

- **WHEN** the noise gate turns loud after an hour without audio
- **THEN** the first audio packet leaves the baby unit within 250 ms of the gate change

#### Scenario: Parent not talking

- **WHEN** the parent is monitoring and does not hold the talk button
- **THEN** the parent unit sends no audio and its microphone is closed

## ADDED Requirements

### Requirement: Audio tail setting

The baby unit SHALL let the user set the audio tail to 2 (shown as "short"), 5, 10, 15, 30 or 60 seconds (default 15) next to the threshold and the hold time. The settings SHALL NOT forbid any value inside the ranges the core accepts; a risky value SHALL show a warning hint instead. Choosing a hold time of 1 second SHALL show the hint "more alerts". The parent unit SHALL NOT show or change the tail, and no message SHALL carry it.

#### Scenario: Audio tail choices and default

- **WHEN** a fresh baby unit shows the audio tail setting
- **THEN** the choices are 2 ("short"), 5, 10, 15, 30 and 60 seconds, 15 seconds is selected, and nothing below 2 seconds is offered

#### Scenario: Audio tail below the minimum is raised

- **WHEN** a stored audio tail of 1 second is loaded
- **THEN** the baby unit uses 2 seconds, and a core input of 1 second is ignored like an out-of-range hold time

#### Scenario: Hold of 1 second shows a hint

- **WHEN** the user selects a hold time of 1 second
- **THEN** the setting shows the hint "more alerts", the choice is accepted, and no other hold time shows it

### Requirement: Audio tail

After a loud gate the baby core SHALL keep the audio running until the last sample at or above the threshold plus the longer of the audio tail and 2 seconds (the gate's release), so a tail of 2 seconds is today's behaviour; every such sample SHALL restart the tail. The tail SHALL start only behind a gate that turned loud, and SHALL NOT change the gate, the noisy stretch, the room activity or any noise event; it only keeps the microphone path open.

#### Scenario: Audio continues after the last loud sample

- **WHEN** the audio tail is 15 seconds, the child cries from 0 s to 20 s, the gate turns loud at 5 s and the last loud sample is at 20.0 s
- **THEN** audio streams until 35.0 s and then the microphone track is detached, and the gate turns quiet at 22 s as before

#### Scenario: A sound inside the tail restarts it

- **WHEN** the audio tail is 15 seconds, the last loud sample of a loud gate was at 20.0 s and a whimper of 0.3 seconds shorter than the hold time follows at 30 s
- **THEN** audio streams until 45.3 s and the parent receives no new noise event

#### Scenario: Sound that never passed the hold time leaves no tail

- **WHEN** the room was quiet and a single cough of 0.8 seconds is above the threshold at 10 s with a hold time of 1 second
- **THEN** no audio leaves the baby unit

#### Scenario: Minimum tail is today's behaviour

- **WHEN** the audio tail is 2 seconds and the last loud sample is at 20.0 s
- **THEN** audio ends together with the gate's turning quiet, about 22.0 s, exactly as without a tail, and the next gate change still starts audio within 250 ms

#### Scenario: Tail of 5 seconds

- **WHEN** the audio tail is 5 seconds and the last loud sample is at 20.0 s
- **THEN** audio ends at 25.0 s

#### Scenario: The tail never changes gates or alerts

- **WHEN** the same level samples run with the tail at 2 seconds and at 60 seconds
- **THEN** the gate changes and the noise events are identical, and only the time the microphone path is open differs

#### Scenario: A sound inside the tail lasts the hold time

- **WHEN** the tail runs and a new sound stays above the threshold for the hold time
- **THEN** the gate turns loud again with a noise alert as today, and the tail restarts behind that sound's last loud sample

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
- **THEN** audio keeps flowing until the parent stops listening or 60 minutes pass

### Requirement: Audio tail follows pause, talk and setting changes

A level during a talk's noise pause SHALL NOT restart the tail. A changed tail setting SHALL apply live: the tail ends at the last loud sample plus the longer of the current setting and 2 seconds, and a change alone SHALL NOT open the audio or raise an alert. A baby unit that serves several parent links SHALL use one tail, started by the shared gate, and a web baby SHALL follow the same rules.

#### Scenario: Paused alerts do not stop the tail

- **WHEN** the parent paused noise alerts and the tail runs
- **THEN** the baby unit streams the tail as it streams a loud gate, and the pause decides only the parent's alerts

#### Scenario: Talk's noise pause does not restart the tail

- **WHEN** a talk's noise pause starts while the tail runs
- **THEN** no level of the pause restarts the tail, the tail may end during the talk, and the gate and the tail start fresh after the talk's 2-second tail

#### Scenario: Shorter tail applies at once

- **WHEN** the tail is 15 seconds, the last loud sample was 8 seconds ago and the user sets 5 seconds
- **THEN** the audio stops at once, and setting 30 seconds instead lets it run to 30 seconds after the last loud sample

#### Scenario: Changing the tail while quiet (failure guard)

- **WHEN** the user changes the audio tail while the room is quiet and no tail runs
- **THEN** no audio opens and no noise event starts

#### Scenario: Several parents share one tail

- **WHEN** a baby unit serves two parent links
- **THEN** one tail, started by the shared gate, keeps the audio open for both links

#### Scenario: Web baby follows the tail rules

- **WHEN** a web baby has an audio tail of 15 seconds
- **THEN** it follows the same rules as the Android baby unit, and the setting is in the web settings list
