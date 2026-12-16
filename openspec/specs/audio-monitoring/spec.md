# audio-monitoring Specification

## Purpose

Detect the child's noise on the baby unit, bring the child's audio to the parent only when needed and only in that direction, and never make a sound, vibration or light next to the child. Migrated from ADR-003 §1, ADR-018 §2–§3 and the audio, communication and UI feature docs, as built in the core and on Android.

## Requirements

### Requirement: Local noise detection

While monitoring, the baby unit SHALL capture audio continuously and analyse it on the device. Each level sample SHALL count for the time since the previous sample, at most 1 second. For the loud-time rule only, a loud sample that follows a quiet one SHALL count at most 100 ms, so a lone loud sample after a gap in the samples never counts as a second of loud time.

#### Scenario: Door slams

- **WHEN** a single loud sound lasts shorter than the hold time
- **THEN** no noise event is sent

#### Scenario: Lone knock after a gap in the samples

- **WHEN** samples stop for 1.8 seconds and then one loud sample arrives
- **THEN** the loud time grows by at most 100 ms

#### Scenario: Throttled tab, alternating loud samples

- **WHEN** samples arrive twice per second and every second one is loud
- **THEN** the gate turns loud no later than 5 seconds after the first loud sample

#### Scenario: Baby cries

- **WHEN** the level stays above the threshold for the hold time
- **THEN** the baby unit sends a noise event with its level to the parent

#### Scenario: Talking with natural pauses

- **WHEN** people talk near the baby unit with pauses of up to half a second between words, the level is above the threshold for 5.2 seconds within 6 seconds, and the hold time is 5 seconds
- **THEN** the gate turns loud when the loud time reaches 5 seconds and the baby unit sends a noise event

#### Scenario: Crying after a long noisy background (failure guard)

- **WHEN** a TV kept the level above the threshold for 2 seconds in every 30 seconds during the last minute and then the child cries continuously
- **THEN** the gate turns loud no later than one hold time plus one sample after the crying started

#### Scenario: Sparse samples

- **WHEN** level samples arrive only once per second (a throttled browser tab) and the child cries continuously
- **THEN** the gate still turns loud after the hold time

#### Scenario: Continuous sound shorter than the hold time

- **WHEN** a continuous sound lasts 4 seconds and the hold time is 5 seconds
- **THEN** no noise event is sent

#### Scenario: Occasional knocks

- **WHEN** short knocks above the threshold add up to less than the hold time in every window of the window setting
- **THEN** no noise event is sent
- **WHEN** a sample at or above the threshold arrives while no noisy stretch runs
- **THEN** a noisy stretch starts at that sample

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

#### Scenario: Slider end converted for the wire

- **WHEN** a parent slider at −55 dBFS is converted to the linear threshold of the message
- **THEN** the value is not below 0.0015 and the baby unit accepts it

#### Scenario: Baby default reaches parents without their own setting

- **WHEN** the user moves the baby slider while parent A has set its own values and parent B has not
- **THEN** B's gate follows the new default and A's gate is unchanged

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

The noise gate SHALL turn loud on a sample at or above the threshold when the noisy stretch has lasted the hold time and the samples cover at least half of the last hold time, or when the loud time within the last W seconds is at least the hold time. Loud time from before the last quiet or talk-back restart SHALL NOT count.

#### Scenario: Gate turns loud after hold time and coverage

- **WHEN** the noisy stretch has lasted the hold time and samples at or above the threshold cover at least half of the last hold time
- **THEN** the gate turns loud on the next sample at or above the threshold

#### Scenario: Coverage counts only the last hold time

- **WHEN** a long earlier stretch had sparse samples above the threshold and the last hold time is fully covered
- **THEN** the gate turns loud, because only the last hold time counts

#### Scenario: Old loud time leaves the window

- **WHEN** the hold time is 5 seconds, the window is 30 seconds, and a cry of 3 seconds at 0 s is followed by another cry of 3 seconds at 31 s
- **THEN** the gate stays quiet, because the first cry has left the window
- **WHEN** the second cry comes at 25 s instead
- **THEN** the gate turns loud at 26.9 s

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

