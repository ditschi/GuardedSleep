# parent-alerts Specification

## Purpose

Make sure the parent notices every noise event and every problem with the baby unit, even with the phone on silent or Do Not Disturb, and let the parent verify that alerts will work before relying on them. Migrated from ADR-005, ADR-011, ADR-018 §2 and `alpha-ux-flows.md` §3.7–§3.11, as built on Android.

## Requirements

### Requirement: Noise alert chain

When the baby unit reports a noise event, the parent unit SHALL vibrate, turn the screen on, show a full-screen alert over the lock screen when the app is not in front (if the platform allows full-screen alerts), and show the live level meter. With the alert style "Sound" (for "Vibrate only" see below) it SHALL also play the child's audio on the alarm stream through the chosen alert output; the child's audio SHALL be the alert, and there SHALL be no separate alarm ringtone for noise.

#### Scenario: Phone locked in a pocket

- **WHEN** a noise event arrives while the parent phone is locked and the alert style is "Sound"
- **THEN** the phone vibrates, the full-screen alert appears over the lock screen and the child's audio plays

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

### Requirement: Test alert

The parent SHALL be able to run a test alert. The baby unit SHALL inject a digital test event into its alert pipeline without playing anything on the baby phone, and the parent SHALL run the noise-alert chain of the active alert style labelled as a test and name that style, then ask whether the user heard and felt it. The time of the last test SHALL be stored.

#### Scenario: Test before going to bed

- **WHEN** the parent runs a test alert while connected
- **THEN** the parent phone runs the full alert chain marked as a test and the baby phone stays silent

#### Scenario: Test in discreet style

- **WHEN** the parent runs a test alert while the alert style is "Vibrate only"
- **THEN** the test sheet says the style is "Vibrate only", the phone vibrates and shows the test alert, and no audio plays

### Requirement: Readiness check

The parent unit SHALL check at start, on resume and every 5 minutes, in this order of severity: notifications allowed, full-screen alerts allowed, alarm volume above zero, Do Not Disturb bypass granted, battery optimisation off, its own battery at least 20 % or charging, no headphones connected, a test alert within the last 30 days. The worst failing item SHALL be shown with one way to fix it.

#### Scenario: Alarm volume at zero

- **WHEN** the parent's alarm volume is set to zero
- **THEN** the parent sees a readiness warning with a fix within 5 minutes

#### Scenario: Two items fail

- **WHEN** notifications are off and the parent's battery is at 15 %
- **THEN** the readiness banner names the notifications first, with the fix that opens the notification setting

### Requirement: Pause noise alerts

The parent SHALL be able to pause noise alerts for 10 or 30 minutes and end a pause early; a pause started while no noise event runs SHALL offer Undo for 8 seconds.

#### Scenario: Snooze ends during crying

- **WHEN** a 10-minute pause ends while the baby is still crying
- **THEN** the full noise alert starts immediately

#### Scenario: Paused by mistake

- **WHEN** no noise event runs and the parent taps "Pause noise alerts" on the monitor and then "Undo" within 8 seconds
- **THEN** the pause ends and noise alerts are active again

#### Scenario: Pause from a running alert

- **WHEN** the parent pauses noise alerts from a running vibrate-only alert
- **THEN** no Undo is offered, because the pause has acknowledged that event

### Requirement: Baby battery warnings

The core SHALL report a low-battery warning once when the baby unit falls below 15 % while not charging, and again only after it was charging or back at 15 % or more. It SHALL report a critical warning below 5 % regardless of charging, and SHALL report when the baby unit is unplugged while monitoring. Battery warnings SHALL NOT be snoozable.

#### Scenario: Charger pulled out

- **WHEN** someone unplugs the baby phone during monitoring
- **THEN** the parent is told that the baby unit is no longer charging

### Requirement: Monitoring visibility without push services

While monitoring, the parent unit SHALL run a foreground service with a persistent notification, so a killed app is noticeable. When the system kills the app process during monitoring, the system SHALL restart the service, which SHALL resume monitoring from the stored pairing and show the notification again. In alpha the app SHALL NOT start monitoring by itself after a device reboot. Alerts SHALL NOT depend on a push service (no FCM or APNs).

#### Scenario: App killed by the system

- **WHEN** the system kills the parent app process during monitoring and restarts the service without an intent
- **THEN** the service resumes monitoring from the stored pairing and the persistent notification is shown again

#### Scenario: No start after a reboot

- **WHEN** the device reboots while the parent was monitoring
- **THEN** no boot receiver or boot permission exists, no service starts and no notification is shown until the parent starts monitoring

### Requirement: Alert style

The parent SHALL choose an alert style for noise alerts: "Sound" (default) or "Vibrate only". The style SHALL be stored on the parent device, SHALL NOT be part of any pairing material, and SHALL be changeable from the parent monitor screen in at most two taps.

#### Scenario: Switching to discreet before an event

- **WHEN** the parent opens the alert chip on the monitor screen and chooses "Vibrate only"
- **THEN** the monitor screen shows the "Vibrate only" indicator and the choice is still active after the app restarts

#### Scenario: Indicator folded

- **WHEN** "Vibrate only" is active and two banners of higher priority are shown
- **THEN** the "Vibrate only" banner folds into "+N more" and the alert chip shows "Alert: Vibrate only" in words

### Requirement: Vibrate-only noise alert

With the alert style "Vibrate only" the parent unit SHALL NOT play the child's audio for a noise event until the parent starts Listen on the alert or the escalation to sound fires. The vibration repeat, the full-screen alert, the level meter and the quiet rule SHALL be the same as for "Sound", and Listen SHALL then play the audio on the chosen alert output.

#### Scenario: Discreet alert at a party

