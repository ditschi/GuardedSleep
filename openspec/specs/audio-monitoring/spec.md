# audio-monitoring Specification

## Purpose

Detect the child's noise on the baby unit, bring the child's audio to the parent only when needed and only in that direction, and never make a sound, vibration or light next to the child. Migrated from ADR-003 §1, ADR-018 §2–§3 and the audio, communication and UI feature docs, as built in the core and on Android.

## Requirements

### Requirement: Local noise detection

While monitoring, the baby unit SHALL capture audio continuously and analyse it on the device. Each level sample SHALL count for the time since the previous sample, at most 1 second.

#### Scenario: Door slams

- **WHEN** a single loud sound lasts shorter than the hold time
- **THEN** no noise event is sent

#### Scenario: Baby cries

- **WHEN** the level stays above the threshold for the hold time
- **THEN** the baby unit sends a noise event with its level to the parent

#### Scenario: Talking with natural pauses

- **WHEN** people talk near the baby unit above the threshold for 6 seconds with pauses of up to half a second between words, and the hold time is 5 seconds
- **THEN** the gate turns loud and the baby unit sends a noise event

#### Scenario: Crying after a long noisy background (failure guard)

- **WHEN** a TV kept the level above the threshold for a third of the time during the last minute and then the child cries continuously
- **THEN** the gate turns loud no later than one hold time plus one sample after the crying started

#### Scenario: Sparse samples

- **WHEN** level samples arrive only once per second (a throttled browser tab) and the child cries continuously
- **THEN** the gate still turns loud after the hold time

#### Scenario: Continuous sound shorter than the hold time

- **WHEN** a continuous sound lasts 4 seconds and the hold time is 5 seconds
- **THEN** no noise event is sent

#### Scenario: Occasional knocks

- **WHEN** short knocks above the threshold cover less than half of every hold-time window
- **THEN** no noise event is sent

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

- **WHEN** the parent has paused noise alerts for 10 minutes, the room turns loud on a trusted link, and the pause is still active (under 2 minutes since the last loud report, inside the 10 minutes, the connection never down)
- **THEN** the parent receives the noise event and starts no alert channel for it (no display alert, vibration or sound)

#### Scenario: Loud room on a trusted link

- **WHEN** the room stays at level 0.5 for 60 s on a trusted link
- **THEN** the parent receives exactly one noise event, from the quiet-to-loud change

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

### Requirement: Listen mode

The parent SHALL start listening with one tap on Listen and stop it with another tap; while listening, the Listen control SHALL fill and say "Listening · tap to stop". Listening SHALL stop by itself after 60 minutes and SHALL be unavailable while not connected. The baby unit SHALL show "Parent is listening" only when someone wakes its screen.

#### Scenario: Forgotten open microphone

- **WHEN** the parent starts listening and forgets it
- **THEN** listening stops after 60 minutes

#### Scenario: One tap at 3 AM

- **WHEN** the parent taps Listen once while connected
- **THEN** the child's audio plays, the control reads "Listening · tap to stop", and a second tap stops it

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

### Requirement: Microphone health

The core SHALL report `mic_silent` when the baby unit has received only digital silence for 30 seconds while monitoring, and the parent SHALL show it.

#### Scenario: Microphone blocked by another app

- **WHEN** the baby phone delivers only digital silence for 30 seconds
- **THEN** the parent sees that the baby unit's microphone hears nothing

### Requirement: Silent baby unit

GuardedSleep SHALL never produce sound, vibration or haptics on the baby unit, with one exception: while a talk granted to a trusted parent runs, the baby unit SHALL play the talk chime and the parent's voice (`talk-back`). Outside a granted talk there SHALL be no audio playout, only silent minimum-importance notification channels, no alert sounds and no text-to-speech, and the baby unit SHALL never vibrate.

#### Scenario: Parent talks into the phone

- **WHEN** the parent phone's microphone picks up sound during listening without the talk button held
- **THEN** nothing is played on the baby unit

#### Scenario: Talk audio after the talk ended (failure)

- **WHEN** audio from the parent still arrives after the talk ended
- **THEN** the baby unit plays none of it

### Requirement: Baby phone Do Not Disturb

