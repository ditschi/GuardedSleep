# device-setup Specification

## Purpose

Prepare each phone for its role, baby unit or parent unit, so that monitoring keeps working in the background, and keep the baby unit dark, locked and silent next to the child. Migrated from ADR-009, ADR-010 (amended 2026-10-21), ADR-018 §2 and the device-management and user-interface feature docs, as built on Android.

## Requirements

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

### Requirement: Setup checklist per role

Each role SHALL have one checklist screen, reachable from Settings, whose rows show a state and open the matching system setting. Neither it nor the permission step of the first start SHALL repeat the field "Name of this device"; its one entry is the row in Settings.

#### Scenario: Battery optimisation still on

- **WHEN** the baby unit's app is still battery-optimised
- **THEN** the background row is marked to do and its button opens the system's battery optimisation setting

#### Scenario: Talk-back row on the baby unit

- **WHEN** an adult opens the baby unit's checklist
- **THEN** the talk-back row shows whether parent devices can speak through this device and lets the adult change it

#### Scenario: Name of this device has one entry

- **WHEN** an adult opens the checklist of either role and the permission step of the first start
- **THEN** neither shows the field "Name of this device", and Settings shows it in its row "Name of this device"

#### Scenario: Role chosen after first start

- **WHEN** the user finished the first-start permission screen and chooses a role
- **THEN** the app goes straight to pairing or monitoring without another permission checklist

### Requirement: Baby device check

The baby unit SHALL check its microphone level, battery, the reachability of its mailboxes (at least one reachable, and which ones), permissions and Do Not Disturb access, and show the result as OK, limited or not recommended with plain explanations. The result SHALL NOT block monitoring; the user decides.

#### Scenario: Old phone with a weak battery

- **WHEN** the device check finds a low battery that does not charge
- **THEN** it shows "limited" or "not recommended" with the reason, and monitoring can still start

#### Scenario: No mailbox reachable

- **WHEN** the device check reaches none of the pairing's mailboxes
- **THEN** it shows "not recommended" with the reason that the devices could not find each other again after a disconnection

#### Scenario: Project server reachable

- **WHEN** the device check reaches the project server
- **THEN** the main line says the connection over the internet works, and the server's host name appears only after expanding the details

#### Scenario: Fan running near the threshold

- **WHEN** a fan keeps the room level 3 dB below the threshold during the check
- **THEN** the check shows "limited" and suggests a less sensitive setting or moving the device

### Requirement: Battery safety copy

Baby-unit setup SHALL tell the user not to use phones with swollen or damaged batteries, to place the phone on a stable, non-flammable surface and to follow the manufacturer's charging guidance.

#### Scenario: Setting up the baby unit

- **WHEN** a user sets up a phone as baby unit
- **THEN** the battery safety advice is shown during setup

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

### Requirement: Stopping monitoring on the parent

On the parent unit, "Stop monitoring" SHALL be one visible, outlined button on the monitor itself (not inside the More sheet, and secondary in weight to Listen and the dock tiles), and also a quiet text button at the end of the full-screen connection alerts, and SHALL always ask for confirmation. The baby unit's monitor SHALL show its Stop button directly below its primary Lock action,. Opening or cancelling the confirmation SHALL NOT silence or acknowledge any alert.

#### Scenario: Accidental tap at night

- **WHEN** the parent taps "Stop monitoring" on the monitor
- **THEN** monitoring stops only after the confirmation

#### Scenario: One Stop entry on each monitor

- **WHEN** the parent opens the monitor and then its More sheet, and the baby opens its awake monitor
- **THEN** each monitor shows exactly one "Stop monitoring" button without scrolling or opening a sheet, and the More sheet holds none

#### Scenario: Confirmation over a running alarm (failure)

- **WHEN** the loud alarm sounds and the parent opens the stop confirmation and then taps "Keep monitoring"
- **THEN** the alarm kept sounding the whole time and the alert screen is unchanged

#### Scenario: Baby device stopped on purpose

- **WHEN** the baby device stops monitoring by user action and the parent taps the primary button on the "stopped monitoring" notice
- **THEN** the parent unit stops monitoring and returns to Home

#### Scenario: Baby battery dies (failure)

- **WHEN** the baby device shuts down from an empty battery without sending a stop notice
- **THEN** the parent shows the connection-loss alarm with "I'm checking", offers no button that stops monitoring without confirmation, and keeps escalating