The baby unit SHALL let the user set the audio tail to 2, 5, 10, 15, 30 or 60 seconds (default 15) next to the threshold and the hold time. The settings SHALL NOT forbid any value inside the ranges the core accepts; a risky value SHALL show a warning hint instead. Choosing a hold time of 1 second SHALL show the hint "more alerts". The parent unit SHALL NOT show or change the tail, and no message SHALL carry it.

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

### Requirement: Alert settings per parent

Each parent link on the baby unit SHALL have its own noise gate (threshold and hold time), evaluated on the same microphone levels. A parent SHALL get `noise_alert` and audio only from its own gate; one parent's gate SHALL NOT open another parent's alert or audio. A newly paired parent SHALL start with the baby unit's default.

#### Scenario: Sensitive parent does not wake the calm one

- **WHEN** a sound is above parent A's threshold (−45 dBFS) and below parent B's (−30 dBFS)
- **THEN** A gets an alert and audio and B gets neither

#### Scenario: Both gates open

- **WHEN** a sound is above both thresholds
- **THEN** each parent gets its alert at the time its own gate opens and audio from its own gate

#### Scenario: Different hold times

- **WHEN** A has hold 3 s and B has 10 s and a steady sound starts
- **THEN** A's alert comes 3 s into the sound and B's 10 s into it

#### Scenario: Newly paired parent gets the default

- **WHEN** a third pairing replaces a forgotten one
- **THEN** it starts with the baby's default values

#### Scenario: Web baby has one parent

- **WHEN** the baby is the web client
- **THEN** its single parent link has its own values and the same behaviour applies

### Requirement: Audio of a link follows its own gate

The hold time SHALL set only when a link's alert comes (how long a sound must last). The audio to a link SHALL end at the last loud sample of its own gate plus the longer of the 2 second release and that link's own audio tail (cap and rules of `noise-hold-and-audio-tail`, per link: 3 minutes after the gate turned quiet, a loud gate never cut). The tail SHALL use the link's own gate loudness.

#### Scenario: Audio end does not depend on the hold time

- **WHEN** A has hold 3 s and B hold 10 s, both tails are 2 s and the sound stops
- **THEN** each parent's audio ends 2 s after the last loud sample

#### Scenario: Fading sound ends the higher gate first

- **WHEN** a sound fades from above B's higher threshold to between the two thresholds
- **THEN** B's audio ends at its last loud sample plus its tail, while A's goes on while A's gate stays loud

#### Scenario: Tails are per link

- **WHEN** A has tail 60 s and B has tail 5 s and the sound stops
- **THEN** A's audio ends 60 s and B's 5 s after the last loud sample

#### Scenario: The cap is per link

- **WHEN** A's gate has been quiet for 3 minutes while B's gate is loud
- **THEN** A's tail ends and B's audio is not cut

### Requirement: Event numbers per link, correlated by the claim

Each link's gate SHALL give that link a new event number for every loud episode. Parents SHALL be correlated only through the claim: an acknowledgement ends the other links' open alerts and is kept by the hub for 180 seconds while the claimed sound goes on, and replayed to a link whose gate opens meanwhile. It SHALL NOT apply to the claimer's own later episodes, and its result SHALL say whether another parent was alerted.

#### Scenario: Acknowledging ends the other's open alert

- **WHEN** both gates opened for the same sound and parent A acknowledges
- **THEN** B's open alert ends and A is told the other parent was alerted

#### Scenario: Event numbers are per link

- **WHEN** A's gate opens and B's opens 4 s later in the same sound
- **THEN** each alert carries its own link's event number

#### Scenario: A gate opens after the acknowledgement

- **WHEN** A acknowledged and B's gate opens for the same continuing sound within 180 seconds
- **THEN** B's alert is followed in the same step by the claim, so it arrives marked acknowledged elsewhere ("wird schon versorgt") and does not ring

#### Scenario: Claim ended before the gate opens

- **WHEN** B's gate opens more than 180 seconds after A's acknowledgement
- **THEN** B is not told and its alert rings

#### Scenario: A reopens after its own quiet

- **WHEN** A claimed, A's gate was quiet for 3 s while B stayed loud, and A's gate opens again
- **THEN** A gets a new alert that its earlier claim does not silence

#### Scenario: A new sound after silence rings

- **WHEN** every gate turned quiet after the claim and a gate opens again within 180 seconds
- **THEN** that is a new sound, the claim does not apply and the alert rings

#### Scenario: Only one parent's gate opened