With a one-time Do Not Disturb access grant, the baby unit SHALL activate, while monitoring, an automatic rule that allows alarms only and suppresses visual interruptions; this SHALL be on by default once access is granted. Talk-back SHALL stay audible while the rule is active, and the rule SHALL still silence calls, messages and other apps. Stopping SHALL restore the user's own mode, and a rule left over after a crash SHALL be removed at the next start and the user told.

#### Scenario: App crashed with the rule active

- **WHEN** the app starts and finds its rule still active without monitoring
- **THEN** it removes the rule and tells the user that sounds are back on

#### Scenario: Talk while the rule is active

- **WHEN** the rule is active and a parent's talk is granted
- **THEN** the chime and the parent's voice play, and a message arriving meanwhile stays silent

### Requirement: Silence status on the parent

The baby unit SHALL report its ringer mode (vibrate counts as not silent), Do Not Disturb state and access, whether alarms are allowed, the time to the next alarm clock, `mic_silent`, battery and charging. The Rust core SHALL derive from that report the one silence value the parent shows and whether the baby is a web client; no platform SHALL recompute it. The parent SHALL show that value with a fix, always the alarm caveat, and the next alarm clock when reported.

#### Scenario: Baby phone on vibrate

- **WHEN** the baby phone reports ringer vibrate, Do Not Disturb off, access granted and the app's rule off
- **THEN** the core derives `may_buzz` and the parent shows the may-buzz state with the apply button

#### Scenario: Baby phone rings

- **WHEN** the baby phone reports ringer normal, Do Not Disturb off, access granted and the app's rule off
- **THEN** the core derives `may_ring` and the parent shows the may-ring state with the apply button

#### Scenario: Silent ringer without the rule

- **WHEN** the baby phone reports ringer silent, Do Not Disturb off and the app's rule off
- **THEN** the core derives `screen_may_light` and the parent shows the screen-may-light state with the apply button

#### Scenario: Own rule active

- **WHEN** the baby phone reports the app's rule active, whatever its ringer and Do Not Disturb
- **THEN** the core derives `silent` and the parent shows the quiet state without an apply button

#### Scenario: User's own Do Not Disturb

- **WHEN** the baby phone reports Do Not Disturb alarms-only or total, without the app's rule
- **THEN** the core derives `screen_may_light`, whatever the ringer

#### Scenario: No Do Not Disturb access

- **WHEN** the baby phone reports ringer normal or vibrate and no Do Not Disturb access, without the app's rule
- **THEN** the core derives `no_access`, and the parent shows the no-access state with the hint to turn the access on and no apply button, while ringer silent without access stays `screen_may_light`

#### Scenario: Web baby

- **WHEN** the baby is a browser and reports none of ringer, Do Not Disturb and Do Not Disturb access
- **THEN** the core derives `unknown` and marks the baby as a web client, the parent shows the web hint and no apply button, and a report with any of the three present is never a web client

#### Scenario: No status yet

- **WHEN** no device status has arrived from the baby unit
- **THEN** the core derives `unknown`, the baby is not marked as a web client, and the parent shows no apply button

#### Scenario: Caveat in every state

- **WHEN** the baby's silence value is `silent`, `screen_may_light`, `may_buzz`, `may_ring`, `no_access` or `unknown`
- **THEN** the silence sheet on Android and the silence block on the web parent show "Alarm clocks and emergency alerts on it can still ring."

#### Scenario: Next alarm shown

- **WHEN** the baby reports 90 minutes to the next alarm clock
- **THEN** the parent's silence sheet shows "Next alarm clock on it in 1 h 30 min", and for 15, 120, 1440 and 0 minutes the same sentence with "15 min", "2 h", "24 h" and "0 min", the time written by the platform's locale-aware duration formatter

#### Scenario: No next alarm

- **WHEN** the baby reports no next alarm clock
- **THEN** the parent shows no next-alarm line

### Requirement: Remote silence request

The parent SHALL be able to request silencing, but never to turn it off. The baby SHALL accept a request only on a verified attempt, at most every 10 seconds, and SHALL answer each request with its current state, at most once per core tick. The parent SHALL show a request as failed when quiet mode is not reported within the core's 11 second window. While quiet mode is on, the baby screen SHALL show one line saying so, naming the parent when it turned it on.

