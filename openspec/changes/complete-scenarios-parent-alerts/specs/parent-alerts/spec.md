## MODIFIED Requirements

### Requirement: Noise event lifecycle

While a noise event is not stopped, the parent SHALL repeat the noise vibration every 4 seconds. Noise while the event runs SHALL continue it (audio resumes unless stopped, one short vibration, no new full-screen alert); noise after the event ended SHALL start a new event with a full alert, sound and the repeating vibration. "Stop sound" SHALL end audio and vibration for the current event, while the visual alert state stays until the level has been quiet for 2 minutes.

#### Scenario: Baby fusses again after a minute

- **WHEN** the baby is quiet for 1 minute after an event and then cries again
- **THEN** the same event continues with audio and one short vibration, without a new full-screen alert

#### Scenario: A loud heartbeat extends the event

- **WHEN** the last loud report was at t = 0, the baby's heartbeat reports loud at t = 100 s, and noise is reported at t = 200 s
- **THEN** the event is still the same event (100 s since the last loud heartbeat) and continues with one short vibration and no full-screen alert

#### Scenario: Noise just before the event ends

- **WHEN** the last loud report was at t = 0 and the next noise is reported at t = 119 999 ms
- **THEN** the event continues with audio (unless stopped), exactly one short vibration and no full-screen alert

### Requirement: Alert output and gain

The parent SHALL choose the alert output: "System default" (follows system routing, e.g. headphones) or "Speaker only". Alert audio SHALL use the system alarm volume as its base level, and an alert playback gain of 0 to 200 % (default 100 %) SHALL scale the alert audio after decoding on top of that base; a value outside the range SHALL be limited to it.

#### Scenario: Headphones connected with "Speaker only"

- **WHEN** headphones are connected and the output is "Speaker only"
- **THEN** alert audio plays on the phone speaker

#### Scenario: Gain zero

- **WHEN** the gain is 0 % and a noise event arrives in the style "Sound"
- **THEN** the alert audio plays at factor 0.0 and is not audible, while vibration, notification and full-screen alert occur as usual

#### Scenario: Gain outside the range

- **WHEN** the gain is set to 250 %, in a second case to -10 %, and in a third case to 100 %
- **THEN** the audio plays at factor 2.0, at factor 0.0 and at factor 1.0 respectively

### Requirement: Silent mode and Do Not Disturb

Alert notification channels SHALL bypass Do Not Disturb once the user has granted the permission, and all alert audio SHALL use the alarm stream, which does not depend on the ringer mode. The app SHALL NOT change the device's ringer mode on the parent unit.

#### Scenario: Phone on silent

- **WHEN** the parent phone is on silent and a noise event arrives
- **THEN** the alert vibrates, shows and plays on the alarm stream at the alarm volume

#### Scenario: Alert channels bypass Do Not Disturb

- **WHEN** the app creates its noise and connection alert channels
- **THEN** both have importance HIGH, bypass Do Not Disturb, carry no channel sound and use the alarm audio usage

#### Scenario: Ringer mode untouched (failure)

- **WHEN** the ringer is on silent and a noise event and a connection alarm run on the parent phone
- **THEN** the ringer mode is still silent afterwards

### Requirement: Monitoring visibility without push services

While monitoring, the parent unit SHALL run a foreground service with a persistent notification, so a killed app is noticeable. When the system kills the app process during monitoring, the system SHALL restart the service, which SHALL resume monitoring from the stored pairing and show the notification again. In alpha the app SHALL NOT start monitoring by itself after a device reboot. Alerts SHALL NOT depend on a push service (no FCM or APNs).

#### Scenario: App killed by the system

- **WHEN** the system kills the parent app process during monitoring and restarts the service without an intent
- **THEN** the service resumes monitoring from the stored pairing and the persistent notification is shown again

#### Scenario: No start after a reboot

- **WHEN** the device reboots while the parent was monitoring
- **THEN** no boot receiver or boot permission exists, no service starts and no notification is shown until the parent starts monitoring

## ADDED Requirements

### Requirement: Snooze stops a running alert

Starting a snooze SHALL stop the sound, the vibration and the full-screen alert of a running noise event at once, not only silence later alerts.

#### Scenario: Snooze during a running event

- **WHEN** an event runs in the style "Sound" since t = 0 with audio, vibration every 4 s and the full-screen alert showing, the parent starts a 10-minute snooze at t = 20 s, and loud noise is reported at t = 30 s
- **THEN** at t = 20 s the audio stops, the vibration stops and the full-screen alert closes, and the report at t = 30 s causes no sound, vibration or full-screen alert

### Requirement: Snooze end

A snooze SHALL end at its end time or when the parent ends it early. When it ends while the last loud report is at most 13 seconds old (3 seconds plus one heartbeat interval of 10 seconds), the full alert SHALL start at once; when the noise stopped earlier, no alert SHALL start.

