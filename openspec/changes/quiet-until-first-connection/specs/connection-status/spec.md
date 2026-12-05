# Spec Delta

## ADDED Requirements

### Requirement: Feedback before the first connection

Before the first connection of a run, the parent SHALL show orange "Not connected yet" from level 1, play the core's not-connected chain (soft tones, then an urgent tone and the prompt "Time to act now, or end monitoring" at 5 minutes) and keep the notification "Not monitoring: no connection to the baby device". The prompt SHALL offer "Keep trying", which restarts the chain, and "Stop monitoring". It SHALL NOT show a level 2 or 3 alert, play the loud alarm or bypass Do Not Disturb.

#### Scenario: Dad forgot the baby device

- **WHEN** dad starts monitoring at 20:00:00, puts the device in his pocket and the baby device never starts
- **THEN** he hears a soft tone at 20:00:15 and every 15 s until 20:02:00, then every 30 s until 20:04:30, the notification stays, and no loud alarm comes

#### Scenario: Urgent tone and prompt at 5 minutes

- **WHEN** no connection exists at 20:05:00 after a start at 20:00:00
- **THEN** a more urgent tone, distinct from the soft tone, plays and the prompt "Time to act now, or end monitoring" shows "Keep trying" and "Stop monitoring"

#### Scenario: Keep trying restarts the chain

- **WHEN** dad taps "Keep trying" at 20:05:20 and there is still no connection
- **THEN** soft tones follow at 20:05:35 and 20:05:50 and the urgent tone and prompt return at 20:10:20

#### Scenario: Stop monitoring from the prompt

- **WHEN** dad taps "Stop monitoring" in the prompt at 20:05:20
- **THEN** monitoring ends, the tones stop and the notification is removed

#### Scenario: Help before the first connection

- **WHEN** dad taps the orange "Not connected yet" at 20:02 while the baby device is not started
- **THEN** the troubleshooter opens with the cause "the baby device isn't online" and its steps

#### Scenario: Chain ends on connect

- **WHEN** the baby device starts at 20:07
- **THEN** the notification is removed, the chain ends and the monitor shows "Connected"

#### Scenario: Chain ends on stop

- **WHEN** dad stops monitoring at 20:09 before any connection
- **THEN** the tones end and the notification is removed

### Requirement: Positive tone on connection

When the link becomes connected, the parent SHALL play one short positive tone from the core's recipe (three rising notes, under 1 second, at about half the volume of the soft tone) together with "Connected", on every connection of a run including the first, also when no warning has sounded. The baby device SHALL NOT play it.

#### Scenario: Baby device started later

- **WHEN** mum starts the baby device at 20:07 after dad's chain started at 20:00
- **THEN** one positive tone plays when the monitor shows "Connected"

#### Scenario: Calm start

- **WHEN** dad starts monitoring at 20:00:00 and the link connects at 20:00:03
- **THEN** the positive tone plays although no warning sounded

#### Scenario: Baby device never plays it

- **WHEN** the baby device's link connects
- **THEN** it plays no sound
