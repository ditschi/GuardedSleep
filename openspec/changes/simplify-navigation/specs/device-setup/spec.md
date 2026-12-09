# Spec Delta

## MODIFIED Requirements

### Requirement: Role choice

The role, baby unit or parent unit, SHALL be chosen per session. With no pairing in either role, the app SHALL always show the two large choices, also after cancelling a pairing and after the last pairing was forgotten. After that, Home SHALL show the paired roles with their saved connections. The role SHALL be stored only when the first pairing is saved. A device SHALL have exactly one role at a time and SHALL keep the pairing of each role; a role SHALL never be changed remotely.

#### Scenario: First start

- **WHEN** the app starts for the first time with no pairing in either role
- **THEN** it shows the two large choices "Baby device" and "Parent device", without "Use as default"

#### Scenario: Cancelling the first pairing

- **WHEN** the parent chooses "Parent device", opens the scan screen and cancels with nothing paired
- **THEN** the role choice is shown again and no role is stored

#### Scenario: Last pairing forgotten

- **WHEN** the only saved pairing is forgotten and the app is reopened
- **THEN** it shows the role choice, not an empty Home

#### Scenario: Returning user

- **WHEN** the app opens on Home on a device with a parent pairing "Nursery" and a baby pairing "Travel cot"
- **THEN** Home shows both role headers with their connections, and Start on "Travel cot" starts the baby unit with that pairing

#### Scenario: Update from a single-role install

- **WHEN** a device that chose a role before this change starts for the first time after the update
- **THEN** its start mode is that role and its pairing belongs to that role

### Requirement: Start mode

The default role SHALL be Baby unit or Parent unit; there SHALL be no "Ask every time" and no "Use as default" on the first-start choices. The first saved pairing SHALL set the default role. With monitoring not active, the app SHALL open on the Home of the default role, where the automatic start applies to the parent. When it starts with monitoring active, it SHALL resume the running role.

#### Scenario: Start without a default

- **WHEN** the app starts on a device with both roles paired and monitoring not active
- **THEN** it shows the Home of the default role and never a chooser

#### Scenario: Second start

- **WHEN** the app starts on a device whose default role is _Parent unit_, with no parent default connection and monitoring not active
- **THEN** it opens in the parent role on Home without asking

#### Scenario: Restart during monitoring

- **WHEN** the process restarts while the baby unit is monitoring and the default role is _Parent unit_
- **THEN** the app resumes as baby unit

#### Scenario: Update from Ask every time

- **WHEN** a device whose start mode was "Ask every time" starts for the first time after the update, and it last ran as baby unit
- **THEN** its default role is _Baby unit_ and it opens on the baby Home

### Requirement: Parent pairing entry

"Set up new devices" on Home SHALL open the parent scan screen while fewer than the cap of parent pairings are saved, asking for the camera permission there. With no saved parent pairing, finishing the parent setup checklist SHALL open the scan screen directly. Cancelling SHALL return to the role choice when no role has a pairing, otherwise to Home, and SHALL NOT reopen the scan screen until Home is entered again.

#### Scenario: First parent start

- **WHEN** a parent with no saved pairing finishes the setup checklist
- **THEN** the scan screen opens and the camera permission is requested

#### Scenario: Scanning cancelled

- **WHEN** the parent cancels the scan screen with no pairing in either role
- **THEN** the role choice is shown

#### Scenario: Scanning cancelled with another role paired

- **WHEN** the parent cancels the scan screen with no saved parent pairing but a saved baby pairing
- **THEN** Home is shown and "Set up new devices" opens the scan screen again

### Requirement: Settings structure

Settings SHALL be one flat list with at most 2 levels: the rows of the device's role (the saved connections are managed from Home and the monitor, not in Settings), each opening one page that opens no further page. Settings that can break monitoring SHALL stay in Advanced. While monitoring, the status bar SHALL stay on top of every settings page.

#### Scenario: Rows depend on the role

- **WHEN** a parent device opens Settings
- **THEN** the list shows Alerts, Display, Open at start, Name of this device, Check setup, Language, About and Advanced
- **WHEN** a baby device opens Settings
- **THEN** the list shows Sound detection, Quiet mode, Talk-back, Open at start, Name of this device, Check setup, Language, About and Advanced, and no Display row because the baby device is always dark

#### Scenario: Finding the alarm tone

- **WHEN** the parent opens Settings
- **THEN** the connection alarm tone is under Alerts and the server addresses are under Advanced

#### Scenario: Depth limit

- **WHEN** a test opens every Settings row and every link on its page
- **THEN** no page lies more than 2 levels below the Settings list

### Requirement: Buttons in the connection row

Every Home row SHALL show a Rename (pencil) button and a Forget (trash) button directly in the row, each a separate button of at least 48 × 48 dp with a label that names the connection; neither SHALL be hidden in a menu. On the parent role every row SHALL also have a "More" button (⋮) whose menu holds only "Connect automatically"; baby rows SHALL have no such button. A row SHALL have no separate Start button or pill: tapping the row outside its buttons starts the connection.

#### Scenario: Rename and forget are visible in the row