- **WHEN** A acknowledges an event that only A's gate opened
- **THEN** A is told that nobody else was alerted, B sees nothing, and a gate of B that opens later in the same sound is silenced by the stored claim

#### Scenario: Missed-events log per link

- **WHEN** a released parent B returns after A's gate raised events that B's own gate never opened
- **THEN** B is told only of events its own gate raised, each with its own time and level, and its gate kept running while it was released or offline

### Requirement: Remote sensitivity change

While monitoring, a parent on a verified, pinned link SHALL be able to set its own link's threshold, hold time or both on the baby unit. The baby unit SHALL accept the values its own Settings accept (threshold 0.0015 to 1.0, hold 1 to 15 seconds) through the same gate input, and the change SHALL affect only that parent's link. A risky value SHALL warn and SHALL NOT be prohibited. Talk-back settings SHALL stay baby-only.

#### Scenario: Parent makes its own gate less sensitive

- **WHEN** the parent's gate is −40 dBFS and 5 s and it sets −30 dBFS and 10 s
- **THEN** the baby applies both to that link and its status shows 0.0316 and 10 000 ms

#### Scenario: Parent makes its own gate more sensitive

- **WHEN** the parent sets −50 dBFS while its gate has −40 dBFS
- **THEN** the baby applies it and the parent shows the new threshold line

#### Scenario: Least sensitive value is allowed with a warning

- **WHEN** the parent sets −15 dBFS
- **THEN** the baby applies it, the parent shows "The baby device may not hear quiet crying" and apply was never disabled

#### Scenario: Only the threshold is sent

- **WHEN** the parent changes only the threshold
- **THEN** its hold time stays as it was

#### Scenario: The other parent is unchanged

- **WHEN** parent A changes its values
- **THEN** parent B's gate, status and screen values do not change

#### Scenario: Empty request is rejected

- **WHEN** a request carries neither a threshold nor a hold time
- **THEN** the baby unit drops it and changes nothing

#### Scenario: Threshold boundaries

- **WHEN** the parent sends threshold 0.0015, 1.0, 0.0014 and 1.0001
- **THEN** the baby unit applies the first two and rejects the last two

#### Scenario: Hold boundaries

- **WHEN** the parent sends hold 999, 1 000, 15 000 and 15 001 ms
- **THEN** the baby unit applies 1 000 and 15 000 ms and rejects the other two

#### Scenario: One field out of range rejects the whole request

- **WHEN** the parent sends a valid threshold with hold 20 000 ms
- **THEN** the baby unit applies neither value

#### Scenario: Value that is not a finite number

- **WHEN** the threshold or the hold is NaN, infinite, a string or null
- **THEN** the message does not parse, the baby unit drops it silently and the link stays up

#### Scenario: Oversized message

- **WHEN** a frame larger than the message bound arrives
- **THEN** the baby unit drops it before parsing

#### Scenario: Web baby takes the same change

- **WHEN** a parent changes the values of a web baby
- **THEN** the web baby applies them to that link's running gate

#### Scenario: Talk-back settings stay baby-only (attack)

- **WHEN** a trusted parent sends the change or any other message
- **THEN** talk-back on/off, volume, chime, budget and lease stay as set on the baby, a talk in progress is not extended or shortened, and no other baby setting changes

### Requirement: Remote change confirmation

The baby unit SHALL answer every accepted request with that link's status, also for unchanged values. The parent SHALL show a request as pending until a status with every requested value (compared as sent) arrives, and as failed after the core's 11 second window; it SHALL never resend or queue it. A status without a hold time is unknown. A newer request replaces a pending one.

#### Scenario: Confirmed by the status

- **WHEN** the parent sends and the baby's matching status arrives 300 ms later
- **THEN** the parent shows "Sensitivity set" and no pending state is left

#### Scenario: Same values are confirmed

- **WHEN** the parent sends the values its link already has
- **THEN** the baby answers with its status and the parent shows "Sensitivity set"

#### Scenario: Not confirmed (failure)

- **WHEN** no matching status arrives within 11 000 ms
- **THEN** the parent shows "Could not change the sensitivity. Try again." with the last reported values and does not resend

#### Scenario: Link drops during a change (failure)

- **WHEN** the link drops 2 seconds after the request
- **THEN** the parent shows the connection alerts as for any outage, shows the change as failed after 11 seconds, never resends it and shows the real values from the next status

