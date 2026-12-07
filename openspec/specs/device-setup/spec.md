# device-setup Specification

## Purpose

Prepare each phone for its role, baby unit or parent unit, so that monitoring keeps working in the background, and keep the baby unit dark, locked and silent next to the child. Migrated from ADR-009, ADR-010 (amended 2026-10-21), ADR-018 §2 and the device-management and user-interface feature docs, as built on Android.

## Requirements

### Requirement: Role choice

The role, baby unit or parent unit, SHALL be chosen per session. On the first start, with no pairing in either role, the app SHALL show two large choices. After that, Home SHALL show both roles, each with its saved connections, and starting a connection SHALL choose its role. A device SHALL have exactly one role at a time and SHALL keep the pairing of each role; a role SHALL never be changed remotely.

#### Scenario: First start

- **WHEN** the app starts for the first time with no pairing in either role
- **THEN** it shows the two large choices "Baby device" and "Parent device", without "Use as default"

#### Scenario: Returning user

- **WHEN** the app opens on Home on a device with a parent pairing "Nursery" and a baby pairing "Travel cot"
- **THEN** Home shows both role headers with their connections, and Start on "Travel cot" starts the baby unit with that pairing

#### Scenario: Update from a single-role install

- **WHEN** a device that chose a role before this change starts for the first time after the update
- **THEN** its start mode is that role and its pairing belongs to that role

### Requirement: Start mode

Settings › This device › Open at start SHALL offer _Ask every time_ (default), _Baby unit_ and _Parent unit_; there SHALL be no "Use as default" on the first-start choices. With _Ask every time_ and monitoring not active, the app SHALL open on Home. With a role and monitoring not active, it SHALL open in that role, where the automatic start applies to the parent. When it starts with monitoring active, it SHALL resume the running role.

#### Scenario: Start without a default

- **WHEN** the app starts on a device whose start mode is _Ask every time_ and monitoring is not active
- **THEN** it shows Home with both roles

#### Scenario: Second start

- **WHEN** the app starts on a device whose start mode is _Parent unit_, with no parent default connection and monitoring not active
- **THEN** it opens in the parent role on Home without asking

#### Scenario: Restart during monitoring

- **WHEN** the process restarts while the baby unit is monitoring and the start mode is _Parent unit_
- **THEN** the app resumes as baby unit

### Requirement: Setup checklist per role

Each role SHALL have one checklist screen whose rows show a state and open the matching system setting: on the baby unit the microphone, background operation (battery optimisation exemption), silence access and a talk-back row that says parent devices can speak through this device, with its switch and volume; on the parent unit notifications, lock-screen and full-screen alerts, Do Not Disturb bypass and background operation. Permissions SHALL be requested only when needed, with a plain reason.

#### Scenario: Battery optimisation still on

- **WHEN** the baby unit's app is still battery-optimised
- **THEN** the background row is marked to do and its button opens the system's battery optimisation setting

#### Scenario: Talk-back row on the baby unit

- **WHEN** an adult goes through the baby unit's checklist
- **THEN** the talk-back row shows whether parent devices can speak through this device and lets the adult change it

### Requirement: Baby device check

The baby unit SHALL check its microphone level, battery, signaling reachability, permissions and Do Not Disturb access, and show the result as OK, limited or not recommended with plain explanations. The result SHALL NOT block monitoring; the user decides.

#### Scenario: Old phone with a weak battery

- **WHEN** the device check finds a low battery that does not charge
- **THEN** it shows "limited" or "not recommended" with the reason, and monitoring can still start

### Requirement: Battery safety copy

Baby-unit setup SHALL tell the user not to use phones with swollen or damaged batteries, to place the phone on a stable, non-flammable surface and to follow the manufacturer's charging guidance.

#### Scenario: Setting up the baby unit

- **WHEN** a user sets up a phone as baby unit
- **THEN** the battery safety advice is shown during setup

### Requirement: Baby kiosk

While monitoring, the baby unit SHALL show a dark kiosk at minimum brightness that locks 30 s after the last touch; only the set-up confirmation and a touch-wake MAY raise it to low brightness (about 10 %), and the status line and marks SHALL stay within the kiosk luminance cap (`connection-status`). Unlocking SHALL need hold-and-slide. The kiosk SHALL never use vibration or haptics, and sound only for a granted talk (`talk-back`).

#### Scenario: Toddler taps the baby phone

- **WHEN** someone taps the locked baby unit
- **THEN** the screen wakes dimly and shows the status, and only hold-and-slide unlocks it

#### Scenario: Parent talks while the kiosk is dark

- **WHEN** a parent talks while the kiosk screen is dark
- **THEN** the dim talk indicator appears and the screen stays at minimum brightness

#### Scenario: Status line at night

- **WHEN** the kiosk has been untouched for 10 minutes while connected
- **THEN** the screen is at minimum brightness and only the dim status line and the short bar are visible

### Requirement: Settings in Basic and Advanced

Basic settings SHALL contain the noise threshold and hold time, alert output and gain, theme (dark by default), language and, on the baby unit, silencing the phone while monitoring. Settings that can break monitoring SHALL live only in Advanced: the signaling URL list (validated as `ws://` or `wss://` URLs), an optional TURN server and the heartbeat interval (5–15 s).

#### Scenario: Invalid server address

- **WHEN** the user enters a signaling URL that is not a `ws://` or `wss://` URL with a host
- **THEN** the URL is rejected with an error and not saved

### Requirement: Stopping monitoring on the parent

