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

- **WHEN** the parent has paused noise alerts for 10 minutes, the room turns loud on a trusted link, and the pause is still active (under 2 minutes since the last loud report, inside the 10 minutes, the connection never down)
- **THEN** the parent receives the noise event and starts no alert channel for it (no display alert, vibration or sound)

#### Scenario: Loud room on a trusted link

- **WHEN** the room stays at level 0.5 for 60 s on a trusted link
- **THEN** the parent receives exactly one noise event, from the quiet-to-loud change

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
