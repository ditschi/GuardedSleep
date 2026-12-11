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
- **THEN** Home shows both role headers with their connections, and tapping the row "Travel cot" starts the baby unit with that pairing

#### Scenario: Update from a single-role install

- **WHEN** a device that chose a role before this change starts for the first time after the update
- **THEN** its start mode is that role and its pairing belongs to that role

### Requirement: Start mode

Settings › Open at start SHALL set the default role, _Baby unit_ or _Parent unit_, offering only the paired roles, or both roles when none is paired; there SHALL be no _Ask every time_ and no "Use as default" on the first-start choices. With monitoring not active, the app SHALL open on the Home of the default role, where the automatic start applies to the parent. When it starts with monitoring active, it SHALL resume the running role.

#### Scenario: Start without a default

- **WHEN** the app starts on a device with both roles paired and monitoring not active
- **THEN** it shows the Home of the default role and never a chooser

#### Scenario: Second start

- **WHEN** the app starts on a device whose default role is _Parent unit_, with no parent default connection and monitoring not active
- **THEN** it opens in the parent role on Home without asking

#### Scenario: Restart during monitoring

- **WHEN** the process restarts while the baby unit is monitoring and the default role is _Parent unit_
- **THEN** the app resumes as baby unit

#### Scenario: Only paired roles offered

- **WHEN** only a parent pairing exists and the user opens Settings › Open at start
- **THEN** it offers _Parent unit_ and no _Baby unit_ choice

### Requirement: Parent pairing entry

"Connect to a new baby device" on Home SHALL open the scan screen below the parent pairing cap; the camera permission SHALL come from the first-start permission screen, asked only if still missing. With no parent pairing, "Parent device" at first start and the line "Use this device as a parent device too" SHALL open the scan directly; Cancel SHALL return to the role choice with no role paired, else to the default role's Home, and SHALL NOT reopen the scan until Home is entered again.

#### Scenario: First parent start

- **WHEN** a parent with no saved pairing chooses "Parent device" after the first-start permission screen
- **THEN** the scan screen opens, and the camera starts without a permission dialog if it was allowed on the first-start screen

#### Scenario: Scanning cancelled

- **WHEN** the parent cancels the scan screen with no pairing in either role
- **THEN** the role choice is shown

#### Scenario: Scanning cancelled with another role paired

- **WHEN** the parent cancels the scan screen with no saved parent pairing but a saved baby pairing
- **THEN** the baby Home is shown, and its line "Use this device as a parent device too" opens the scan screen again

### Requirement: Automatic start with the default connection

On the parent unit the default connection SHALL be a user choice, independent of the default role and stored once: ⋮ "Connect automatically" on Home sets it, and Settings › Open at start shows, changes or removes it; a new pairing SHALL NOT become the default by itself. When the app opens as parent, unless the baby unit monitored or showed an invite before in this app start, a saved default SHALL start monitoring, at most once per app start; without one, Home SHALL be shown.

#### Scenario: Default marked

- **WHEN** the app opens in the parent role and "Home" is the default connection
- **THEN** monitoring starts with "Home" without a tap

#### Scenario: Stopped after the automatic start

- **WHEN** the parent stops monitoring after an automatic start
- **THEN** Home is shown and monitoring does not start again until the next app start

#### Scenario: No default

- **WHEN** the app opens in the parent role with two saved connections and no default
- **THEN** Home shows the connections and "Connect to a new baby device", and nothing starts

#### Scenario: Default role baby, switching to parent

- **WHEN** the default role is _Baby unit_, "Home" is the parent default connection, and right after opening the app the user goes back to Home and taps the row "Home"
- **THEN** monitoring starts with "Home" with that one tap

#### Scenario: Baby used first

- **WHEN** the baby unit monitored in this app start and the parent role is opened afterwards
- **THEN** nothing starts and Home is shown

#### Scenario: One value in two places