### Requirement: TURN server entry

Advanced settings on Android and web SHALL let the user enter one own TURN server: an address that starts with `turn:` or `turns:` and names a host, with an optional port and `transport=udp` or `transport=tcp`, and a user name and password that are both set or both empty. Both clients SHALL offer it to WebRTC as one ICE server next to the ICE servers of the pairing's relays (`signaling-relay` "Client ICE configuration"), also when the project server supplies its own TURN.

#### Scenario: Incomplete credentials

- **WHEN** the user saves a TURN address with a user name but no password
- **THEN** the entry is rejected with an error and not saved

#### Scenario: Used for the next attempt

- **WHEN** a TURN server is saved and a new attempt starts
- **THEN** the media engine is configured with the relay's ICE servers and the TURN server with its user name and password

### Requirement: TURN credential protection

A saved TURN password SHALL never be shown again, logged, or kept in saved UI state; the screen SHALL only say that a password is saved. Android SHALL store the TURN entry encrypted with an Android Keystore key, separate from the pairing. The web client SHALL keep it in memory only, never in browser storage.

#### Scenario: Password not shown again

- **WHEN** the user opens Advanced after saving a TURN server with a password
- **THEN** the address and user name are shown, and the empty password field says a password is saved

#### Scenario: Keep the saved password

- **WHEN** the user saves the same address and user name with an empty password field
- **THEN** the saved password is kept

#### Scenario: Web reload

- **WHEN** the user reloads the web client after entering a TURN server
- **THEN** no TURN user name or password is found in browser storage

### Requirement: Switching mode

There SHALL be no separate "Switch mode" action: while monitoring is not active, starting a connection of the other role on Home SHALL switch the role. Switching SHALL NOT change the start mode and SHALL NOT delete a pairing. While monitoring is active, including the baby kiosk, no switch SHALL be offered.

#### Scenario: Swap for one night

- **WHEN** a phone whose start mode is _Parent unit_ starts its baby connection "Travel cot" on Home
- **THEN** it monitors as baby unit with that pairing, and the next start without monitoring opens in the parent role again with the parent pairing intact

#### Scenario: Monitoring running

- **WHEN** the parent unit is monitoring
- **THEN** no role or connection switch is shown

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

### Requirement: Leaving the automatic start

After an automatic start the parent unit SHALL offer "Choose another connection", which stops monitoring and shows Home with the saved connections listed. Before the link has verified and at levels 0 and 1 it SHALL be one tap without confirmation; afterwards, and from level 2, it SHALL go through the stop confirmation (`connection-status` "Leaving from the alarm needs confirmation").

#### Scenario: Wrong place

- **WHEN** the default "Home" starts automatically while the parent is travelling and the link is still connecting
- **THEN** one tap on "Choose another connection" stops it and shows Home, where "Travel" can be started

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

### Requirement: Adding a second parent device

While not monitoring, the Android baby unit SHALL offer "Add parent device" in every state; below its cap of saved parent pairings it SHALL show a new invite, and at the cap it SHALL explain the full role instead. While monitoring it SHALL NOT be offered.

#### Scenario: Add the partner's phone

- **WHEN** a baby unit with one saved parent pairing selects "Add parent device"
- **THEN** it shows a new invite, and after the second parent verified both pairings are saved

#### Scenario: Baby device full

- **WHEN** a baby unit with 10 saved parent pairings selects "Add parent device"
- **THEN** it shows no invite, shows "10 of 10 saved" and opens the cap sheet for parent devices

### Requirement: Rename a connection

The Rename button SHALL open a dialog with the current name, a name of 1 to 30 characters after trimming, and "Cancel" and "Save" at equal size. Saving SHALL change only the local name of that saved connection. While monitoring, the monitor's More sheet SHALL offer "Rename this connection", which opens the same dialog for the connection in use.

#### Scenario: Rename from the row

- **WHEN** the parent taps the pencil on "Grandma's", enters "Grandma's house" and taps Save
- **THEN** the row shows "Grandma's house" and nothing starts

#### Scenario: Empty name refused

- **WHEN** the user clears the name field in the rename dialog
- **THEN** Save is disabled and the saved name is unchanged

#### Scenario: Rename the connection in use