#### Scenario: Status lost after a successful change

- **WHEN** the baby applied the request, its status was lost, and the next status carries the values
- **THEN** the parent shows the change as applied

#### Scenario: A newer request replaces a pending one

- **WHEN** the parent sends a second request while the first is pending
- **THEN** only the second is pending

#### Scenario: Older baby unit without a hold time

- **WHEN** the baby's status has no hold time and the request carries one
- **THEN** the parent shows the change as failed after 11 seconds and offers no retry loop

#### Scenario: Slider value round trip

- **WHEN** the parent sends the threshold of a slider position and the baby reports it
- **THEN** the compared values are equal and the parent shows "Sensitivity set"

### Requirement: Parents see each other's setting

Each parent's status SHALL show the other connected parent's gate read-only, as a core-derived relation to its own (`more sensitive`, `same`, `less sensitive`, no values), next to that parent's existing label. The parent screen SHALL state that this device alerts by its own setting and other parents by theirs, so quiet crying may reach only one of them.

#### Scenario: Other parent is less sensitive

- **WHEN** Dad's gate is calmer than Mum's
- **THEN** Mum's screen shows "Dad: less sensitive" and Dad's shows "Mum: more sensitive"

#### Scenario: Own-setting statement

- **WHEN** a parent opens the Sensitivity control with two parents connected
- **THEN** it states that this device alerts at its own setting and the other parent may not hear the same sounds

#### Scenario: Single parent shows no relation

- **WHEN** only one parent is connected
- **THEN** no relation line shows

#### Scenario: Older parent app

- **WHEN** a parent app does not know the new status fields
- **THEN** it ignores them and shows no error

### Requirement: Baby default and reset

The baby unit SHALL keep each pairing's last values across restarts, delete them when the parent is forgotten, and offer "Reset all parents", which clears every parent's own values so all links follow the baby's default. The baby SHALL show, per parent, one line "Changed from the parent device: {old} → {new}" without sound or dialog, until the user touches the baby's controls.

#### Scenario: Line after a parent's change

- **WHEN** parent 1 sets −30 dBFS and 10 s over −40 dBFS and 5 s
- **THEN** the baby shows the line for parent 1 and its own slider is unchanged

#### Scenario: Values survive a restart

- **WHEN** the Android baby app restarts after parent 1 changed its values
- **THEN** parent 1's link starts with those values and its "Own setting" chip is shown, without a "Changed from" line

#### Scenario: Touching the controls ends the lines

- **WHEN** the user moves the threshold slider on the baby unit
- **THEN** the "Changed from" lines are gone, and the "Own setting" chips stay

#### Scenario: Reset all parents

- **WHEN** the user taps "Reset all parents"
- **THEN** every link follows the baby default and each parent's status shows it

#### Scenario: Store write lost

- **WHEN** the app dies between the core's apply and the store write
- **THEN** the next start reads the stored values and the status shows the values in use

#### Scenario: Web baby keeps nothing after closing

- **WHEN** a web baby took a remote change and the page is closed
- **THEN** nothing of it is stored, also not in the remembered browser record

#### Scenario: A hold value without a choice

- **WHEN** a link holds a value that none of the baby's choices equals
- **THEN** the baby shows the nearest choice and keeps the exact value

#### Scenario: Forgetting a parent deletes its values

- **WHEN** the user forgets a parent on the Android baby
- **THEN** that pairing's stored values are deleted and a later pairing in the slot starts with the default

### Requirement: Baby shows which parents deviate

Until "Reset all parents" or the parent returning to the default, the baby unit SHALL show for each parent with its own values a persistent chip "Own setting" (and the risky chip when the values are risky), and SHALL label its slider "Default for new and unchanged parents". The chips SHALL NOT end when the user touches the baby's controls. Their copy SHALL be tagged `critical`.

#### Scenario: Own setting chip stays after a touch

- **WHEN** parent 1 set −20 dBFS and the user then moves the baby slider
- **THEN** parent 1's "Own setting" and risky chips are still shown and the slider shows it is the default

#### Scenario: Chip ends with the reset

- **WHEN** the user taps "Reset all parents"
- **THEN** no "Own setting" chip is shown

### Requirement: A remote change is not an alert