#### Scenario: Silence lost during the night

- **WHEN** the baby unit lost its silence rule and the parent requests silencing
- **THEN** the baby unit re-applies the rule in the same tick, the parent shows "Turning on Quiet mode…" and then, once the baby reports it, the silent state in that same tick, and the baby screen shows one line, "Quiet mode turned on by the parent device. Calls and messages stay silent until monitoring stops."

#### Scenario: Parent cannot turn quiet mode off

- **WHEN** quiet mode is on at the baby unit and the parent looks for a way to end it, or keeps requesting silencing
- **THEN** the parent offers no control that ends quiet mode, the only quiet message the parent sends is the request to silence, and quiet mode on the baby stays as the baby set it

#### Scenario: Quiet mode switched on at the baby phone itself

- **WHEN** the user turns the rule on at the baby phone while monitoring
- **THEN** the baby screen shows one line, "Quiet mode is on. Calls and messages on this device stay silent until you stop monitoring.", without mentioning the parent and without a second line about an everyday phone

#### Scenario: Requests exactly 10 s apart

- **WHEN** the parent requests silencing at t0, at t0 + 9 999 ms and at t0 + 10 000 ms on a verified attempt
- **THEN** the baby unit applies the rule at t0 and at t0 + 10 000 ms, and does not apply the request at t0 + 9 999 ms nor lets it move the 10 s timer

#### Scenario: Request that is not accepted still gets an answer

- **WHEN** quiet mode is on after the request at t0 and the parent requests again at t0 + 5 000 ms
- **THEN** the baby unit does not apply the second request, sends its current status with quiet mode on in the same tick, and the parent's second request ends as applied in that tick

#### Scenario: No Do Not Disturb access on the baby

- **WHEN** the baby unit has no Do Not Disturb access and the parent requests silencing at t0
- **THEN** the baby unit reports quiet mode off, the parent still shows "Turning on Quiet mode…" at t0 + 10 999 ms, and at t0 + 11 000 ms it shows "Couldn't turn on Quiet mode on the baby device." with the manual hint

#### Scenario: Request while the link is down

- **WHEN** the parent's network has been down for 30 s and the parent requests silencing
- **THEN** nothing is sent, and the parent shows the request as pending and as failed at exactly 11 000 ms, the core's window with no number of its own in Kotlin or TypeScript

#### Scenario: Request while quiet mode is already on

- **WHEN** quiet mode is on and a request arrives that the rate limit accepts
- **THEN** quiet mode stays on, the baby answers with its unchanged state, the parent ends as applied, and the baby screen keeps its line unchanged, without claiming that the parent turned quiet mode on

#### Scenario: Rate limit across a recovery

- **WHEN** a request is accepted at t0 on one attempt, the link recovers on a new attempt and another request arrives at t0 + 5 000 ms
- **THEN** the baby unit does not apply it and answers with its current state, because the rate limit belongs to the link and not to the attempt

#### Scenario: Request before the first platform status

- **WHEN** a verified parent requests silencing before the baby's platform has reported its first status
- **THEN** the baby unit sends no status answer, so the parent is not told that the baby is a web client, and the request fails at 11 000 ms like any unanswered one

#### Scenario: Two requests in one tick

- **WHEN** two requests reach the baby unit at the same core clock value, for instance after a recovery
- **THEN** the baby unit sends at most one status answer in that tick

#### Scenario: Failed request, answer, and a wait for the window

- **WHEN** the first request failed because the baby has no Do Not Disturb access, and the baby answers a later request (accepted or not) with quiet mode off
- **THEN** the parent keeps showing the request as pending until the 11 000 ms window ends, and does not show it as applied

### Requirement: Noise event notice on the baby

Each time the baby unit's core sends a noise event to the parent (not a connection probe), it SHALL also tell its own platform, with the same level. The notice means the event was handed to a trusted link, not that the parent displayed it.

#### Scenario: Loud with a trusted link gives a notice

- **WHEN** the noise gate turns loud at level 0.2 while the link to the parent is trusted
- **THEN** the core sends the noise event and emits a "noise event sent" notice with level 0.2 on the baby

#### Scenario: No trusted link gives no notice

