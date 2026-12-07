# Spec Delta

## ADDED Requirements

### Requirement: Feedback before the first connection

Before the first connection of a run, the parent SHALL show orange "Not connected yet" from level 1, play the core's not-connected chain and keep the notification "Not monitoring: no connection to the baby device". It SHALL NOT show a level 2 or 3 alert, play the loud alarm or bypass Do Not Disturb.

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

### Requirement: Prompt at 5 minutes

At 5 minutes without a connection, the parent SHALL show the prompt "Time to act now, or end monitoring" with the actions "Keep trying" and "Stop monitoring", as a heads-up notification plus the same card on the monitor screen, not as a full-screen alert.

#### Scenario: Prompt as heads-up and card

- **WHEN** the prompt is shown at 20:05:00 while the screen is off
- **THEN** it appears as a heads-up notification with "Keep trying" and "Stop monitoring" and as the same card on the monitor screen, and no full-screen alert opens

#### Scenario: No Do Not Disturb bypass

- **WHEN** Do Not Disturb is on at 20:05:00 with no connection
- **THEN** neither the urgent tone nor the prompt bypasses it, and the orange state, the notification and the card stay visible

### Requirement: Urgent tone

While the prompt is unanswered, the urgent tone SHALL repeat every 30 s and the soft tones SHALL NOT resume. The urgent tone SHALL be one fixed tone, whatever connection alarm tone pair is chosen. Each urgent tone SHALL come with one short vibration and soft tones with none.

#### Scenario: Urgent tone repeats until an action

- **WHEN** the prompt stays unanswered after 20:05:00
- **THEN** the urgent tone plays again at 20:05:30, 20:06:00 and 20:06:30 and no soft tone plays, until the user taps an action or the link connects

#### Scenario: Urgent tone ignores the tone pair

- **WHEN** dad chose any connection alarm tone pair in settings and no connection exists at 20:05:00
- **THEN** the urgent tone is the same fixed tone for every pair

#### Scenario: Vibration with the urgent tone only

- **WHEN** no connection exists from 20:00:00 to 20:05:30
- **THEN** the soft tones at 20:00:15 to 20:04:30 come with no vibration, and the urgent tones at 20:05:00 and 20:05:30 each come with one short vibration

### Requirement: Keep trying keeps the state

"Keep trying" SHALL keep the orange state and the notification and SHALL NOT reset the orange clock; only the tone chain restarts.

#### Scenario: Keep trying keeps the orange state

- **WHEN** dad taps "Keep trying" at 20:05:20 after a start at 20:00:00 with no connection
- **THEN** the monitor stays orange "Not connected yet" with its clock still counting from 20:00:20, the notification stays, and only the tone chain restarts

### Requirement: Positive tone on connection

When the link becomes connected, the parent SHALL play one short positive tone from the core's recipe (three rising notes, under 1 second, at about half the volume of the soft tone) together with "Connected", on every connection of a run including the first and every return after a loss, also when no warning has sounded. It SHALL use the soft tone's output, with no Do Not Disturb bypass, no alarm stream and no vibration. The baby device SHALL NOT play it.

#### Scenario: Baby device started later

- **WHEN** mum starts the baby device at 20:07 after dad's chain started at 20:00
- **THEN** one positive tone plays when the monitor shows "Connected"

#### Scenario: Calm start

- **WHEN** dad starts monitoring at 20:00:00 and the link connects at 20:00:03
- **THEN** the positive tone plays although no warning sounded

#### Scenario: All clear after a loss

- **WHEN** mum's link connected at 21:00, is lost at 23:00 and returns at 23:00:40
- **THEN** the monitor shows "Connected" again and the positive tone plays once

#### Scenario: Positive tone uses the soft output

- **WHEN** the positive tone plays with Do Not Disturb on
- **THEN** it plays on the soft tone's output, not on the alarm stream, does not bypass Do Not Disturb and comes with no vibration

#### Scenario: Baby device never plays it

- **WHEN** the baby device's link connects
- **THEN** it plays no sound
