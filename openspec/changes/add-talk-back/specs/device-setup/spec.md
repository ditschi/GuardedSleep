# Spec Delta

## MODIFIED Requirements

### Requirement: Setup checklist per role

Each role SHALL have one checklist screen whose rows show a state and open the matching system setting: on the baby unit the microphone, background operation (battery optimisation exemption), silence access and a talk-back row that says parent devices can speak through this device, with its switch and volume; on the parent unit notifications, lock-screen and full-screen alerts, Do Not Disturb bypass and background operation. Permissions SHALL be requested only when needed, with a plain reason.

#### Scenario: Battery optimisation still on

- **WHEN** the baby unit's app is still battery-optimised
- **THEN** the background row is marked to do and its button opens the system's battery optimisation setting

#### Scenario: Setting up the baby unit

- **WHEN** an adult goes through the baby unit's checklist
- **THEN** the talk-back row shows whether parent devices can speak through this device and lets the adult change it