#### Scenario: Snooze runs out

- **WHEN** a 30-minute snooze starts at t = 0 and loud noise is reported at t = 29 min 40 s
- **THEN** that noise is snoozed without sound, vibration or full-screen alert, and at t = 30 min the snooze ends and the monitor shows no snooze

#### Scenario: Parent ends the snooze during crying

- **WHEN** a 30-minute snooze runs, the last loud report was 13 000 ms ago, and the parent ends the snooze
- **THEN** the full alert starts at once (start time 0)

#### Scenario: Parent ends the snooze after the crying stopped

- **WHEN** a snooze runs, the last loud report was 13 001 ms ago, and the parent ends the snooze
- **THEN** no alert starts and the noise event is over

### Requirement: Snooze survives a restart

The stored end time of a snooze SHALL apply on its remaining time after an app restart, and an end time that has passed SHALL count as no snooze and be removed from storage. While the app lives, the snooze SHALL run on the elapsed (monotonic) clock, so a change of the wall clock does not move its end.

#### Scenario: Remaining snooze after a restart

- **WHEN** a 30-minute snooze starts at t = 0, the app restarts at t = 5 min and loud noise is reported at t = 6 min
- **THEN** 25 minutes remain, the core receives the snooze end, and the noise at t = 6 min causes no sound, vibration or full-screen alert

#### Scenario: Expired snooze after a restart (failure)

- **WHEN** a 10-minute snooze was running, the app was dead for 40 minutes, and loud noise is reported after the start
- **THEN** no snooze is shown, the stored end time is removed, and the noise alerts fully

#### Scenario: Wall clock changes during a snooze

- **WHEN** a 10-minute snooze starts at t = 0 and at t = 5 min the wall clock is set back by 1 hour, or in a second case forward by 1 hour
- **THEN** in both cases the snooze ends at t = 10 min on the elapsed clock

### Requirement: Escalated sound uses the Sound style's volume

When a "Discreet" event escalates to sound, the child's audio SHALL play with the same alert output, alarm stream and playback gain as in the style "Sound", with no separate or fixed volume, and "Stop sound" SHALL end it for the rest of the event.

#### Scenario: Escalated sound at the chosen gain

- **WHEN** the style is "Discreet", the gain 150 %, the output "Speaker only", the escalation delay 2 minutes, and the core reports the escalation at t = 120 s
- **THEN** the child's audio plays on the alarm stream through the phone speaker at factor 1.5

#### Scenario: Stop sound after an escalation

- **WHEN** the event escalated at t = 120 s, the parent taps Stop sound at t = 130 s, and loud noise is reported at t = 160 s in the same event
- **THEN** no audio plays and no vibration occurs

### Requirement: Alert settings apply live and per device

The alert output and the alert gain SHALL be stored on that parent device only, SHALL NOT be part of any pairing material, and a change SHALL apply to a running event at once.

#### Scenario: Gain changed during an event

- **WHEN** a noise event runs at a gain of 100 % and the parent sets 50 %
- **THEN** the playing audio changes to factor 0.5 at once and the event is not restarted

#### Scenario: Output stays on the device

- **WHEN** the parent sets the output to "Speaker only"
- **THEN** the choice is stored on this parent device, is not in the pairing record and is not sent to the baby unit

### Requirement: Stop sound lasts for the event

"Stop sound" SHALL hold for the whole noise event: noise that continues the event SHALL NOT resume audio or vibration, and a new event after the end of this one SHALL play again.

#### Scenario: Stop sound lasts for the event

- **WHEN** an event starts at t = 0 in the style "Sound", the parent taps Stop sound at t = 10 s, and loud noise is reported again at t = 40 s and t = 70 s
- **THEN** after t = 10 s no audio plays, no vibration occurs and no new full-screen alert appears, and the visual alert state stays

#### Scenario: Stop sound ends with the event

- **WHEN** the parent tapped Stop sound at t = 10 s with the last loud report at t = 10 s, the event ended at t = 130 s, and noise is reported at t = 150 s
- **THEN** a new event starts with a full-screen alert, audio, and the vibration repeating every 4 s

### Requirement: One end-of-event rule in the core

The Rust core SHALL own the one end-of-event rule, and the platform SHALL follow it without a rule of its own: an event ends when the level has been quiet for 2 minutes, and noise at or after that moment starts a new event.

#### Scenario: Noise after the event ended (failure)

- **WHEN** the last loud report was at t = 0 and noise is reported at t = 120 000 ms, or in a second case at t = 239 000 ms
- **THEN** in both cases a new event starts with a full-screen alert, audio and the repeating vibration, and it does not continue silently