- **WHEN** the parent monitors "Nursery", opens the More sheet and taps "Rename this connection", enters "Leo's room" and taps Save
- **THEN** the monitor shows "Leo's room" and monitoring continues without interruption

#### Scenario: Rename entry is only for the connection in use

- **WHEN** the parent opens the More sheet while monitoring "Nursery"
- **THEN** it offers "Rename this connection" for "Nursery" only, and no entry to rename or forget another connection

### Requirement: Name step at the end of pairing

The pairing flow SHALL end, after the pairing is saved and on both roles, with a step that names the other device ("Name the baby device" on the parent unit, "Name the parent device" on the baby unit), shows the stored name and offers "Done"; leaving it unchanged or leaving the screen SHALL keep the stored name.

#### Scenario: Name at the end of pairing

- **WHEN** a pairing has just been saved with the default name "Baby device 2"
- **THEN** the step "Name the baby device" (parent unit) shows "Baby device 2" and Done keeps it, and leaving the screen without Done also keeps it

#### Scenario: Name step on the baby device

- **WHEN** a baby device has just saved a parent device
- **THEN** the step "Name the parent device" is shown before the kiosk lock and keeps the stored name if left unchanged

### Requirement: Connection choice per role

Home SHALL list the saved connections of each role. Tapping a row outside its buttons SHALL start that connection. The row buttons SHALL NOT start monitoring. There SHALL be no sheet, swipe or long-press action on a row. Settings SHALL have no Connections page.

#### Scenario: Travelling

- **WHEN** a parent whose default is "Home – old phone" taps the row "Travel – partner's phone"
- **THEN** monitoring uses that pairing for this session and the next start uses the default again

#### Scenario: Row starts the connection

- **WHEN** the parent taps the row "Grandma's" outside its buttons
- **THEN** monitoring of "Grandma's" starts as before

#### Scenario: Home list ends with the hint and Forget all

- **WHEN** the parent opens Home with 3 saved baby devices
- **THEN** the page ends, after the last role card, with the lost-device hint and "Forget all connections", and Settings has no Connections page

### Requirement: Role cards

Each Home role card SHALL have a header naming this device's role ("As baby device", "As parent device") and, with a connection, a list label naming the rows ("Paired baby devices", "Paired parent devices"). With both roles paired the header SHALL show a switch called "Favourite" that moves the default role; its state SHALL show by shape (filled against outline), not by colour alone. With fewer paired roles no star is shown.

#### Scenario: Single role

- **WHEN** a device has only a baby pairing
- **THEN** Home shows the baby card first with its list, and the parent card below it with only its add button "Add baby device"; neither the favourite star nor an empty-list line is shown, and the button sets that role up

#### Scenario: Role cards

- **WHEN** both roles are paired and the default role is baby
- **THEN** the baby card is first, its star is on, the parent card's star is off, and a tap on the parent star moves the parent card first

#### Scenario: Buttons in the connection row

- **WHEN** a row is shown at normal font scale
- **THEN** the pencil, trash and ⋮ buttons sit on the name line, each at least 48 dp, and the row is at most 72 dp high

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

### Requirement: Last used on every connection

Every connection row and the cap sheet SHALL show when the connection was last used, in days: "Used today", "Used yesterday", "Last used N days ago" or "Never used".

#### Scenario: Last used wording

- **WHEN** the saved connections were last used today, yesterday, 12 days ago and never
- **THEN** their rows show "Used today", "Used yesterday", "Last used 12 days ago" and "Never used"

### Requirement: Add buttons name what they do

Each role card SHALL end with an add button that names the device it adds, in the same style for both roles and in the cap sheet: the parent role "Add baby device" (with a saved one "Add another baby device"), the baby role "Add parent device" (with a saved one "Add another parent device").

#### Scenario: Button labels

- **WHEN** a parent unit with one baby device and a baby unit without any parent device show their Home
- **THEN** the parent role shows "Add another baby device" and the baby role shows "Add parent device"

### Requirement: A full role is explained

The add button of a role SHALL never be hidden for being full. At the role's cap the role card SHALL show the line "N of N saved" under its list and above the add button, and the add button SHALL open a cap sheet instead of pairing; below the cap no count line SHALL be shown.

#### Scenario: A full role is explained

- **WHEN** the parent role has 5 saved connections
- **THEN** the line "5 of 5 saved" sits inside the parent card above its add button

#### Scenario: Four saved