A remote change SHALL NOT fire an alert, acknowledge one or clear the counted history.

#### Scenario: Change in a quiet room fires no alert (failure guard)

- **WHEN** the room is quiet and the parent lowers its threshold from −40 to −55 dBFS
- **THEN** no alert fires from the change alone

#### Scenario: Change during an active alert

- **WHEN** an alert is open for this parent and it raises its threshold above the current level
- **THEN** its gate turns quiet by its normal release, the alert follows its normal lifecycle and nothing is acknowledged

#### Scenario: Longer hold during a loud gate

- **WHEN** the hold changes from 5 to 15 seconds while this parent's gate is loud
- **THEN** it stays loud until its normal release and the history is not cleared

#### Scenario: Change during Listen

- **WHEN** the parent changes the sensitivity while listening
- **THEN** the audio keeps flowing

#### Scenario: Change during a talk

- **WHEN** the parent changes the sensitivity while a talk pauses noise detection
- **THEN** the pause is unchanged and the new values apply when detection resumes

### Requirement: Sensitivity control on the parent

The parent monitoring screen SHALL offer a "Sensitivity" button next to the level meter, labelled as for this device, opening a control for the threshold and hold time that sends once on release. A threshold above −30 dBFS or a hold above 10 seconds SHALL show a warning chip, as long as this link's status is risky, in safety colours (`SafetyColors`, `--safety-*`). If the baby has not pinned this parent, the button SHALL say why it is unavailable.

#### Scenario: Hold warning

- **WHEN** the parent chooses a hold above 10 seconds
- **THEN** the chip "Alerts will come late" shows in safety colours and apply stays enabled

#### Scenario: The chip stays while the value is risky

- **WHEN** this parent's status is risky, also after the parent app restarted
- **THEN** the warning chip is shown on the monitoring screen whenever the Sensitivity control is closed

#### Scenario: No warning at the sensitive end

- **WHEN** the parent chooses −55 dBFS
- **THEN** no warning shows

#### Scenario: Warning colours do not follow night mode

- **WHEN** night mode is on and a risky value is chosen
- **THEN** the chip keeps its safety colours

#### Scenario: Legacy unpinned parent

- **WHEN** the baby has not pinned this parent device
- **THEN** the button is disabled with "Reconnect once with this baby device to change its sensitivity" and no request is sent

#### Scenario: Web parent on an Android baby

- **WHEN** a web parent paired in its pin window connects to an Android baby
- **THEN** the same control works and the baby applies the change to that link

### Requirement: One-step undo of a remote change

After its change is applied, the parent core SHALL keep this parent's previous values and offer "Undo" while its status equals the values it set, for at most 10 minutes. Undo SHALL be an ordinary request whose precondition the core checks. It SHALL NOT be stored, and it SHALL end with the link, the screen, "Reset all parents" or any differing status.

#### Scenario: Undo after a change

- **WHEN** the parent changes −40 dBFS / 5 s to −30 dBFS / 10 s and taps "Undo"
- **THEN** the parent sends −40 dBFS / 5 s, the baby applies it and "Undo" disappears

#### Scenario: Undo after the baby was reset

- **WHEN** the baby user taps "Reset all parents" after the change
- **THEN** the parent's "Undo" disappears

#### Scenario: Undo is one step

- **WHEN** the parent changes from A to B and then to C
- **THEN** "Undo" returns to B, not to A

#### Scenario: Undo expires

- **WHEN** 10 minutes pass after the change
- **THEN** "Undo" is gone

#### Scenario: Undo does not survive leaving

- **WHEN** the parent leaves the monitoring screen or the link drops
- **THEN** "Undo" is gone

### Requirement: Intermittent sound adds up

The loud time SHALL add up over pauses: pauses of any length inside the window SHALL NOT reset the count. The existing rule SHALL keep counting coverage over the last hold time only, never over the window. Changing the window, the hold time or the threshold SHALL NOT fire an alert by itself.

#### Scenario: Short cries with pauses add up

- **WHEN** the hold time is 5 seconds, the window is 30 seconds and the child cries 2 seconds on and 3 seconds off from 0 s (cries at 0 to 2, 5 to 7 and 10 to 12 seconds)
- **THEN** the gate turns loud at 10.9 s and the parent receives one noise event

#### Scenario: Window of twice the hold time keeps the old coverage

