# Spec Delta

## ADDED Requirements

### Requirement: Feedback before the first connection

Before the first connection of a run, the parent SHALL show orange "Not connected yet" from level 1, play one soft tone with a short vibration on each reminder, and keep a notification "Not monitoring: no connection to the baby device" until the link connects or monitoring stops. Tapping the orange state SHALL open the troubleshooter with the core's cause hint and its steps. It SHALL NOT show a full-screen alert, play the loud alarm or bypass Do Not Disturb.

#### Scenario: Dad forgot the baby device

- **WHEN** dad starts monitoring at 20:00, puts the device in his pocket and the baby device never starts
- **THEN** he gets one soft tone and a short vibration at 20:01:00 and every 5 minutes after, the notification stays, and no full-screen alert or loud alarm comes

#### Scenario: Help before the first connection

- **WHEN** dad taps the orange "Not connected yet" at 20:02 while the baby device is not started
- **THEN** the troubleshooter opens with the cause "the baby device isn't online" and its steps

#### Scenario: Reminders end on connect

- **WHEN** the baby device starts at 20:07
- **THEN** the notification is removed and the monitor shows "Connected"

#### Scenario: Reminders end on stop

- **WHEN** dad stops monitoring at 20:09 before any connection
- **THEN** the reminders end and the notification is removed