- **WHEN** the parent role has 4 saved connections
- **THEN** no count line is shown and "Add another baby device" opens the scan screen

#### Scenario: Five saved

- **WHEN** the parent role has 5 saved connections and the parent taps "Add another baby device"
- **THEN** the line "5 of 5 saved" is shown above the button and the cap sheet opens instead of the scan screen

### Requirement: Cap sheet

The cap sheet SHALL say how many baby devices (or parent devices) the device already has and that one must be forgotten to add another; on the baby unit it SHALL speak of showing a new code, not of scanning. It SHALL list the saved connections of the role, least recently used first, each with a Forget (trash) button; the trash of the connection in use opens the locked dialog instead. After a forget it SHALL offer the Home "Add another …" button, which starts pairing only when tapped.

#### Scenario: Make room for a new device

- **WHEN** the parent forgets "Travel cot" in the cap sheet through the forget confirmation
- **THEN** the cap sheet shows "Add another baby device" enabled, and the scan screen opens only after the parent taps it

### Requirement: Managing connections while monitoring

While monitoring, the monitor SHALL offer no way to forget any connection; its More sheet SHALL offer only "Rename this connection" for the connection in use. Forgetting a connection means ending monitoring first. The controller SHALL refuse to forget the pairing of an active session.

#### Scenario: No forget offered in the monitor

- **WHEN** the parent opens the More sheet while monitoring "Nursery"
- **THEN** it has no Forget entry

#### Scenario: Controller refuses to forget the connection in use (failure guard)

- **WHEN** a forget of "Nursery" reaches the controller while the parent device monitors "Nursery"
- **THEN** nothing is deleted and "Nursery" still connects without a scan

### Requirement: Forget confirmation

Tapping the Forget (trash) button of a connection that may be forgotten SHALL open one confirmation dialog, and nothing SHALL be forgotten before it is confirmed. The dialog names the connection, acts only on that saved connection, and shows "Keep" and "Forget" side by side with equal size, nothing pre-selected, Forget in the theme error colour and never in the safety colours. There SHALL be no undo after Forget.

#### Scenario: Dialog outdated at confirm (failure)

- **WHEN** the parent opened the forget dialog of "Grandma's", then started monitoring "Grandma's" from a notification, and taps Forget
- **THEN** the controller refuses, "Grandma's" is not forgotten and the dialog closes

#### Scenario: Trash never forgets on the first tap

- **WHEN** the parent taps the trash on "Grandma's", which is not in use
- **THEN** the confirmation "Forget Grandma's?" opens and "Grandma's" is still saved

#### Scenario: Forget the default connection

- **WHEN** the parent forgets "Grandma's" while it is the default connection
- **THEN** the dialog also says "Grandma's won't connect automatically any more."

### Requirement: Forget confirmation text on the parent unit

On the parent unit the forget dialog SHALL say that this device stops using the baby device, that a new code must be scanned to use it again, and that the baby device still knows this device.

#### Scenario: Forget a baby device on the parent

- **WHEN** the parent taps the trash on "Grandma's"
- **THEN** the dialog "Forget Grandma's?" says a new code is needed and that the baby device still knows this device, with equal-size "Keep" and "Forget"

### Requirement: Forget confirmation text on the baby unit

On the baby unit the forget dialog SHALL say that the parent device can no longer listen, that it is not told and only sees that the baby device stopped, and that a new code must be shown to use it again.

#### Scenario: Forget a parent device on the baby

- **WHEN** the user taps the trash on "Dad's phone" on the baby device
- **THEN** the dialog "Forget Dad's phone?" says Dad's phone can no longer listen, is not told and only sees that the baby device stopped, and that a new code must be shown, with equal-size "Keep" and "Forget"

### Requirement: Lost device hint

The end of the Home page, once after the last role card and only when a connection exists, SHALL say "To stop a lost device from listening, forget it on the baby device."

#### Scenario: Looking for how to cut off a lost phone

- **WHEN** the user scrolls to the end of the Home page
- **THEN** the hint "To stop a lost device from listening, forget it on the baby device." is shown

### Requirement: Forget all at the end of the Home list

"Forget all connections" SHALL be at the end of the Home page only, once, under the lost-device hint, and only when a connection exists. One confirmation SHALL name how many baby devices and parent devices are forgotten and say that the other devices still remember this device, with "Keep" and "Forget all" side by side and equal in size, without a press-and-hold step.