On the parent unit, "Stop monitoring" SHALL be reachable from the monitor's More sheet, set apart from the other actions, and as a quiet text button at the end of the full-screen connection alerts, and SHALL always ask for confirmation. Opening or cancelling the confirmation SHALL NOT silence or acknowledge any alert.

#### Scenario: Accidental tap at night

- **WHEN** the parent opens the More sheet and taps "Stop monitoring"
- **THEN** monitoring stops only after the confirmation

#### Scenario: Confirmation over a running alarm (failure)

- **WHEN** the loud alarm sounds and the parent opens the stop confirmation and then taps "Keep monitoring"
- **THEN** the alarm kept sounding the whole time and the alert screen is unchanged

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

"Set up new devices" on Home SHALL lead to the parent scan screen whenever fewer than the cap of parent pairings are saved, asking for the camera permission there. With no saved parent pairing, choosing "Parent device" on the first start and finishing the parent setup checklist SHALL open the scan screen directly; cancelling it SHALL return to Home with "Set up new devices" and SHALL NOT reopen the scan screen until Home is entered again.

#### Scenario: First parent start

- **WHEN** a parent with no saved pairing finishes the setup checklist
- **THEN** the scan screen opens and the camera permission is requested

#### Scenario: Scanning cancelled

- **WHEN** the parent cancels the scan screen with no saved pairing
- **THEN** Home is shown and "Set up new devices" opens the scan screen again

### Requirement: Automatic start with the default connection

On the parent unit the default connection SHALL be a user choice, independent of the start mode, set and removed in Settings › This device › Open at start; a new pairing SHALL NOT become the default by itself. When the app opens in the parent role, unless the baby unit monitored or showed an invite before in this app start, a saved default SHALL start monitoring, at most once per app start; without one, Home SHALL be shown.

#### Scenario: Default marked

- **WHEN** the app opens in the parent role and "Home" is the default connection
- **THEN** monitoring starts with "Home" without a tap

#### Scenario: Stopped after the automatic start

- **WHEN** the parent stops monitoring after an automatic start
- **THEN** Home is shown and monitoring does not start again until the next app start

#### Scenario: No default

- **WHEN** the app opens in the parent role with two saved connections and no default
- **THEN** Home shows the connections and "Set up new devices", and nothing starts

#### Scenario: Default role baby, switching to parent

- **WHEN** the start mode is _Baby unit_, "Home" is the parent default connection, and right after opening the app the user goes back to Home and taps Start on "Home"
- **THEN** monitoring starts with "Home" with that one tap

#### Scenario: Baby used first

- **WHEN** the baby unit monitored in this app start and the parent role is opened afterwards
- **THEN** nothing starts and Home is shown

### Requirement: Leaving the automatic start

After an automatic start the parent unit SHALL offer "Choose another connection", which stops monitoring and shows Home with the saved connections listed. Before the link has verified and at levels 0 and 1 it SHALL be one tap without confirmation; afterwards, and from level 2, it SHALL go through the stop confirmation (`connection-status` "Leaving from the alarm needs confirmation").

#### Scenario: Wrong place

- **WHEN** the default "Home" starts automatically while the parent is travelling and the link is still connecting
- **THEN** one tap on "Choose another connection" stops it and shows Home, where "Travel" can be started

### Requirement: Settings structure

Settings SHALL have two groups: "Connections" (the saved connections per role, with rename and forget) and "This device", whose rows depend on the device's role. Settings that can break monitoring SHALL stay in Advanced. While monitoring, the status bar SHALL stay on top of every settings page.

#### Scenario: Rows depend on the role

- **WHEN** a parent device opens Settings
- **THEN** This device lists Alerts, Display, Open at start, Check setup, Language, About and Advanced
- **WHEN** a baby device opens Settings
- **THEN** This device lists Sound detection, Quiet mode, Talk-back, Open at start, Check setup, Language, About and Advanced, and no Display row because the baby device is always dark

#### Scenario: Finding the alarm tone

- **WHEN** the parent opens Settings
- **THEN** the connection alarm tone is under This device › Alerts and the server addresses are under This device › Advanced

### Requirement: Connections read-only while monitoring

While monitoring, Settings › Connections SHALL show the saved connections without rename, forget or default actions, mark the one in use with a dot and words, and say "Stop monitoring to change connections". The monitor SHALL offer no way to switch the connection.

#### Scenario: Trying to rename during the night

- **WHEN** the parent opens Settings › Connections while monitoring
- **THEN** the rows cannot be edited and the note says to stop monitoring first

### Requirement: Settings closes when monitoring ends

Ending monitoring SHALL close the Settings overlay and show Home, whichever Settings page was open. The next opening of Settings SHALL show the overview. Back after the Open-at-start link on Home SHALL return to Home. Back inside Settings SHALL stay one level up, and Back from the alarm tone picker SHALL return to Settings. The same SHALL hold in the browser client for the settings route.

#### Scenario: Monitoring ends under Settings

- **WHEN** the parent is on Settings > Connections and monitoring stops
- **THEN** Home is shown, and opening Settings later shows the overview

#### Scenario: Back after the Open-at-start link

- **WHEN** the parent taps the Open-at-start line on Home and then Back
- **THEN** Home is shown, not the Settings overview

#### Scenario: Back inside Settings is unchanged

- **WHEN** the parent opens Settings from the gear, then Connections, and presses Back twice
- **THEN** the overview is shown first and Home second

#### Scenario: Alarm tone picker returns to Settings

- **WHEN** the parent opens the alarm tone picker from Settings and presses Back
- **THEN** the Settings overview is shown

#### Scenario: Web monitoring ends under Settings

- **WHEN** the browser parent is on the settings route while monitoring and monitoring stops
- **THEN** the route is Home