- **WHEN** a noise event arrives while the alert style is "Vibrate only"
- **THEN** the phone vibrates, the full-screen alert with the level meter appears and no audio plays until the parent taps Listen

#### Scenario: Back to sound during an event

- **WHEN** the parent switches from "Vibrate only" to "Sound" during a running event that is not paused
- **THEN** the child's audio starts playing at once

#### Scenario: Listen after a discreet alert

- **WHEN** the parent taps Listen on a vibrate-only alert
- **THEN** the child's audio plays on the chosen alert output

### Requirement: Vibrate-only escalation to sound

In "Vibrate only", a noise event that stays unacknowledged SHALL switch to sound after a configurable delay of 1, 2 (default) or 5 minutes: the child's audio plays as in "Sound" and the alert states "Switched to sound: no reaction for {minutes} min". The timer SHALL run in the core.

#### Scenario: Missed vibration

- **WHEN** the style is "Vibrate only" with the default delay and the parent does not react to a noise event for 2 minutes
- **THEN** the child's audio starts playing and the alert shows that it switched to sound

### Requirement: Escalation off warning

The parent MAY choose escalation "Off", and choosing it SHALL show a warning that a forgotten "Vibrate only" can then stay silent all night.

#### Scenario: Escalation off (failure)

- **WHEN** the escalation is "Off" and the noise lasts 10 minutes without a reaction
- **THEN** no audio plays, and the setting showed the warning when it was chosen

### Requirement: Escalation acknowledgment

Listen, Stop sound or Stop vibration, and Snooze SHALL acknowledge a discreet noise event, and a new event after the 2-minute quiet rule SHALL restart the count.

#### Scenario: Escalated event ends listening

- **WHEN** the event switched to sound and the parent then ends Listen
- **THEN** the audio keeps playing until the event ends

#### Scenario: Parent reacts in time

- **WHEN** the parent taps Stop vibration after 1 minute
- **THEN** the audio does not start for that event

### Requirement: Alert style affects noise alerts only

The alert style SHALL affect noise alerts only: connection levels 1 to 3, a stopped baby unit, battery warnings, readiness warnings and pausing noise alerts SHALL behave the same in both styles.

#### Scenario: Connection lost while discreet (failure)

- **WHEN** the alert style is "Vibrate only" and the connection to the baby unit reaches level 3
- **THEN** the audible alarm with Do Not Disturb bypass starts as in "Sound"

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

### Requirement: Full-screen alert template

Every full-screen alert (noise, connection from level 2, baby battery critical) SHALL use one template: a label saying what the phone does, a headline, a counter or figure, one sentence on what happens next, and one filled action pinned while the body scrolls. Each kind SHALL keep a fixed dark palette; the red palettes (`alert`, `noConnection`, `loudAlarm`) SHALL be used only when the child cannot be heard. Sound and vibration stay as built.

#### Scenario: Large text

- **WHEN** the system text size is 200 % and a noise alert is shown
- **THEN** the body scrolls and the main action stays fully visible at the bottom

#### Scenario: Baby battery almost empty

- **WHEN** the baby device's battery falls below 5 %
- **THEN** the parent shows the alert template on the fixed amber palette, not on red

### Requirement: Banner priority on the monitor

The parent monitor SHALL order its banners as: security warning, microphone silent, readiness, baby battery low, baby device may ring (silence status), weak connection, noise alerts paused, Vibrate only. It SHALL show at most two banners and fold the rest into one "+N more" row that lists them. Each new banner of warning level or higher SHALL be announced once.

#### Scenario: Four notices at once

- **WHEN** the microphone is silent, the alarm volume is zero, the baby battery is low and "Vibrate only" is on
- **THEN** the monitor shows the microphone and readiness banners and a "+2 more" row for the others

### Requirement: Readiness on the monitor

While monitoring, the parent monitor SHALL show the worst failing readiness item in its banner slot with a "Fix" action that opens the matching setting. When the alarm volume is above zero but below half, it SHALL show a hint to raise it, ranked below every failing item.

#### Scenario: Notifications switched off at night

- **WHEN** the parent turns notifications off while monitoring
- **THEN** within 5 minutes the monitor shows "Notifications are off" with "Fix"

### Requirement: Vibrate-only reminder at start

While the alert style is "Vibrate only", the parent connections on Home SHALL carry one line saying that noise alerts will only vibrate, so the parent sees it before tapping Start. It SHALL NOT ask for confirmation, block the start or change any alert behaviour.

#### Scenario: Forgotten after a party

- **WHEN** the alert style is still "Vibrate only" from the evening before and the parent opens Home
- **THEN** a line under the parent connections says noise alerts will only vibrate, and Start begins monitoring with one tap

### Requirement: Pause scope

A pause SHALL silence noise sound, vibration and full-screen alerts only; it SHALL NOT silence connection levels, a stopped baby unit, battery or readiness warnings.

#### Scenario: Connection lost during a pause (failure)

- **WHEN** noise alerts are paused and the connection to the baby unit reaches level 3
- **THEN** the connection alarm sounds as without a pause

### Requirement: Pause end time and expiry

A pause SHALL be stored as an end time that survives reconnects and app restarts. When a pause ends while noise is above the threshold, a full alert SHALL start immediately.

#### Scenario: Pause survives a restart

- **WHEN** the parent restarts the app during a pause
- **THEN** the pause still ends at its stored end time

### Requirement: Vibrate-only indicator

While "Vibrate only" is active, the monitor SHALL show a persistent "Vibrate only" banner, or, while it is folded, the labelled chip "Alert: Vibrate only"; its text SHALL say that noise alerts make no sound, or with escalation Off never do.

#### Scenario: Indicator text

- **WHEN** the style is "Vibrate only" and the banner is shown
- **THEN** its text says that noise alerts make no sound, or with escalation Off never do