#### Scenario: Forget all at the end of the Home list

- **WHEN** Home shows both role cards with saved connections
- **THEN** the lost-device hint and "Forget all connections" appear once, after the last card, and not at all when no connection exists

#### Scenario: Forget all confirmation

- **WHEN** a device with 3 saved baby devices and 2 saved parent devices taps "Forget all connections"
- **THEN** the confirmation says this device forgets 3 baby devices and 2 parent devices, with equal-size "Keep" and "Forget all"

### Requirement: Name of this device

The Settings of both roles SHALL have the one row "Name of this device" that holds the device name sent to the peer, empty by default. The app SHALL NOT read the phone model for a name. It MAY offer the name the user gave the phone in the system settings as a suggestion, stored and sent only after the user taps it. With an empty name nothing SHALL be sent. The setting SHALL say that the name is shown on the other device when a new connection is set up.

#### Scenario: Phone model is never sent

- **WHEN** a parent unit or baby unit that has never set "Name of this device" pairs
- **THEN** the device name it sends is empty and the phone model appears in no message of the session

#### Scenario: The system name is only a suggestion

- **WHEN** the system names the phone "Anna's Pixel" and the user pairs without tapping the suggestion
- **THEN** the field stays empty and the device name sent is empty

#### Scenario: Suggestion confirmed

- **WHEN** the user taps the suggestion "Use “Anna's Pixel”" and pairs
- **THEN** the field holds "Anna's Pixel" and that name is sent as the device name

#### Scenario: No suggestion without a system name

- **WHEN** the system has no device name for the phone
- **THEN** the field offers no suggestion

#### Scenario: Name set by the user

- **WHEN** the parent sets "Name of this device" to "Mum" and pairs a new baby device
- **THEN** the baby device offers "Mum" as the default name of the new connection

#### Scenario: Baby unit sends its name

- **WHEN** the baby unit sets "Name of this device" to "Nursery" and a parent device pairs it
- **THEN** the parent device offers "Nursery" as the default name of the new connection

#### Scenario: Changing the name later

- **WHEN** the parent changes "Name of this device" from "Mum" to "Anna" after pairing
- **THEN** the baby device keeps the connection named "Mum" until its user renames it

#### Scenario: Both roles have the setting

- **WHEN** a baby unit opens Settings
- **THEN** the row "Name of this device" is shown, empty by default

### Requirement: Permissions on first start

On Android, the first start SHALL show one permission screen before the role choice that lists every permission either role can need: the microphone (noise detection on the baby device, talking to the child on the parent device), the camera (scanning the pairing code), notifications, full-screen alerts, Do Not Disturb access and background operation. Each row SHALL show its state and one plain sentence on why it is needed.

#### Scenario: Fresh install

- **WHEN** a user opens the Android app for the first time
- **THEN** the permission screen appears before the role choice and lists the microphone, camera, notifications, full-screen alerts, Do Not Disturb access and background operation, each with a reason

#### Scenario: Web client

- **WHEN** the web client starts for the first time
- **THEN** it shows no first-start permission screen and asks for each permission at first use, because browsers grant per use

#### Scenario: Allow all

- **WHEN** the user taps "Allow all"
- **THEN** the runtime permissions are requested in one sequence, the remaining system settings open one by one, and the user can continue with rows left open

#### Scenario: Everything allowed up front

- **WHEN** the user allowed every permission on the first-start screen and later pairs as parent and presses the talk button
- **THEN** no further permission request appears, neither for the camera on the scan screen nor for the microphone on the first talk

### Requirement: No later permission prompts

After the first-start permission screen, the app SHALL ask for a permission again only when that permission is still missing as its feature is used (skipped, refused or revoked), and then only with the same plain reason as on the first-start screen. When the system no longer shows its permission dialog (repeated refusal), the app SHALL open the app's system settings instead. The baby unit SHALL NOT start monitoring without microphone permission.

#### Scenario: Revoked in system settings

- **WHEN** the user revokes the camera in system settings and later opens the scan screen
- **THEN** the scan screen asks for the camera with the reason "to read the pairing code"

#### Scenario: Microphone refused twice, then baby monitoring starts (failure)

- **WHEN** the user refused the microphone twice and starts monitoring as baby device
- **THEN** monitoring does not start without sound; the app explains why and opens the app's system settings

