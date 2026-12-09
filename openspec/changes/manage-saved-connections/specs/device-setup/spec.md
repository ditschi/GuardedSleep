# Spec Delta

## MODIFIED Requirements

### Requirement: Settings structure

Settings SHALL have one group, "This device", whose rows depend on the device's role; saved connections are managed on Home, not in Settings. Settings that can break monitoring SHALL stay in Advanced. While monitoring, the status bar SHALL stay on top of every settings page.

#### Scenario: Rows depend on the role

- **WHEN** a parent device opens Settings
- **THEN** This device lists Alerts, Display, Open at start, Name of this device, Check setup, Language, About and Advanced, and there is no Connections group
- **WHEN** a baby device opens Settings
- **THEN** This device lists Sound detection, Quiet mode, Talk-back, Open at start, Name of this device, Check setup, Language, About and Advanced, and no Display row because the baby device is always dark

#### Scenario: Finding the alarm tone

- **WHEN** the parent opens Settings
- **THEN** the connection alarm tone is under This device › Alerts and the server addresses are under This device › Advanced

## REMOVED Requirements

### Requirement: Connections read-only while monitoring

**Reason**: Superseded by "Managing connections while monitoring": connections that are not in use can be managed during a night, and only the connection in use is locked (owner, 2026-12-02).
**Migration**: Settings › Connections is removed. Home is shown only while not monitoring; the monitor offers no way to switch the connection and none to forget one.

## ADDED Requirements

### Requirement: Adding a second parent device

While not monitoring, the Android baby unit SHALL offer "Set up new connection to parent" in every state; below its cap of saved parent pairings it SHALL show a new invite, and at the cap it SHALL explain the full role instead. While monitoring it SHALL NOT be offered.

#### Scenario: Add the partner's phone

- **WHEN** a baby unit with one saved parent pairing selects "Set up new connection to parent"
- **THEN** it shows a new invite, and after the second parent verified both pairings are saved

#### Scenario: Baby device full

- **WHEN** a baby unit with 2 saved parent pairings selects "Set up new connection to parent"
- **THEN** it shows no invite, shows "2 of 2 saved" and opens the cap sheet for parent devices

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

The pairing flow SHALL end, after the pairing is saved and on both roles, with a step "Name this device" that shows the stored name and offers "Done"; leaving it unchanged or leaving the screen SHALL keep the stored name.

#### Scenario: Name at the end of pairing

- **WHEN** a pairing has just been saved with the default name "Baby device 2"
- **THEN** the step "Name this device" shows "Baby device 2" and Done keeps it, and leaving the screen without Done also keeps it

#### Scenario: Name step on the baby device

- **WHEN** a baby device has just saved a parent device
- **THEN** the step "Name this device" is shown before the kiosk lock and keeps the stored name if left unchanged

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
- **THEN** the list ends with the lost-device hint and "Forget all connections", and Settings has no Connections page

### Requirement: Buttons in the connection row

Every Home row SHALL show a Rename (pencil) button and a Forget (trash) button directly in the row, each a separate button of at least 48 × 48 dp with a label that names the connection; neither SHALL be hidden in a menu. On the parent role every row SHALL also have a "More" button (⋮) whose menu holds only "Connect automatically"; baby rows SHALL have no such button.

#### Scenario: Rename and forget are visible in the row

- **WHEN** the parent role has 3 saved connections and Home is shown
- **THEN** each row shows its name, a last-used line, a Start pill, a pencil, a trash and a ⋮ button, and nothing is started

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

The parent unit's add button SHALL read "Connect to a new baby device" and the baby unit's add button SHALL read "Set up new connection to parent".

#### Scenario: Button labels

- **WHEN** a parent unit and a baby unit show their Home
- **THEN** the parent shows "Connect to a new baby device" and the baby shows "Set up new connection to parent"

### Requirement: A full role is explained