- **WHEN** the parent picks "Connect automatically" in the ⋮ menu of "Grandma's" and then opens Settings › Open at start
- **THEN** it shows "Grandma's" as the automatic connection, and choosing "Don't connect automatically" there clears the mark on the row

### Requirement: Baby kiosk

While monitoring, the baby unit SHALL show a dark kiosk at minimum brightness that locks 30 s after the last touch; only the set-up confirmation and a touch-wake MAY raise it to low brightness (about 10 %), and the status line, the parent-monitoring chip and the marks SHALL stay within the kiosk luminance cap (`connection-status`). Unlocking SHALL need hold-and-slide. The kiosk SHALL never use vibration or haptics, and sound only for a granted talk (`talk-back`).

#### Scenario: Toddler taps the baby phone

- **WHEN** someone taps the locked baby unit
- **THEN** the screen wakes dimly and shows the status, and only hold-and-slide unlocks it

#### Scenario: Parent talks while the kiosk is dark

- **WHEN** a parent talks while the kiosk screen is dark
- **THEN** the dim talk indicator appears and the screen stays at minimum brightness

#### Scenario: Status line at night

- **WHEN** the kiosk has been untouched for 10 minutes while connected
- **THEN** the screen is at minimum brightness and only the dim parent-monitoring chip, the status line and the bar are visible

### Requirement: Settings in Basic and Advanced

The everyday settings SHALL sit in the flat Settings list ("Settings structure"): the noise threshold and hold time, alert output and gain, theme (dark by default), language and, on the baby device, Quiet mode while monitoring. Settings that can break monitoring SHALL live only in Advanced: the signaling URL list (validated as `ws://` or `wss://` URLs), an optional TURN server and the heartbeat interval (5–15 s).

#### Scenario: Invalid server address

- **WHEN** the user enters a signaling URL that is not a `ws://` or `wss://` URL with a host
- **THEN** the URL is rejected with an error and not saved

### Requirement: Settings structure

Settings SHALL be one flat list with at most 2 levels: a Connection block with the project server disclosure, then the rows of the device's role (connections are managed on Home). A row SHALL either open one page that opens no further page or be edited in place, as the field "Name of this device" is. Settings that can break monitoring SHALL stay in Advanced. While monitoring, the status bar SHALL stay on top of every settings page.

#### Scenario: Rows depend on the role

- **WHEN** a parent device opens Settings
- **THEN** the list shows Alerts, Display, Open at start, Name of this device, Check setup, Language, About and Advanced
- **WHEN** a baby device opens Settings
- **THEN** the list shows Sound detection, Quiet mode, Talk-back, Open at start, Name of this device, Check setup, Language, About and Advanced, and no Display row because the baby device is always dark

#### Scenario: Connection block on top

- **WHEN** a device opens Settings with the project server in use
- **THEN** a Connection block above the rows names the project server with "Who runs it?" and points to the "Only same Wi-Fi or my own server" switch in Advanced

#### Scenario: Finding the alarm tone

- **WHEN** the parent opens Settings
- **THEN** the connection alarm tone is an inline list on the Alerts page and the server addresses are under Advanced

#### Scenario: Depth limit

- **WHEN** a test opens every Settings row and every link on its page
- **THEN** no page lies more than 2 levels below the Settings list

### Requirement: Settings closes when monitoring ends

Ending monitoring SHALL close the Settings overlay and show Home, whichever Settings page was open. The next opening of Settings SHALL show the list. Home SHALL have no Open-at-start link; Back from Settings › Open at start SHALL return to the Settings list. Back inside Settings SHALL stay one level up, and the alarm tone SHALL be an inline list on the Alerts page. The same SHALL hold in the browser client for the settings route.

#### Scenario: Monitoring ends under Settings

- **WHEN** the parent is on Settings › Alerts and monitoring stops
- **THEN** Home is shown, and opening Settings later shows the list

#### Scenario: Back after the Open-at-start link

- **WHEN** the parent looks on Home for the Open-at-start link, then opens Settings › Open at start from the gear and presses Back
- **THEN** Home has no such link, and Back shows the Settings list