### Requirement: Baby unit permission gate before connecting

Before the baby unit shows a pairing code or starts monitoring, it SHALL check its permissions. While the microphone permission is missing, it SHALL show a clear warning with the reason and an "Allow" action in place of the code and the start action, and SHALL NOT connect. While background operation or Do Not Disturb access is missing, it SHALL show a visible warning with the reason and a fix action before the start, without blocking it.

#### Scenario: Microphone missing when showing the code (failure)

- **WHEN** the baby unit has no microphone permission and the user opens "Show code"
- **THEN** no code is shown and no connection is made; a warning says the baby device cannot hear the child without the microphone and offers "Allow"

#### Scenario: Microphone allowed from the warning

- **WHEN** the user taps "Allow" on that warning and grants the microphone
- **THEN** the code appears without leaving the screen

#### Scenario: Background operation missing

- **WHEN** the baby unit is still battery-optimised and the user starts monitoring
- **THEN** a warning says monitoring may stop in the background and offers the fix, and monitoring can still start

### Requirement: Baby unit checklist rows

On the baby unit the checklist SHALL have rows for the microphone, background operation (battery optimisation exemption), silence access and a talk-back row that says parent devices can speak through this device, with its switch and volume.

#### Scenario: Baby unit rows

- **WHEN** an adult opens the baby unit's checklist
- **THEN** it has rows for the microphone, background operation, silence access and a talk-back row with its switch and volume

### Requirement: Parent unit checklist rows

On the parent unit the checklist SHALL have rows for notifications, lock-screen and full-screen alerts, Do Not Disturb bypass, the microphone for talking and background operation.

#### Scenario: Setting up the parent unit

- **WHEN** an adult opens the parent unit's checklist
- **THEN** it has rows for notifications, lock-screen and full-screen alerts, Do Not Disturb bypass, the microphone for talking and background operation, each showing its state

### Requirement: Checklist after first-start permissions

On Android, permissions SHALL be requested on the first-start permission screen; the checklist SHALL show what is still missing, with the same plain reason, and SHALL NOT be a mandatory step after the role choice.

#### Scenario: Checklist shows what is still missing

- **WHEN** the user skipped a permission on the first-start screen and opens the checklist
- **THEN** the row shows what is missing with the same plain reason, and the checklist was not a mandatory step after the role choice

### Requirement: Plain reachability wording in the device check

Reachability SHALL be described by what it means for the user ("Connection over the internet: works" or "doesn't work") without a host name in the main line; the host names SHALL stay available in an expandable detail line.

#### Scenario: Reachability in plain words

- **WHEN** the device check reaches or does not reach the pairing's mailboxes
- **THEN** the main line says "Connection over the internet: works" or "doesn't work" without a host name, and the host names appear in an expandable detail line

### Requirement: Background sound warning in the device check

When the room's steady level is within about 6 dB of the threshold, the check SHALL say that the current sensitivity may raise alerts for the room's background sound.

#### Scenario: Steady level near the threshold

- **WHEN** the room's steady level is within about 6 dB of the threshold during the check
- **THEN** the check says that the current sensitivity may raise alerts for the room's background sound

### Requirement: Stop button on the deliberate-stop notice

The one exception to the confirmation is the notice that the baby unit stopped on purpose (`link-supervision` "Acknowledging a deliberate stop"): its primary button SHALL say that it also stops monitoring on this device and SHALL stop it without a second confirmation.

#### Scenario: Primary button on the deliberate-stop notice

- **WHEN** the parent sees the notice that the baby unit stopped on purpose
- **THEN** its primary button says that it also stops monitoring on this device and stops it without a second confirmation

### Requirement: Equal-weight stop confirmation

The parent's stop confirmation SHALL show "Keep monitoring" and "Stop monitoring" side by side with equal size, or stacked with equal size when the text does not fit; neither SHALL be the filled default, and "Stop monitoring" SHALL use the theme's error colour, never the safety colours.

#### Scenario: Parent means to stop

- **WHEN** the parent opens the stop confirmation
- **THEN** "Keep monitoring" and "Stop monitoring" are the same size and neither is pre-selected as the default

#### Scenario: Large text (failure guard)

- **WHEN** the font scale is 200 % and the buttons no longer fit side by side
- **THEN** they are stacked at equal width and both stay fully readable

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