- **WHEN** the hold time is 5 seconds, the window is 10 seconds and the child cries 2 seconds on and 3 seconds off for 60 seconds
- **THEN** the gate stays quiet, because a window of 10 seconds never holds more than 4 seconds of loud time and the pauses of 3 seconds end every stretch

#### Scenario: Sparse cries never add up (failure guard)

- **WHEN** the hold time is 5 seconds, the window is 30 seconds and the child cries 2 seconds every 20 seconds for 5 minutes
- **THEN** the gate stays quiet and no noise event is sent

#### Scenario: Continuous cry opens at the hold time

- **WHEN** the hold time is 5 seconds and a continuous cry starts at 0 s
- **THEN** the gate turns loud at 4.9 s, when the loud time reaches 5.0 seconds (100 ms earlier than the former rule, which opened at 5.0 s)

#### Scenario: Background loud for a quarter of the time alerts

- **WHEN** the hold time is 5 seconds, the window is 20 seconds (the default) and a fan keeps the level above the threshold for 1 second in every 4 seconds from 0 s
- **THEN** the gate turns loud at 16.9 s, when the loud time reaches 5 seconds, and setting the window to 10 seconds stops these alerts

#### Scenario: Dense sound opens as today (union)

- **WHEN** the hold time is 5 seconds, the window is 30 seconds and the child cries 2 seconds on and 1.5 seconds off from 0 s
- **THEN** the gate turns loud at 5.0 s, because the existing rule opens first and the window rule alone would open at 7.9 s

#### Scenario: Old rule coverage stays within the last hold time

- **WHEN** the hold time is 5 seconds, the window is 30 seconds and the level is above the threshold for 0.5 seconds in every 2.0 seconds from 0 s (a pause of 1.6 s never expires the stretch)
- **THEN** the gate turns loud at 18.4 s, when the loud time reaches 5.0 seconds, and not at 8.4 s, where the whole window holds 2.5 seconds but the last hold time holds only 1.5 seconds

#### Scenario: Changing the window fires no alert (failure guard)

- **WHEN** the window changes from 30 seconds to 10 seconds, or the hold time from 5 seconds to 1 second, while the room is quiet
- **THEN** no noise event starts from the change alone

### Requirement: The count restarts only when the gate turns quiet

The gate SHALL turn quiet as before, 2 seconds after the last sample at or above the threshold, and the audio tail, the loud flag in the heartbeat and the claim span SHALL end at the same moments as before. The count SHALL restart when the gate turns quiet and after a talk-back restart, and SHALL NOT restart when the noisy stretch expires without the gate being loud.

#### Scenario: Loud time is not counted again after the gate turns quiet

- **WHEN** a cry from 0 to 6 s opened the gate (last loud sample at 5.9 s, event window until 125.9 s), the gate turned quiet at 7.9 s, and a cry of 2 seconds follows at 130 s
- **THEN** the gate stays quiet, because the loud time of the first cry was dropped when the gate turned quiet and the sound is after the event window

#### Scenario: Stretch expiry keeps the loud time

- **WHEN** the hold time is 5 seconds, the window is 30 seconds and the child cries 2 seconds on and 3 seconds off from 0 s, so that the noisy stretch expires in every pause
- **THEN** the loud time is not cleared by the expiry and the gate turns loud at 10.9 s

#### Scenario: Gate still turns quiet after 2 seconds

- **WHEN** the gate is loud and no sample reaches the threshold for 2 seconds
- **THEN** the gate turns quiet at that sample, whatever the window

### Requirement: Window setting

The window W SHALL be a gate value next to the threshold and the hold time, per link like the hold time, from 2 seconds to 60 seconds, default 20 seconds, and SHALL be at least twice the hold time. An invalid pair SHALL be rejected as a whole. A stored setting from before this change without a window SHALL use 20 seconds.

#### Scenario: Fresh baby unit

- **WHEN** a baby unit is paired and nobody changed the setting
- **THEN** the window is 20 seconds

#### Scenario: Window of twice the hold time is accepted

- **WHEN** a window of 10 000 ms is set with a hold time of 5 000 ms, or a window of 30 000 ms with a hold time of 15 000 ms
- **THEN** both are accepted

#### Scenario: Window below twice the hold time is rejected