#### Scenario: Back inside Settings is unchanged

- **WHEN** the parent opens Settings from the gear on Home, then Alerts, and presses Back twice
- **THEN** the Settings list is shown first and Home second

#### Scenario: Alarm tone picker returns to Settings

- **WHEN** the parent picks a tone in the inline list on Settings › Alerts and presses Back
- **THEN** the tone is kept and the Settings list is shown, not Home

#### Scenario: Web monitoring ends under Settings

- **WHEN** the browser parent is on the settings route while monitoring and monitoring stops
- **THEN** the route is Home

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

### Requirement: Default role follows the pairings

The first saved pairing SHALL set the default role. When the last pairing of the default role is forgotten while the other role keeps a pairing, the default role SHALL switch to the other role. A device whose start mode was _Ask every time_ SHALL take, once after the update, its only paired role, otherwise the role it used last, otherwise _Parent unit_.

#### Scenario: Update from Ask every time

- **WHEN** a device with both roles paired, whose start mode was "Ask every time", starts for the first time after the update, and it last ran as baby unit
- **THEN** its default role is _Baby unit_ and it opens on the baby Home

#### Scenario: Update from Ask every time with one paired role

- **WHEN** a device whose start mode was "Ask every time" has only a baby pairing and no record of the role it used last, and starts for the first time after the update
- **THEN** its default role is _Baby unit_ and it opens on the baby Home, not on an empty parent Home

#### Scenario: Default role follows the forget

- **WHEN** both roles are paired, the default role is _Parent unit_, and the user forgets the last parent pairing
- **THEN** the default role becomes _Baby unit_ and the next start opens on the baby Home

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

Home and both monitors SHALL show a gear button at the top right that opens Settings, and it SHALL be the only route into Settings. The parent More sheet SHALL list session actions only (end monitoring, test alarm, rename this connection) and SHALL NOT contain a Settings row; Home SHALL NOT contain a text link to Settings.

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

Advanced SHALL list the signaling servers as rows titled with the server name, a "Default" chip on the project server and a trash icon of at least 48 dp that asks for confirmation before removing the row. The project server row SHALL have no trash icon and SHALL point to the "Only same Wi-Fi or my own server" switch, the one control that turns it off. New entries SHALL keep today's URL check ("Settings in Basic and Advanced").

#### Scenario: Removing a server

- **WHEN** the user taps the trash icon of "relay.example.org" and confirms
- **THEN** the row is gone and the other rows are unchanged

#### Scenario: Project server row cannot be removed

- **WHEN** the user looks at the project server row in the server list
- **THEN** it shows the "Default" chip and no trash icon, and it points to the "Only same Wi-Fi or my own server" switch

### Requirement: Developer entry in dev builds

In debug and dev builds Settings SHALL show Developer as its own main entry; release builds SHALL NOT show it. The About page SHALL NOT repeat the limits text of the setup screen.

#### Scenario: Release build

- **WHEN** a release build opens Settings
- **THEN** there is no Developer entry

#### Scenario: Dev build

- **WHEN** a dev build opens Settings
- **THEN** Developer is a main entry, not a row inside Advanced

### Requirement: Quiet mode explanation

Wherever the baby device's Quiet mode state is shown (Settings › Quiet mode, the parent's "Baby device is in Quiet mode" line on Android and in the browser parent's silence block, the baby touch-wake detail), one line SHALL say: "Calls and messages won't ring or buzz this device." The baby awake screen SHALL keep its existing line and not repeat this one.

#### Scenario: Parent sees Quiet mode

- **WHEN** the baby device is in Quiet mode and the parent looks at the monitor
- **THEN** the meta line says the baby device is in Quiet mode and shows the explanation line

#### Scenario: Awake screen not duplicated

- **WHEN** the baby device shows its awake screen with Quiet mode on
- **THEN** it shows its existing line only, without a second explanation