Home and both monitors SHALL show a gear button at the top right that opens Settings, and it SHALL be the only route into Settings. The parent More sheet SHALL list session actions only (rename this connection, let another parent device join and, on the web client, the test alarm; the Android test alarm button is in Settings › Alerts) and SHALL NOT contain a Settings row; Home SHALL NOT contain a text link to Settings.

#### Scenario: Gear on the monitor

- **WHEN** the parent opens the monitor and taps the gear
- **THEN** Settings opens with the status bar on top, and Back returns to the monitor

#### Scenario: More sheet without Settings

- **WHEN** the parent opens the More sheet while monitoring
- **THEN** it holds the session actions rename this connection and let another parent device join (and, on the web client, the test alarm), no Stop monitoring and no Settings row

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

### Requirement: Forgetting a parent device that is not connected

After kiosk unlock, the baby unit SHALL allow renaming any saved parent device at any time through its unlocked parent list, and SHALL NOT add a menu to the kiosk screen. It SHALL allow forgetting a parent device whenever that parent device is not connected, also while monitoring. For a connected parent device the sheet SHALL say "Connected now. You can forget it when it is not connected." instead of Forget.

#### Scenario: Forget a parent while the baby device is not monitoring

- **WHEN** the baby device is not monitoring and the user forgets parent B
- **THEN** B's pairing and key are deleted and parent A stays saved

#### Scenario: Forget a parent that is not connected during the night

- **WHEN** the baby device monitors with parent A connected and the user forgets parent B, which is saved but not connected, after kiosk unlock
- **THEN** B's pairing and key are deleted and A keeps listening without interruption

#### Scenario: Connected parent cannot be forgotten

- **WHEN** the user opens the sheet of parent A while A is connected
- **THEN** the sheet shows "Connected now. You can forget it when it is not connected." and no Forget

#### Scenario: Rename on the baby device

- **WHEN** the user renames the connected parent A in the unlocked parent list
- **THEN** the new name is shown and A keeps listening

#### Scenario: Forgotten parent can no longer connect (failure)

- **WHEN** parent B, forgotten on the baby device, starts monitoring again
- **THEN** the baby device never accepts B, and B never shows "Connected" for it: B escalates as a lost connection only if it was connected since its start, otherwise it warns quietly that it is not connected, and its troubleshooter lists the step for a forgotten connection

### Requirement: Advanced-only settings

Settings that can break monitoring SHALL live only in Advanced: "Only same Wi-Fi or my own server", own signaling relay URLs (validated as `wss://` URLs with a host), an optional own TURN server and the heartbeat interval (5–10 s).

#### Scenario: Risky settings only in Advanced

- **WHEN** the user opens Basic settings
- **THEN** it shows none of "Only same Wi-Fi or my own server", own relay URLs, an own TURN server or the heartbeat interval, which live only in Advanced

### Requirement: Local connection diagnostics

A local diagnostics view SHALL show the connection type of the last attempt (direct on the LAN, direct over the internet, or relayed through TURN) and SHALL never send it anywhere.

#### Scenario: Diagnostics stay on the device

- **WHEN** a parent opens the diagnostics view after an attempt
- **THEN** it shows whether the last attempt was direct on the LAN, direct over the internet or relayed through TURN, and sends nothing anywhere

### Requirement: Manager switch in the baby's parent list

The unlocked parent list on the baby device SHALL show, for each saved parent device, a switch "May manage this baby device" with the line "This device can remove parent devices that are not connected." The switch SHALL work while monitoring, and a change SHALL take effect at once. The device with the permission SHALL show a "Manager" label. The existing rule that a connected parent cannot be forgotten on the baby device is unchanged.

#### Scenario: Switch while monitoring

- **WHEN** the user turns the switch on for Dad's phone after kiosk unlock during a night session
- **THEN** Dad keeps listening and gains "Manage places"

#### Scenario: Label

- **WHEN** the parent list shows Mum's phone with the permission on
- **THEN** it shows the label "Manager" next to the name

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

### Requirement: Window setting in Advanced

The baby unit's Advanced settings SHALL offer the window (choices 10, 20, 30, 45 and 60 seconds, only values of at least twice the hold time, the exact stored value kept), and the parent's Sensitivity control SHALL offer the same under "More", without a warning chip. Test ids SHALL start with `gate_window_`. Copy SHALL live only in `locales/*.json`, none of the new keys `critical`. A web baby SHALL store no window.