- **WHEN** the noise gate turns loud while no link is trusted and turns quiet before a link becomes trusted
- **THEN** the core sends no noise event and emits no notice

#### Scenario: Link coming up during noise gives a notice

- **WHEN** the noise gate turned loud while no link was trusted and is still loud when the link becomes trusted
- **THEN** the core sends the noise event at that moment and emits the notice

#### Scenario: Probe gives no notice

- **WHEN** the core sends a connection-test noise message (probe)
- **THEN** it emits no notice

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

### Requirement: Noise detection paused during talk-back

The core SHALL NOT feed the baby unit's level into the noise gate from the start of a talk's chime until 2 seconds after its playback ended, so the baby unit's own speaker never raises a noise alert, a noise escalation or a `mic_silent` change. A noise event running at the start SHALL continue; no noise event SHALL start or end during the pause, and afterwards the gate SHALL start a fresh hold time.

#### Scenario: Parent talks in a quiet room

- **WHEN** a parent talks for 20 seconds at high volume in a quiet room
- **THEN** no noise alert reaches any parent, during or after the talk

#### Scenario: Baby starts crying during a talk (failure)

- **WHEN** the baby starts crying during a 30-second talk and keeps crying
- **THEN** a noise alert reaches the parents no later than the talk limit plus the 2-second tail plus the hold time after the cry started, and both parents saw that noise detection was paused

#### Scenario: Baby already crying

- **WHEN** a noise event is running and a parent starts talking
- **THEN** the noise event continues without a new alert, and audio to the parents keeps flowing as before

### Requirement: Paused levels do not reach the parent

During a talk's noise pause the baby unit SHALL send heartbeats without a level and mark the pause in its status, and the parent SHALL NOT let levels from the pause extend or restart a noise event.

#### Scenario: Talk does not keep a noise event alive (failure)

- **WHEN** a noise event is running, the baby falls quiet and a parent then talks loudly for 30 seconds
- **THEN** the levels during the talk neither extend the event nor restart its alert after a snooze ends

### Requirement: Noise pause is bounded and shown

The noise-detection pause of a talk SHALL never last longer than the talk limit plus the tail, all talk pauses together SHALL stay within the budget of `talk-back` "Talk budget", and every trusted parent SHALL see that noise detection is paused while it lasts.

#### Scenario: Other parent during a talk

- **WHEN** parent A talks and parent B is connected
- **THEN** B sees that noise detection is paused while A talks, and the note disappears after the tail

### Requirement: Audio directions and encryption

Audio from the baby unit SHALL flow only to the parent unit. Audio from the parent unit SHALL flow to the baby unit only while a talk granted by the baby unit runs (`talk-back`); otherwise the parent unit SHALL send no audio and keep its microphone closed. Both directions SHALL be encrypted by DTLS-SRTP.

#### Scenario: Audio direction during a talk

- **WHEN** a talk granted by the baby unit runs
- **THEN** the parent unit's audio flows to the baby unit, the baby unit's audio still flows only to the parent unit, and both directions are encrypted by DTLS-SRTP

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

### Requirement: Audio per parent link

With several parent links the baby unit SHALL open one microphone and SHALL enable audio separately for each link, in addition to "Audio only on demand". Audio SHALL reach a link only when that link is trusted and has a reason to send: noise from the shared noise gate (every trusted link), its own parent listening, or its own test alert. While a test alert's probe tone runs, every other link SHALL send no audio.

#### Scenario: Parent A listens

- **WHEN** parent A listens and the room is quiet
- **THEN** audio is sent on A's link only

#### Scenario: Unverified second attempt

- **WHEN** A's link sends audio and B's link has an attempt that has not passed its proof
- **THEN** no audio is sent on B's link

#### Scenario: Test during noise

- **WHEN** parent A runs a test alert while the room is loud
- **THEN** parent B's link sends no audio until the probe tone has ended

#### Scenario: Noise alert during another link's probe

- **WHEN** parent A runs a test alert while the room is loud
- **THEN** parent B still receives the `noise_alert` message at once and only its audio waits for the end of the probe tone

### Requirement: New attempts start with audio off

A new attempt on any parent link SHALL start with its audio track off, and the hub SHALL enable it only after the attempt is trusted and has a reason to send. The probe tone SHALL end 300 ms before other links may send audio again.