- **WHEN** a window of 9 000 ms is set with a hold time of 5 000 ms, or a window of 29 000 ms with a hold time of 15 000 ms
- **THEN** the whole message is rejected and nothing changes

#### Scenario: Window range

- **WHEN** a window of 60 000 ms is set
- **THEN** it is accepted
- **WHEN** a window of 60 001 ms is set
- **THEN** it is rejected

#### Scenario: Two parents with different windows

- **WHEN** parent A has a window of 30 seconds, parent B 10 seconds, both have the hold time of 5 seconds, and the child cries 2 seconds on and 3 seconds off
- **THEN** A's gate turns loud at 10.9 s and B's gate never turns loud

#### Scenario: Setting stored before this change

- **WHEN** a baby unit starts with a stored setting that has no window
- **THEN** the window is 20 seconds and it is written with the next change

#### Scenario: Window beyond the sample buffer

- **WHEN** the window is 60 seconds and samples arrive every 100 ms, or every 50 ms
- **THEN** the loud time of the whole 60 seconds is counted

### Requirement: Window checks and hold changes

The core SHALL check the range (and the pair rule when a message carries both values) in the one function that checks the other gate values, and the rule against the stored hold time in one resolver, both shared by the local and the remote change. A hold-only change SHALL raise a too small stored window to twice the hold time; the core SHALL NOT lower it.

#### Scenario: Hold time raised above half the window

- **WHEN** the stored window is 20 seconds and the hold time alone is changed to 15 seconds
- **THEN** the stored window becomes 30 seconds and the status shows 30 seconds

#### Scenario: Window below twice the stored hold time is rejected

- **WHEN** the stored hold time is 5 000 ms and a request carries only a window of 9 000 ms
- **THEN** the whole message is rejected and nothing changes

### Requirement: Re-report after an alert

While a link's event window is open, its gate SHALL turn loud again when the loud time since the gate turned quiet reaches 1 second instead of the hold time, at most once per 30 seconds per link (reported at exactly 30.0 seconds). The event window SHALL run 120 seconds from the last loud sample of a full alarm; a re-report SHALL NOT extend it. Only the baby SHALL decide what is a re-report.

#### Scenario: Short sound after an alert is re-reported

- **WHEN** a cry from 0 to 8 s opened the gate at 4.9 s with event E1, the gate turned quiet at 9.9 s, and a sound of 1.2 seconds starts at 50 s
- **THEN** the gate turns loud at 50.9 s and the parent receives a `noise_alert` for event E1 with the re-report marker

#### Scenario: First re-report after the alert is not delayed

- **WHEN** a cry from 0 to 8 s opened the gate at 4.9 s, the gate turned quiet at 9.9 s, and a sound of 1.2 seconds starts at 12 s
- **THEN** the gate turns loud at 12.9 s with the re-report marker, because no earlier re-report limits it

#### Scenario: Event window boundary

- **WHEN** the last loud sample of the full alarm was at 7.9 s and a sound whose loud time reaches 1 second at 127.8 s
- **THEN** it is a re-report of the same event
- **WHEN** the loud time of a sound reaches 1 second only at 127.9 s or later
- **THEN** it is not a re-report and reports nothing unless it lasts the hold time, when it opens a new event with a new event number

#### Scenario: Re-report does not extend the event window

- **WHEN** the event window of a full alarm with its last loud sample at 7.9 s is open, a re-report happens at 120.0 s, and its sound lasts until 121.1 s
- **THEN** the event window still ends at 127.9 s, and a sound whose loud time reaches 1 second at 130 s is not a re-report

#### Scenario: Cough inside the event window (failure guard)

- **WHEN** a single sound of 0.8 seconds comes inside the event window
- **THEN** the gate stays quiet and nothing is sent

#### Scenario: No alert before (failure guard)

- **WHEN** no alert happened and a sound of 1 second comes
- **THEN** the gate stays quiet, because the hold time applies

#### Scenario: Loud time of the first cry does not count

- **WHEN** an alert happened and 0.9 seconds of loud time follow after the gate turned quiet
- **THEN** nothing is reported
- **WHEN** the loud time reaches 1.0 second
- **THEN** the sound is re-reported

#### Scenario: Re-report at most once per 30 seconds