The add button of a role SHALL never be hidden for being full. At the role's cap the role SHALL show the line "N of N saved" under its list, and the add button SHALL open a cap sheet instead of pairing; below the cap no count line SHALL be shown.

#### Scenario: Four saved

- **WHEN** the parent role has 4 saved connections
- **THEN** no count line is shown and "Connect to a new baby device" opens the scan screen

#### Scenario: Five saved

- **WHEN** the parent role has 5 saved connections and the parent taps "Connect to a new baby device"
- **THEN** the line "5 of 5 saved" is shown and the cap sheet opens instead of the scan screen

### Requirement: Cap sheet

The cap sheet SHALL say how many baby devices (or parent devices) the device already has and that one must be forgotten to add another; on the baby unit it SHALL speak of showing a new code, not of scanning. It SHALL list the saved connections of the role, least recently used first, with its Forget (trash) button on each row; the trash of the connection in use opens the locked dialog instead of a confirmation. After a forget it SHALL offer the add action, which starts pairing only when tapped.

#### Scenario: Make room for a new device

- **WHEN** the parent forgets "Travel cot" in the cap sheet through the forget confirmation
- **THEN** the cap sheet shows "Connect to a new baby device" enabled, and the scan screen opens only after the parent taps it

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

The end of the Home connection list of each role SHALL say "To stop a lost device from listening, forget it on the baby device."

#### Scenario: Looking for how to cut off a lost phone

- **WHEN** the user scrolls to the end of the Home connection list
- **THEN** the hint "To stop a lost device from listening, forget it on the baby device." is shown

### Requirement: Forget all at the end of the Home list

"Forget all connections" SHALL be at the end of the Home connection list only, under the lost-device hint. One confirmation SHALL name how many baby devices and parent devices are forgotten and say that the other devices still remember this device, with "Keep" and "Forget all" side by side and equal in size, without a press-and-hold step.

#### Scenario: Forget all confirmation

- **WHEN** a device with 3 saved baby devices and 2 saved parent devices taps "Forget all connections"
- **THEN** the confirmation says this device forgets 3 baby devices and 2 parent devices, with equal-size "Keep" and "Forget all"

### Requirement: Forgetting a parent device on the baby unit

After kiosk unlock, the baby unit SHALL allow renaming any saved parent device at any time through its unlocked parent list, and SHALL NOT add a menu to the kiosk screen. It SHALL allow forgetting a parent device only while it is not monitoring, where monitoring lasts from Start until Stop, including starting, recovering and paused alerts; while monitoring its Forget button SHALL open a dialog saying "Stop monitoring to forget a parent device." with "Close" instead of the confirmation.

#### Scenario: Forget a parent while the baby device is not monitoring

- **WHEN** the baby device is not monitoring and the user forgets parent B
- **THEN** B's pairing and key are deleted and parent A stays saved

#### Scenario: No forget while monitoring

- **WHEN** the baby device monitors and the user taps the trash on any parent device after kiosk unlock
- **THEN** the dialog "Stop monitoring to forget a parent device." opens and no parent device is forgotten

#### Scenario: Rename on the baby device

- **WHEN** the user renames the connected parent A in the unlocked parent list
- **THEN** the new name is shown and A keeps listening

#### Scenario: Forgotten parent can no longer connect (failure)

- **WHEN** the baby device stopped, forgot parent B and monitors again with parent A, and B starts monitoring again later
- **THEN** the baby device never accepts B, and B never shows "Connected" for it: it warns that it is not connected and its troubleshooter lists the step for a forgotten connection

### Requirement: Name of this device

The Settings of both roles SHALL have a row "Name of this device" that holds the device name sent to the peer, empty by default. The app SHALL NOT use the phone model or any other system name as the device name. With an empty name nothing SHALL be sent. The setting SHALL say that the name is shown on the other device when a new connection is set up.

#### Scenario: Phone model is never sent

- **WHEN** a parent unit or baby unit that has never set "Name of this device" pairs
- **THEN** the device name it sends is empty and the phone model appears in no message of the session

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
