# Spec Delta

## ADDED Requirements

### Requirement: Navigation parity with the app

The web client SHALL follow the app's navigation rules where it has the surface: the gear is the only route into Settings, the parent bar and the baby kiosk (chip and 160 x 22 bar) use the styles of `connection-status`, and Advanced lists signaling servers as rows with a default chip and a trash icon. The role screen at `/` stays the entry; the web SHALL NOT add a Home, saved pairings, a default role or a Quiet mode line.

#### Scenario: Gear is the only route

- **WHEN** a browser parent monitors and looks for ways into Settings
- **THEN** the gear is the only control that opens it

#### Scenario: Web baby chip

- **WHEN** a browser baby unit has a verified parent device connected
- **THEN** the kiosk shows "Parent is monitoring" with the same ids and colours as the app

#### Scenario: No pairing storage added

- **WHEN** the web client shows the role screen after a reload
- **THEN** no role, default or pairing is found in browser storage
