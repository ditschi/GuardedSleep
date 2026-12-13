# Spec Delta

## ADDED Requirements

### Requirement: Sensitivity on the parent monitoring screen

The parent device SHALL change the baby unit's sensitivity from its monitoring screen, not from its Settings list: the Settings lists per role stay as they are, the threshold and hold time remain in the baby unit's list, and the parent's Settings list shows no sensitivity row. The control SHALL exist on the Android and the web parent and SHALL be available while monitoring only.

#### Scenario: Control on the monitoring screen

- **WHEN** a parent device is connected and monitoring
- **THEN** its monitoring screen shows a "Sensitivity" button next to the level meter and its Settings list shows no threshold or hold row

#### Scenario: Not while disconnected

- **WHEN** the parent device is not connected to the baby unit
- **THEN** the "Sensitivity" button is not available and no request is sent or queued

#### Scenario: Web parent has the same control

- **WHEN** the parent is the web client
- **THEN** it offers the same button, values, warning and undo as the Android parent
