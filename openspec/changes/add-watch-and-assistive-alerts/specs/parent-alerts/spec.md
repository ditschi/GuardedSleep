## ADDED Requirements

### Requirement: Paired devices never make a setting safer

A watch or other device that shows the parent device's notifications SHALL NOT change the risk of an alert setting, and the parent device SHALL alert exactly as specified whether such a device is connected, in range or absent.

#### Scenario: Vibrate only stays risky with a watch

- **WHEN** the active preset is "Vibrate only" and a watch is paired
- **THEN** the one-time warning, the state line and the risky chip appear exactly as without a watch

#### Scenario: Watch out of range during an alert (failure)

- **WHEN** the watch is out of range while a noise alert runs
- **THEN** the parent device alerts exactly as specified, and nothing on it waits for or depends on the watch

### Requirement: Alerts on paired devices

The Android parent device SHALL offer the setting "Show alerts on paired devices", on by default. While it is on, the noise alert notification SHALL alert again at each tone of the alert sequence until the parent reacts, the connection alarm notification SHALL alert again at each stage from stage 2, and both SHALL offer Pause and Listen, which act on the parent device. While it is off, alert notifications SHALL stay on the parent device only.

#### Scenario: Wrist alerted at every tone step

- **WHEN** the preset is "Sound and vibration" and a noise alert starts at t = 0
- **THEN** the notification alerts at t = 0 and again at each tone (about t = 22, 42, 62 and 82 s) until Pause or Listen, and not after the reaction

#### Scenario: Connection alarm re-alerts per stage

- **WHEN** the connection alarm reaches stage 2 and later stage 3
- **THEN** the notification alerts at stage 2 and again at stage 3

#### Scenario: Pause from the watch (failure)

- **WHEN** the parent taps Pause on the watch at t = 30 s of a noise alert
- **THEN** the pause starts on the parent device with its Undo, and the wrist is not alerted again for this event

#### Scenario: Paired devices off keeps alerts on the phone (failure)

- **WHEN** "Show alerts on paired devices" is off and an alert starts
- **THEN** the alert notifications are marked local-only and never appear on the watch

### Requirement: Alarm notification conventions

Every noise and connection alarm notification SHALL be posted with the alarm category, the highest importance and a lock-screen version without detail, so that apps and devices which follow phone notifications, and Android's flash notifications, can react. Local-only SHALL affect only bridging to other devices.

#### Scenario: Alert notification follows the alarm conventions

- **WHEN** a noise alert or a connection alarm notification is posted with "Show alerts on paired devices" on
- **THEN** it has the alarm category, the highest importance, a lock-screen version without detail, is not local-only, and alerts again at each step

#### Scenario: Phone apps still see alerts with the setting off (failure)

- **WHEN** "Show alerts on paired devices" is off and an alert notification is posted
- **THEN** apps on the parent device that read notifications still receive it; only the bridge to other devices is off

### Requirement: Help text for paired and assistive devices

The setting's help text SHALL say that watches and devices that follow phone notifications, such as bed shakers and light alarms, should react to alerts, SHALL name no product as tested, SHALL mention Android's flash notifications in one line, and SHALL say that the setting off still lets apps on the phone read the alerts.

#### Scenario: Help text names no tested product

- **WHEN** the parent opens the help for "Show alerts on paired devices"
- **THEN** it says devices that follow phone notifications should react, names no tested product, mentions flash notifications, and says that apps on the phone still see alerts when the setting is off

### Requirement: Bluetooth output named by its device name

A Bluetooth output SHALL be named by its system device name everywhere the alert output is shown, including the readiness item, whatever kind of Bluetooth device it is (speaker, earbuds, hearing aid). The app SHALL NOT call it a hearing aid or use a technical profile name. The readiness item for a Bluetooth output SHALL stay a warning, with the fix "Always on the phone speaker".

#### Scenario: Hearing aids shown by their name

- **WHEN** hearing aids named "Phonak Audéo" are connected and the output is "System default"
- **THEN** the state line says "Alerts on Bluetooth: Phonak Audéo", and no text says "hearing aid" or a profile name

#### Scenario: Readiness names the Bluetooth output

- **WHEN** a Bluetooth output named "Phonak Audéo" is connected and the output is "System default"
- **THEN** the readiness warning says "Alerts play on Bluetooth: Phonak Audéo" with the fix "Always on the phone speaker"

### Requirement: Alerts start quiet on every Bluetooth output

The alert audio SHALL start at the minimum volume step on every Bluetooth output, hearing aids included, and SHALL fall back to the phone speaker when the Bluetooth output disconnects.

#### Scenario: Minimum start step on hearing aids

- **WHEN** a noise alert starts while hearing aids are the Bluetooth output
- **THEN** the alert audio starts at the minimum volume step

#### Scenario: Hearing aids disconnect during an alert (failure)

- **WHEN** the hearing aids disconnect while an alert plays on them
- **THEN** the audio continues on the phone speaker and the hint says "Bluetooth disconnected, alerts now on the phone speaker"

### Requirement: Test alert asks about paired devices

While "Show alerts on paired devices" is on, the test alert sheet SHALL ask "Did your watch or other device react?" with Yes and No. No SHALL show the help text. The answer SHALL NOT change any setting.

#### Scenario: Test alert asks about the watch

- **WHEN** the setting is on and the parent finishes a test alert
- **THEN** the sheet asks "Did your watch or other device react?"; No shows the help text, and no setting changes
