## MODIFIED Requirements

### Requirement: Test alert

The parent SHALL be able to run a test alert. The time of the last test SHALL be stored.

#### Scenario: Test before going to bed

- **WHEN** the parent runs a test alert while connected
- **THEN** the parent phone runs the full alert chain, shows "Test alert received" and the baby phone stays silent

#### Scenario: Test with a vibrate-only setting

- **WHEN** the parent runs a test alert while the alert style is "Vibrate only"
- **THEN** the test sheet says the style is "Vibrate only", the phone vibrates and shows the test confirmation, and no audio plays

#### Scenario: Test compresses the delays

- **WHEN** the parent runs a test alert while the active setting is "Vibrate first" with sound after 1 minute
- **THEN** the tone plays 3 s after the test starts and the test ends within 30 s

#### Scenario: Test on a locked phone

- **WHEN** the parent runs a test alert and locks the phone before it arrives
- **THEN** the test appears full screen over the lock screen like a real alert

#### Scenario: After the test

- **WHEN** a test alert has finished and the room stayed quiet
- **THEN** the monitor shows no "Sound detected" or "Sound at …" for the test, only that alerts were tested at that time

#### Scenario: Real sound during a test (failure guard)

- **WHEN** the baby unit detects a real sound while a test alert is shown
- **THEN** the parent raises the real noise alert as usual

#### Scenario: Test does not count as noise

- **WHEN** the parent runs a test alert in a quiet room
- **THEN** the baby unit raises no noise event and the probe tone does not move its noise level

### Requirement: Baby battery warnings

The core SHALL report a low-battery warning once when the baby unit falls below 15 % while not charging, and again only after it was charging or back at 15 % or more. Battery warnings SHALL NOT be snoozable.

#### Scenario: Charger pulled out

- **WHEN** someone unplugs the charging baby phone during monitoring
- **THEN** the parent is told once that the baby unit is no longer charging

#### Scenario: Baby device never charged

- **WHEN** the baby unit runs on battery from the start of monitoring
- **THEN** the parent shows only the battery level, without a "no longer charging" notice

#### Scenario: Battery runs low on a device that never charged (failure)

- **WHEN** the baby unit falls below 15 % without ever charging
- **THEN** the low-battery warning appears as usual

### Requirement: Readiness check

The parent unit SHALL check at start, on resume, every 5 minutes and at once when a setting the check depends on changes, in this order of severity: notifications allowed, full-screen alerts allowed, alarm volume above zero, Do Not Disturb bypass granted, battery optimisation off, its own battery at least 20 % or charging, no headphones connected while the alert output is "System default", a test alert within the last 30 days. The worst failing item SHALL be shown with one way to fix it.

#### Scenario: Alarm volume at zero

- **WHEN** the parent's alarm volume is set to zero
- **THEN** the parent sees a readiness warning with a fix within 5 minutes

#### Scenario: Two items fail

- **WHEN** notifications are off and the parent's battery is at 15 %
- **THEN** the readiness banner names the notifications first, with the fix that opens the notification setting

#### Scenario: Headphones item fixed

- **WHEN** headphones are connected and the parent taps the fix on "Alerts will play in your headphones"
- **THEN** the alert output switches to "Speaker only" and the item disappears at once

## ADDED Requirements

### Requirement: Test alert chain

The baby unit SHALL inject a digital test event into its alert pipeline without playing anything on the baby phone, and the parent SHALL run the noise-alert chain of the active alert style through the same notification channel, full-screen path and audio route as a real alert, name that style, then ask whether the user heard and felt it.

#### Scenario: Test chain through the real path

- **WHEN** the parent runs a test alert
- **THEN** the baby unit injects a digital test event without playing anything, and the parent runs the noise-alert chain of the active alert style through the real notification channel, full-screen path and audio route, names that style and asks whether the user heard and felt it

### Requirement: Test alert is not a detected sound

Only the copy and the bookkeeping SHALL differ: the parent SHALL present the test as a confirmation ("Test alert received"), never as the child making sound, and the test SHALL NOT be shown as a detected sound, SHALL NOT start or join a noise event and SHALL NOT appear as the last sound.

#### Scenario: Test presented as a confirmation

- **WHEN** a test alert arrives
- **THEN** the parent shows "Test alert received", not a detected sound, and the test does not start or join a noise event

### Requirement: Critical and not-charging battery warnings

The core SHALL report a critical warning below 5 % regardless of charging, and SHALL report once when the baby unit stops charging during monitoring after it was charging.

#### Scenario: Critical battery while charging

- **WHEN** the baby unit falls below 5 % while charging
- **THEN** the core reports the critical warning

### Requirement: Parent battery indicator

The parent SHALL show the baby unit's battery as one indicator (the level, with a charging mark only while it charges) and SHALL NOT show a separate permanent "not charging" notice.

#### Scenario: Single battery indicator

- **WHEN** the baby unit charges
- **THEN** the parent shows one battery indicator with a charging mark only while it charges, and no separate permanent "not charging" notice

### Requirement: Speaker only reaches the speaker

With the alert output "Speaker only", the platform SHALL play the alert sounds it plays itself (alert tones, the connection alarm, the test alert) on the phone's built-in speaker while headphones are connected, and SHALL route the room sound of a noise alert there as far as the platform allows.

#### Scenario: Headphones connected with "Speaker only"

- **WHEN** headphones are connected and the output is "Speaker only"
- **THEN** the alert tones play on the phone speaker

#### Scenario: Bluetooth headphones left connected at night (failure guard)

- **WHEN** Bluetooth headphones are still connected to the parent phone, the output is "Speaker only" and the connection alarm starts
- **THEN** the alarm is heard from the phone's speaker in the room
