## ADDED Requirements

### Requirement: Paired devices never make a setting safer

A watch or other device that shows the parent device's notifications SHALL NOT change the risk of an alert setting, and the parent device SHALL alert exactly as specified whether such a device is connected, in range or absent.

#### Scenario: Vibrate only stays risky with a watch

- **WHEN** the active preset is "Vibrate only" and "Also alert on my watch and wearables" is on
- **THEN** the one-time warning, the state line and the risky chip appear exactly as with the setting off

#### Scenario: Watch out of range during an alert (failure)

- **WHEN** the notification bridge to the watch is unavailable while a noise alert runs
- **THEN** the parent device starts every alert channel on time, and nothing on it waits for or depends on the watch

### Requirement: Alerts on paired devices

The Android parent device SHALL offer the setting "Also alert on my watch and wearables", on by default. While on, the noise alert notification SHALL alert at its start and again every 20 s, at most 5 times per event and whatever the preset, until the parent reacts; the connection alarm notification SHALL alert again at escalation levels 2 and 3 (`link-supervision`). Both SHALL offer Pause and Listen. While off, alert notifications SHALL be local-only.

#### Scenario: Wrist alerted at every step

- **WHEN** the setting is on, the preset is "Sound and vibration" and a noise alert starts at t = 0
- **THEN** the noise notification is posted with alerting at t = 0, 20, 40, 60 and 80 s, and not again for this event

#### Scenario: Vibrate only alerts the wrist at the same steps

- **WHEN** the setting is on, the preset is "Vibrate only" and a noise alert starts at t = 0
- **THEN** the noise notification is posted with alerting at t = 0, 20, 40, 60 and 80 s, although no tone plays

#### Scenario: Vibrate first alerts the wrist before the sound

- **WHEN** the setting is on, the preset is "Vibrate first" and a noise alert starts at t = 0
- **THEN** the noise notification is posted with alerting at t = 0, 20, 40, 60 and 80 s, so the wrist is alerted before the tone at 60 s

#### Scenario: Reaction stops the wrist alerts

- **WHEN** the parent taps Listen at t = 30 s of a noise alert
- **THEN** the noise notification is not posted with alerting again for this event

#### Scenario: Connection alarm re-alerts per level

- **WHEN** the setting is on and the connection alarm reaches escalation level 2 and later level 3
- **THEN** the connection notification is posted with alerting at level 2 and again at level 3

#### Scenario: Pause from the watch (failure)

- **WHEN** the parent taps Pause in the noise notification on the watch at t = 30 s of a noise alert
- **THEN** the pause starts on the parent device exactly as a Pause on the phone during an alert, so it acknowledges the event and offers no Undo, the alert stops on the phone and on every paired device, and the notification is not posted with alerting again for this event

#### Scenario: Paired devices off keeps alerts on the phone (failure)

- **WHEN** "Also alert on my watch and wearables" is off and an alert notification is posted
- **THEN** it is posted local-only, and the parent device's own alert is unchanged

### Requirement: Alarm notification conventions

Every noise and connection alarm notification SHALL be posted with the alarm category, the highest importance and a lock-screen version without detail, so that apps and devices which follow phone notifications, and Android's flash notifications, can react. Local-only SHALL affect only bridging to other devices.

#### Scenario: Alert notification follows the alarm conventions

- **WHEN** a noise alert or a connection alarm notification is posted with the setting on
- **THEN** it has the alarm category, the highest importance, a lock-screen version without detail, and it is not local-only

#### Scenario: Phone apps still see alerts with the setting off (failure)

- **WHEN** the setting is off and an alert notification is posted
- **THEN** it is posted local-only and is still delivered to notification listeners on the parent device

### Requirement: Help text for paired and assistive devices

The setting SHALL have the help line "Does not affect Bluetooth headphones or hearing aids". Its help text SHALL say in plain words that watches and devices that follow phone notifications, such as bed shakers and light alarms, should react, SHALL name no product as tested, SHALL mention Android's flash notifications in one line, SHALL say that a test alert only shows whether the watch reacts at all, and SHALL say that apps on the phone still see alerts while the setting is off.

#### Scenario: Help text names no tested product

- **WHEN** the help text keys for the setting are read from `locales/en.json`
- **THEN** they name no product, mention flash notifications, say that a test alert only shows whether the watch reacts, and say that apps on the phone still see alerts while the setting is off

### Requirement: Bluetooth output named by its device name

Every Bluetooth output type, hearing aids and LE Audio devices included, SHALL count as Bluetooth for the route rules of `parent-alerts` and SHALL be named by its system device name; an empty name SHALL be shown as "Bluetooth device", and several devices with the same name (two hearing aids) SHALL be shown once. The app SHALL NOT call it a hearing aid or use a profile name.

#### Scenario: Hearing aids shown by their name

- **WHEN** hearing aids named "Phonak Audéo" (left and right) are connected and the output is "System default"
- **THEN** the state line says "Alerts on Bluetooth: Phonak Audéo" once, and no text says "hearing aid" or a profile name

#### Scenario: Bluetooth device without a name

- **WHEN** a Bluetooth output with an empty system name is connected and the output is "System default"
- **THEN** the state line says "Alerts on Bluetooth: Bluetooth device"

#### Scenario: Hearing aids start at the minimum step

- **WHEN** a noise alert's sound starts while hearing aids are the output, in loud surroundings
- **THEN** no ambient measurement is requested and the alert audio starts at the minimum step, as for every Bluetooth output

#### Scenario: Hearing aids disconnect during an alert (failure)

- **WHEN** the hearing aids disconnect while an alert plays on them at volume step 2
- **THEN** the audio continues on the phone speaker at step 2 and the hint says "Bluetooth disconnected, alerts now on the phone speaker"

### Requirement: Readiness warning for a Bluetooth output

The readiness warning for a connected Bluetooth output SHALL name it as above, say that alerts may be missed when it is off or not worn, and offer the fixes "Always on the phone speaker" and "Keep Bluetooth". "Keep Bluetooth" SHALL dismiss the warning for that device only.

#### Scenario: Readiness names the Bluetooth output

- **WHEN** a Bluetooth output named "Phonak Audéo" is connected and the output is "System default"
- **THEN** the readiness warning says "Alerts play on Bluetooth: Phonak Audéo. You may miss alerts when it is off or not worn." with the fixes "Always on the phone speaker" and "Keep Bluetooth"

#### Scenario: Keep Bluetooth dismisses the warning for that device only

- **WHEN** the parent chose "Keep Bluetooth" for "Phonak Audéo" and later connects earbuds named "Pixel Buds"
- **THEN** no readiness warning appears for "Phonak Audéo", and the warning appears for "Pixel Buds"

### Requirement: Test alert asks about paired devices

While the setting is on, the test alert sheet SHALL ask, after its question about hearing and feeling the alert, "Did your watch or other device react?" with "Yes", "No" and "I have no other device". "No" SHALL show the help text. The answer SHALL NOT be stored or change any setting.

#### Scenario: Test alert asks about the watch

- **WHEN** the setting is on and the parent has answered the test sheet's first question
- **THEN** the sheet asks "Did your watch or other device react?" with three answers; "No" shows the help text, and no setting changes

#### Scenario: No watch question with the setting off

- **WHEN** the setting is off and the parent finishes a test alert
- **THEN** the sheet does not ask about other devices
