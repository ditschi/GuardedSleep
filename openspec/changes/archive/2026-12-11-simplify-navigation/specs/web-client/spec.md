# Spec Delta

## ADDED Requirements

### Requirement: Navigation parity with the app

The web client SHALL follow the app's navigation rules: the gear is the only route into Settings; the one in-memory connection row follows the Android row rules (no Start pill, a row tap outside its buttons starts); parent bar and kiosk use the `connection-status` styles; Advanced lists signaling servers as rows, and the "Only same Wi-Fi or my own server" switch stays. The role screen at `/` stays the entry. The web SHALL persist no pairing and no default role.

#### Scenario: Gear is the only route

- **WHEN** a browser parent monitors and looks for ways into Settings
- **THEN** the gear is the only control that opens it

#### Scenario: Row tap starts in the browser

- **WHEN** a paired browser parent that is not monitoring taps its connection row outside the pencil and the trash
- **THEN** monitoring starts with that connection

#### Scenario: Web baby chip

- **WHEN** a browser baby unit has a verified parent device connected
- **THEN** the kiosk shows "Parent is monitoring" with the same ids and colours as the app

#### Scenario: No pairing storage added

- **WHEN** the web client shows the role screen after a reload
- **THEN** no role, default or pairing is found in browser storage

### Requirement: Quiet mode explanation in the browser

The browser parent's silence block SHALL show the Quiet mode explanation line (`device-setup` "Quiet mode explanation") when the baby device reports Quiet mode. A browser baby reports its silence status as unknown and SHALL show no such line.

#### Scenario: Quiet mode explained in the browser

- **WHEN** an Android baby device is in Quiet mode and a browser parent monitors it
- **THEN** the silence block says the baby device is in Quiet mode and shows "Calls and messages won't ring or buzz this device."