- **WHEN** the window is 30 seconds, a re-report happened at 50.9 s, the gate turned quiet at 53.1 s, and a sound of 2 seconds comes at 60.0 s
- **THEN** it is not reported and the gate stays quiet, and its loud time stays in the window
- **WHEN** a knock of 0.1 seconds comes at 80.8 s (29.9 seconds after the re-report)
- **THEN** nothing is reported
- **WHEN** the knock comes at 80.9 s instead (30.0 seconds after the re-report)
- **THEN** it opens the gate and sends a second re-report for the same event

#### Scenario: Crying all night gives at most four re-reports per event window (failure guard)

- **WHEN** a sound of 1.2 seconds comes every 20 seconds for 2 minutes inside an event window of 120 seconds
- **THEN** the parent receives at most one re-report per 30 seconds, so at most 4 in the event window

### Requirement: A re-report continues the event

A re-report SHALL carry the event number of the link's latest full alarm, start no new missed-events entry on a trusted link and send a `noise_alert` with the re-report marker. A re-report on a link that is not trusted SHALL count as a missed sound in the missed-events report (count, maximum level, offset).

#### Scenario: Re-report keeps the claim calm

- **WHEN** parent A acknowledged an event at 8 s, parent B was silenced by A's claim, and a short sound returns at 50.9 s so that both gates re-report
- **THEN** A receives its re-report with its own event number and B receives no tone and no vibration

#### Scenario: Re-report during an outage is a missed sound

- **WHEN** the link to the parent is down at 50.9 s and the gate re-reports there
- **THEN** the missed-events report counts the sound (count, maximum level, offset) and the parent sees it after the recovery
- **WHEN** the link comes up while the gate is loud from that re-report
- **THEN** the baby sends a normal noise event, and a missed-events report first

### Requirement: A sustained sound after an alert is a full alarm

The loud time and the noisy stretch SHALL keep counting through the re-report. The baby SHALL send a normal `noise_alert` without the marker, a full alarm that rings every parent (also one silenced by another parent's claim), when either the old rule holds (stretch lasted the hold, loud samples cover half of the last hold) or the loud time since the gate turned quiet reaches the hold, whichever comes first. The 30-second limit SHALL NOT hold it back.

#### Scenario: Sustained cry after an alert gives a re-report and then a full alarm

- **WHEN** the hold time is 5 seconds, a cry from 0 to 8 s opened the gate at 4.9 s, the gate turned quiet at 9.9 s, and a cry of 6 seconds starts at 50 s
- **THEN** the parent receives a `noise_alert` with the re-report marker at 50.9 s, and a normal `noise_alert` without the marker at 54.9 s, when the loud time since the gate turned quiet reaches 5.0 seconds
- **WHEN** the cry lasts only 4.5 seconds
- **THEN** only the re-report at 50.9 s is sent

#### Scenario: Dense sound after an alert upgrades as today

- **WHEN** the hold time is 5 seconds, the window is 30 seconds, an alert happened, the gate has turned quiet, and a sound of 2 seconds on and 1.5 seconds off starts at t0 (loud samples t0+0.0 to t0+1.9, t0+3.5 to t0+5.4)
- **THEN** the parent receives the re-report at t0+0.9 s, and a normal `noise_alert` without the marker at t0+5.0 s, where the old rule holds (the stretch lasted the hold and loud samples cover at least half of the last hold), the same offset as in "Dense sound opens as today (union)"
- **THEN** the loud time alone would reach the hold only at t0+7.9 s, so the upgrade does not wait for it

#### Scenario: Sustained cry after an alert rings the silenced parent

- **WHEN** parent A acknowledged the first event at 8 s, parent B was silenced by A's claim, and a cry of 6 seconds starts at 50 s
- **THEN** the re-report at 50.9 s gives B no tone and no vibration, and the full alarm at 54.9 s rings B, while A, whose event is still running under the parent's 120-second rule, gets a continuation as today

#### Scenario: A cry of minutes inside the event window always reaches a full alarm (failure guard)

- **WHEN** an alert with its last loud sample at 7.9 s was followed by a re-report at 50.9 s, the gate turned quiet at 53.1 s, and a continuous cry of 3 minutes starts at 60 s, where the 30-second limit still holds back a re-report
- **THEN** the limit does not hold it back and a full alarm is sent at 64.9 s, when the loud time since the gate turned quiet reaches 5.0 seconds
