# Spec Delta

## MODIFIED Requirements

### Requirement: Settings in Basic and Advanced

The everyday settings SHALL sit in the flat Settings list ("Settings structure"): on the baby the default threshold and hold time with "Reset all parents" (parents set theirs on the monitoring screen), the audio tail, alert output and gain, theme (dark by default), language, on the baby device Quiet mode while monitoring, and on top the Connection block with the one-sentence disclosure of the project server and an expandable operator line with its privacy policy and imprint.

#### Scenario: Invalid server address

- **WHEN** the user enters an own relay URL that is not a `wss://` URL with a host
- **THEN** the URL is rejected with an error and not saved

#### Scenario: Checking why a connection is slow

- **WHEN** a parent opens the connection details after monitoring
- **THEN** they see whether the last connection was direct on the LAN, direct over the internet or relayed, and nothing leaves the device

#### Scenario: Audio tail in the settings list

- **WHEN** the user opens Settings on a baby device
- **THEN** the audio tail sits next to the default threshold and the hold time, and a parent device does not show it

#### Scenario: Parent Settings list has no sensitivity row

- **WHEN** the user opens Settings on a parent device
- **THEN** no threshold or hold row is shown

## ADDED Requirements

### Requirement: Sensitivity on the parent monitoring screen

The parent device SHALL change the baby unit's sensitivity from its monitoring screen. The control SHALL exist on the Android and the web parent and SHALL be available while connected and monitoring only.

#### Scenario: Control on the monitoring screen

- **WHEN** a parent device is connected and monitoring
- **THEN** its monitoring screen shows a "Sensitivity" button for this device next to the level meter

#### Scenario: Not while disconnected

- **WHEN** the parent device is not connected to the baby unit
- **THEN** the "Sensitivity" button is not available and no request is sent or queued

#### Scenario: Web parent has the same control

- **WHEN** the parent is the web client
- **THEN** it offers the same button, values, warning and undo as the Android parent