#### Scenario: Default shown

- **WHEN** a user opens Advanced on a fresh baby unit
- **THEN** the window shows 20 seconds

#### Scenario: Choices limited by the hold time

- **WHEN** the hold time is 15 seconds
- **THEN** only 30, 45 and 60 seconds are offered

#### Scenario: Hold raised moves the window

- **WHEN** the window is 20 seconds and the user raises the hold time to 15 seconds
- **THEN** the window row shows 30 seconds

#### Scenario: Parent changes the window

- **WHEN** a parent picks 10 seconds under "More" and the baby applies it
- **THEN** the control shows 10 seconds as applied, and a failed request shows the failed state with the old value

#### Scenario: Web baby stores nothing

- **WHEN** a web baby changes the window and the page is reloaded
- **THEN** the window is the default again and nothing is stored

### Requirement: Window copy in plain words

The row SHALL ask in plain words and SHALL NOT use the words "window" or "hold": the label is "Add up sound within how many seconds" and the hint is "Sound that adds up to the alarm time within this many seconds raises an alert". The "More" row and the Advanced row SHALL have their own copy keys.

#### Scenario: Plain copy

- **WHEN** a user reads the window row
- **THEN** it asks "within how many seconds" and shows neither the word "window" nor "hold"

### Requirement: Window for old babies and after a reset

For an old baby (a status without `noise_window_ms`) the parent SHALL show no window row. Reset all parents SHALL return every link's window to the baby's default, and a parent with a window that differs from it SHALL show the "Own setting" chip.

#### Scenario: Old baby shows no window row

- **WHEN** the connected baby sends a status without `noise_window_ms`
- **THEN** the parent's "More" area shows no window row and sends no window

#### Scenario: Reset all parents returns the window

- **WHEN** the baby resets all parents and one parent had its own window
- **THEN** every link's window returns to the baby's default and the "Own setting" chip goes away

#### Scenario: Own setting chip for a window

- **WHEN** a parent has a window that differs from the baby's default
- **THEN** that parent shows the "Own setting" chip

### Requirement: Kiosk during a baby-unit invite

As the one exception to the 30 s lock of "Baby kiosk": while the code or the confirmation of a baby-unit invite (`parent-invite`) is in front, the kiosk SHALL NOT lock by itself and SHALL show at low brightness (about 10 %), raised only by the user's tap on "Make code brighter". When the invite ends in any way, the kiosk brightness SHALL be restored and the 30 s lock SHALL run again. The invite SHALL make no sound and no vibration.

#### Scenario: Code on screen for a minute

- **WHEN** the baby unit shows an invite code at 19:30:00 and nobody touches it until 19:31:00
- **THEN** the kiosk has not locked and the code is still shown at about 10 % brightness

#### Scenario: Brightness restored after the invite

- **WHEN** the user tapped "Make code brighter" and the invite ends by "Add", "Not this device", "Cancel", a timeout or a lock
- **THEN** the screen is back at the kiosk brightness, and the kiosk locks 30 s after the last touch

#### Scenario: Silent invite (failure guard)

- **WHEN** a device scans the code, the confirmation appears, and the user taps "Add"
- **THEN** the baby unit makes no sound and no vibration

### Requirement: Baby kiosk over the system lock screen

While the baby monitors, the kiosk SHALL also show over the system lock screen (`lock-screen-status`), with the same brightness, silence and hold-and-slide rules as "Baby kiosk". There it SHALL show the number of connected parents instead of a parent device name. After monitoring stops, the phone SHALL show the system lock screen.

#### Scenario: Kiosk over the system lock screen

- **WHEN** the baby phone's screen timed out and the system lock engaged at 20:30, and a parent taps the power key at 22:00
- **THEN** the dark kiosk shows at minimum brightness with "Listening", "2 parents connected" and "64 % · charging", not the system lock screen

#### Scenario: Stopped baby shows the system lock screen

- **WHEN** monitoring on the baby phone was stopped and the phone wakes
- **THEN** the system lock screen shows, not the kiosk

#### Scenario: Kiosk over the lock screen stays silent and dim

- **WHEN** the kiosk shows over the system lock screen
- **THEN** it never vibrates and stays at minimum brightness, as the kiosk does today