#### Scenario: Reconnect during noise

- **WHEN** parent B's link reconnects while the room is loud
- **THEN** no audio flows on B's new attempt until it is trusted, then it follows the noise gate

### Requirement: Raw microphone capture

The baby unit SHALL capture without echo cancellation, noise suppression and automatic gain on every platform, so the noise gate and the parent hear the room as it is. Android SHALL use the unprocessed microphone source where the device supports it, otherwise the plain microphone source.

#### Scenario: White-noise machine in the room

- **WHEN** a steady white-noise machine runs in the baby room
- **THEN** its sound is neither removed nor raised by the capture path, and the parent hears it while listening

### Requirement: Noisy stretch boundaries

A noisy stretch SHALL start at the first sample at or above the threshold and end when no sample has reached the threshold for 2 seconds.

#### Scenario: Stretch ends after silence

- **WHEN** no sample has reached the threshold for 2 seconds after a noisy stretch
- **THEN** the noisy stretch ends

#### Scenario: Stretch starts

- **WHEN** a sample at or above the threshold arrives while no noisy stretch runs
- **THEN** a noisy stretch starts at that sample

### Requirement: Noise gate turns loud

The noise gate SHALL turn loud on a sample at or above the threshold when the noisy stretch has lasted at least the hold time and the samples at or above the threshold cover at least half of the last hold time; for the coverage only the last hold time SHALL count, whatever came before.

#### Scenario: Gate turns loud after hold time and coverage

- **WHEN** the noisy stretch has lasted the hold time and samples at or above the threshold cover at least half of the last hold time
- **THEN** the gate turns loud on the next sample at or above the threshold

#### Scenario: Coverage counts only the last hold time

- **WHEN** a long earlier stretch had sparse samples above the threshold and the last hold time is fully covered
- **THEN** the gate turns loud, because only the last hold time counts

### Requirement: Noise gate turns quiet

The noise gate SHALL turn quiet when no sample has reached the threshold for 2 seconds.

#### Scenario: Quiet again

- **WHEN** no sample has reached the threshold for 2 seconds while the gate is loud
- **THEN** the gate turns quiet

### Requirement: Hold time restart and setting changes

A restart of the hold time (for example after a talk-back pause) SHALL clear the counted history. Changing the threshold or hold time SHALL NOT fire an alert by itself.

#### Scenario: Restart after a talk-back pause

- **WHEN** the hold time restarts after a talk-back pause
- **THEN** the counted history is cleared

#### Scenario: Threshold changed during a noisy stretch (failure guard)

- **WHEN** the user changes the threshold or the hold time
- **THEN** no alert fires by that change alone

### Requirement: Quiet-send self-check

After muting, the baby unit SHALL check that its audio sender stops sending packets. If packets keep flowing, the baby unit SHALL show once a notice with the measured extra data per night and that Chrome, Edge or the Android app send almost nothing while it is quiet, and the parent SHALL show the same in its connection details.

#### Scenario: Browser that keeps sending

- **WHEN** the sender's packet count still grows 10 s after muting
- **THEN** the baby unit shows the notice with the estimated megabytes per night

### Requirement: Audio resume check

After unmuting, the baby unit SHALL check that packets flow within 1 s. Otherwise the core SHALL retry the attach once and then tell the parent that no sound arrives from the baby device; noise events SHALL still reach the parent.

#### Scenario: Audio does not resume

- **WHEN** the sender's packet count does not grow within 1 s after unmuting, also after one retry
- **THEN** the parent shows that no sound arrives from the baby device, and noise events still reach it

### Requirement: Speech-grade audio profile

Both clients SHALL negotiate Opus mono with an audio bandwidth up to 8 kHz, in-band FEC on, DTX off, 60 ms packets and an average bitrate of 24 kbit/s. The profile SHALL be written into the session description by the core for every audio m-line, and the core SHALL change only the Opus parameters and packet time.

#### Scenario: Default profile

- **WHEN** the devices connect
- **THEN** the negotiated Opus parameters are mono, 16 kHz playback rate, FEC on, 60 ms packets and 24 kbit/s, and the DTLS fingerprint is unchanged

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
