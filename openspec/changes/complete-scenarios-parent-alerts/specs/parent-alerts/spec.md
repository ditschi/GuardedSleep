## MODIFIED Requirements

### Requirement: Noise event lifecycle

While a noise event is not stopped, the parent SHALL repeat the noise vibration every 4 seconds. "Stop sound" SHALL end audio and vibration for the current event, while the visual alert state stays until the level has been quiet for 2 minutes. Noise while the event runs SHALL continue it (audio resumes unless stopped, one short vibration, no new full-screen alert); noise after the event ended SHALL start a new event with a full alert.

#### Scenario: Baby fusses again after a minute

- **WHEN** the sound level is quiet for 1 minute after an event and then noise is reported again
- **THEN** the same event continues with audio and one short vibration, without a new full-screen alert

#### Scenario: A loud heartbeat extends the event

- **WHEN** the last loud report was at t = 0, the baby's heartbeat reports loud at t = 100 s, and noise is reported at t = 200 s
- **THEN** the event is still the same event (100 s since the last loud heartbeat) and continues with one short vibration and no full-screen alert

#### Scenario: A loud heartbeat during a talk does not extend the event (edge)

- **WHEN** the last loud report was at t = 0, a talk's noise pause is active, the baby's heartbeat reports loud at t = 100 s, and noise is reported at t = 130 s
- **THEN** the loud heartbeat is ignored, 130 s have passed since the last loud report, and the noise starts a new event with a full alert

#### Scenario: Noise just before the event ends

- **WHEN** the last loud report was at t = 0 and the next noise is reported at t = 119 999 ms
- **THEN** the event continues with audio (unless stopped), exactly one short vibration and no full-screen alert

### Requirement: Alert output and gain

The parent SHALL choose the alert output: "System default" (follows system routing, e.g. headphones) or "Speaker only". Alert audio SHALL use the system alarm volume as its base level, and an alert playback gain of 0 to 200 % (default 100 %) SHALL scale the alert audio after decoding on top of that base; a value outside the range SHALL be limited to it.

#### Scenario: Headphones connected with "Speaker only"

- **WHEN** headphones are connected and the output is "Speaker only"
- **THEN** alert audio plays on the phone speaker

#### Scenario: Gain zero

- **WHEN** the gain is 0 % and a noise event arrives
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

### Requirement: Alert settings apply live and per device

The alert output and the alert gain SHALL be stored on that parent device only, SHALL NOT be part of any pairing material, and a change SHALL apply to a running event at once.

#### Scenario: Gain changed during an event

- **WHEN** a noise event runs at a gain of 100 % and the parent sets 50 %
- **THEN** the playing audio changes to factor 0.5 at once and the event is not restarted

#### Scenario: Output stays on the device

- **WHEN** the parent sets the output to "Speaker only"
- **THEN** the choice is stored on this parent device, is not in the pairing record and is not sent to the baby unit

### Requirement: One end-of-event rule in the core

The Rust core SHALL own the one end-of-event rule, and the platform SHALL follow it without a rule of its own: an event ends when the level has been quiet for 2 minutes, and noise at or after that moment starts a new event.

#### Scenario: Noise after the event ended (failure)

- **WHEN** the last loud report was at t = 0 and noise is reported at t = 120 000 ms, or in a second case at t = 239 000 ms
- **THEN** in both cases a new event starts with a full-screen alert, audio and the repeating vibration, and it does not continue silently