- **WHEN** the parent role has 3 saved connections and Home is shown
- **THEN** each row shows its name, a last-used line, a pencil, a trash and a ⋮ button and no Start pill, and nothing is started

#### Scenario: Menu holds only the automatic start

- **WHEN** the parent taps ⋮ on "Grandma's"
- **THEN** a menu with only "Connect automatically" opens, and it contains neither Rename nor Forget

#### Scenario: Row on the baby device

- **WHEN** the baby device lists its saved parent devices
- **THEN** each row has a pencil and a trash and no ⋮ button and no "Connect automatically"

#### Scenario: Row fits a narrow screen

- **WHEN** a row is shown at 360 dp width and 200 % font scale
- **THEN** the name wraps and no button is clipped or smaller than 48 × 48 dp

## ADDED Requirements

### Requirement: Default role star

Each role header on Home SHALL carry a star: filled on the default role, outline on the other paired role. Tapping the outline star SHALL make that role the default and fill it. With one paired role the star SHALL be filled and not tappable. Home SHALL NOT show an "Open at start" link. The star SHALL have a text description for screen readers and a touch target of at least 48 dp.

#### Scenario: Making baby the default

- **WHEN** both roles are paired, parent is the default, and the user taps the outline star on the baby header
- **THEN** the baby star is filled, the parent star is outline, and the next start opens as baby unit

#### Scenario: No link on Home

- **WHEN** Home is shown with both roles paired
- **THEN** it has no "Open at start" link and the only way to change the default role on Home is the star

### Requirement: Other role as one line

When exactly one role is paired, Home SHALL show the other role as one line under the saved connections ("Use this device as a baby device too" or "... a parent device too"); tapping it SHALL start the setup of that role. With both roles paired the line SHALL NOT be shown.

#### Scenario: Parent only

- **WHEN** only a parent pairing "Nursery" exists
- **THEN** Home shows the parent header with "Nursery" and the line "Use this device as a baby device too", and tapping the line opens the baby setup

#### Scenario: Both roles paired

- **WHEN** a parent and a baby pairing exist
- **THEN** no other-role line is shown

### Requirement: Settings gear is the only route

Home and both monitors SHALL show a gear button at the top right that opens Settings, and it SHALL be the only route into Settings. The parent More sheet SHALL list session actions only (end monitoring, test alarm, rename this connection, which `manage-saved-connections` owns) and SHALL NOT contain a Settings row; Home SHALL NOT contain a text link to Settings.

#### Scenario: Gear on the monitor

- **WHEN** the parent opens the monitor and taps the gear
- **THEN** Settings opens with the status bar on top, and Back returns to the monitor

#### Scenario: More sheet without Settings

- **WHEN** the parent opens the More sheet while monitoring
- **THEN** it holds the session actions end monitoring, test alarm and rename this connection, and no Settings row

### Requirement: Advanced warning once

Opening Advanced SHALL show one warning ("Change advanced settings?") with Continue and Cancel; Cancel SHALL return to the Settings list. After Continue the Advanced page SHALL show its settings without a second "Show advanced settings" switch.

#### Scenario: Opening Advanced

- **WHEN** the user taps Advanced and then Continue
- **THEN** the Advanced settings show with no further switch or warning

#### Scenario: Cancelling the warning

- **WHEN** the user taps Advanced and then Cancel
- **THEN** the Settings list is shown and Advanced stays closed

### Requirement: Signaling servers as a list

Advanced SHALL list the signaling servers as rows with the server name as title, a "Default" chip on the project server and a small trash icon of at least 48 dp touch size. The trash icon SHALL ask for confirmation before removing the row. "Restore default" SHALL add the project server back without changing other entries. URL validation stays as in "Settings in Basic and Advanced".

#### Scenario: Removing a server

- **WHEN** the user taps the trash icon of "relay.example.org" and confirms
- **THEN** the row is gone and the other rows are unchanged

#### Scenario: Restore default

- **WHEN** the project server was removed and the user taps "Restore default"
- **THEN** the project server row with the "Default" chip is back and a server the user added stays

### Requirement: Developer entry in dev builds

In debug and dev builds Settings SHALL show Developer as its own main entry; release builds SHALL NOT show it. The About page SHALL NOT repeat the limits text of the setup screen.

#### Scenario: Release build

- **WHEN** a release build opens Settings
- **THEN** there is no Developer entry

#### Scenario: Dev build

- **WHEN** a dev build opens Settings
- **THEN** Developer is a main entry, not a row inside Advanced

### Requirement: Quiet mode explanation

Wherever the baby device's Quiet mode state is shown (Settings › Quiet mode, the parent's "Baby device is in Quiet mode" line, the baby touch-wake detail), one line SHALL say: "Calls and messages won't ring or buzz this device." The baby awake screen SHALL keep its existing line and not repeat this one.

#### Scenario: Parent sees Quiet mode

- **WHEN** the baby device is in Quiet mode and the parent looks at the monitor
- **THEN** the meta line says the baby device is in Quiet mode and shows the explanation line

#### Scenario: Awake screen not duplicated

- **WHEN** the baby device shows its awake screen with Quiet mode on
- **THEN** it shows its existing line only, without a second explanation
