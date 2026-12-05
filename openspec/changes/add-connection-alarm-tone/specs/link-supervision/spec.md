# Spec Delta

## MODIFIED Requirements

### Requirement: Escalation feedback per device

The parent SHALL render level 0 blue and silent; level 1 orange, visual only, with a low-priority notification; level 2 red with repeating vibration, a full-screen alert and the soft tone of the chosen connection alarm tone every 10 s; level 3 as the looping alarm of the chosen connection alarm tone on the alarm stream with DND bypass. The baby SHALL show no mark at level 0, a dashed edge at level 1 and a slow dim frame pulse from level 2 (`connection-status`), and SHALL never use sound or vibration.

#### Scenario: Baby side during a long outage

- **WHEN** the baby's link reaches level 3
- **THEN** the baby still shows only the dim frame pulse, without sound or vibration

#### Scenario: Short drop stays calm

- **WHEN** the parent's link has been down for 10 seconds
- **THEN** the parent shows the blue reconnecting state without sound, vibration or an alert notification, and the baby shows no mark

#### Scenario: Chosen tone at level 2

- **WHEN** the parent chose "Chime" and the link reaches level 2
- **THEN** the parent repeats the soft Chime tone every 10 s together with the vibration and the full-screen alert

## ADDED Requirements

### Requirement: Parent alarm levels 2 and 3

The parent SHALL render level 2 red with repeating vibration, a full-screen alert and the soft tone of the chosen connection alarm tone every 10 s, and level 3 as an audible alarm that loops the alarm of the chosen connection alarm tone on the alarm stream with DND bypass (`parent-alerts` "Connection alarm tone").

#### Scenario: Alarm at level 3

- **WHEN** the link reaches level 3
- **THEN** the parent loops the alarm of the chosen connection alarm tone on the alarm stream with DND bypass

#### Scenario: Soft tone at level 2

- **WHEN** the link reaches level 2
- **THEN** the parent shows red with repeating vibration and a full-screen alert and plays the soft tone of the chosen connection alarm tone every 10 s

### Requirement: Baby escalation indicator

The baby SHALL show a yellow or orange edge indicator at levels 0 and 1 and a slow dim red pulse from level 2, and SHALL never use sound or vibration.

#### Scenario: Baby indicator at levels 0 and 1

- **WHEN** the baby's link is at level 0 or level 1
- **THEN** the baby shows a yellow or orange edge indicator, without sound or vibration

#### Scenario: Baby indicator from level 2

- **WHEN** the baby's link reaches level 2
- **THEN** the baby shows a slow dim red pulse
