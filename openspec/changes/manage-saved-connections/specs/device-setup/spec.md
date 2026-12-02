# Spec Delta

## MODIFIED Requirements

### Requirement: Connection choice per role

Home and Settings › Connections SHALL list the saved connections of each role. Tapping a row SHALL start that connection. Every row SHALL have a separate "More" button that opens one connection sheet with Rename, "Connect automatically" (parent role only) and Forget. The sheet SHALL NOT start monitoring. There SHALL be no swipe or long-press action on a row.

#### Scenario: Travelling

- **WHEN** a parent whose default is "Home – old phone" taps the row "Travel – partner's phone"
- **THEN** monitoring uses that pairing for this session and the next start uses the default again

#### Scenario: Managing a connection from Home

- **WHEN** the parent role has 3 saved connections and the parent taps "More" on "Grandma's"
- **THEN** a sheet opens with Rename, Connect automatically, "Forget this baby device…" and Close, and nothing starts

#### Scenario: Row starts the connection

- **WHEN** the parent taps the row "Grandma's" outside its "More" button
- **THEN** monitoring of "Grandma's" starts as before

#### Scenario: Same sheet in Settings

- **WHEN** the parent opens Settings › Connections and taps "More" on "Grandma's"
- **THEN** the same connection sheet opens as on Home

#### Scenario: Sheet on the baby device

- **WHEN** the user taps "More" on a parent device row on the baby device
- **THEN** the sheet offers Rename and "Forget this parent device…", and no "Connect automatically"

### Requirement: Adding a second parent device

While not monitoring, the Android baby unit SHALL offer "Add parent device" in every state; with fewer than 5 saved parent pairings it SHALL show a new invite, and with 5 it SHALL explain the full role instead. While monitoring it SHALL NOT be offered.

#### Scenario: Add the partner's phone

- **WHEN** a baby unit with one saved parent pairing selects "Add parent device"
- **THEN** it shows a new invite, and after the second parent verified both pairings are saved

#### Scenario: Baby device full

- **WHEN** a baby unit with 5 saved parent pairings selects "Add parent device"
- **THEN** it shows no invite and opens the cap sheet for parent devices

## REMOVED Requirements

### Requirement: Connections read-only while monitoring

**Reason**: Superseded by "Managing connections while monitoring": connections that are not in use can be managed during a night, and only the connection in use is locked (owner, 2026-12-02).
**Migration**: Settings › Connections stays reachable while monitoring; the connection in use shows "In use now. Stop monitoring to forget it." The monitor still offers no way to switch the connection.

## ADDED Requirements

### Requirement: Last used on every connection

Every connection row, the connection sheet and the cap sheet SHALL show when the connection was last used, in days: "Used today", "Used yesterday", "Last used N days ago" or "Never used".

#### Scenario: Last used wording

- **WHEN** the saved connections were last used today, yesterday, 12 days ago and never
- **THEN** their rows show "Used today", "Used yesterday", "Last used 12 days ago" and "Never used"

### Requirement: A full role is explained

The add button of a role SHALL never be hidden for being full. With 5 saved connections the role SHALL show the line "5 of 5 saved" under its list, and the add button SHALL open a cap sheet instead of pairing; with fewer than 5 no count line SHALL be shown.

#### Scenario: Four saved

- **WHEN** the parent role has 4 saved connections
- **THEN** no count line is shown and "Set up new devices" opens the scan screen

#### Scenario: Five saved

- **WHEN** the parent role has 5 saved connections and the parent taps "Set up new devices"
- **THEN** the line "5 of 5 saved" is shown and the cap sheet opens instead of the scan screen

### Requirement: Cap sheet

The cap sheet SHALL say that the device already has 5 baby devices (or parent devices) and that one must be forgotten to add another. It SHALL list the saved connections of the role, least recently used first, with Forget on each except the connection in use. After a forget it SHALL offer the add action, which starts pairing only when tapped.

#### Scenario: Make room for a new device

- **WHEN** the parent forgets "Travel cot" in the cap sheet through the forget confirmation
- **THEN** the cap sheet shows "Set up new devices" enabled, and the scan screen opens only after the parent taps it

### Requirement: Managing connections while monitoring

While monitoring, Settings › Connections SHALL stay reachable. On the parent unit, connections that are not in use SHALL keep Rename, Connect automatically and Forget. The connection in use SHALL keep Rename and Connect automatically and, instead of Forget, say "In use now. Stop monitoring to forget it." with a Stop action that opens the stop confirmation. No action in the sheet SHALL stop monitoring without that confirmation.

#### Scenario: Clean up during the night

- **WHEN** the parent monitors "Nursery" and renames and then forgets "Grandma's"
- **THEN** both take effect and monitoring of "Nursery" continues without interruption

#### Scenario: Connection in use is locked

- **WHEN** the parent monitors "Nursery" and opens its connection sheet
- **THEN** Forget is replaced by "In use now. Stop monitoring to forget it." and a Stop action

#### Scenario: Stop from the sheet asks first (failure)

- **WHEN** the parent taps Stop in the sheet of the connection in use
- **THEN** the stop confirmation opens; monitoring stops only after it is confirmed, and then the same connection sheet reopens on Home

### Requirement: Forget confirmation

Every forget SHALL be confirmed in one dialog that names the connection, says the device stops using it and needs a new code to use it again, and says the other device still knows this device. It SHALL show "Keep" and "Forget" side by side with equal size, nothing pre-selected, Forget in the theme error colour and never in the safety colours. There SHALL be no undo after Forget.

#### Scenario: Forget a baby device on the parent

- **WHEN** the parent taps "Forget this baby device…" on "Grandma's"
- **THEN** the dialog "Forget Grandma's?" says a new code is needed and that the baby device still knows this device, with equal-size "Keep" and "Forget"

#### Scenario: Forget the default connection

- **WHEN** the parent forgets "Grandma's" while it is the default connection
- **THEN** the dialog also says "Grandma's won't connect automatically any more."

### Requirement: Lost device hint

Settings › Connections SHALL say "To stop a lost device from listening, forget it on the baby device."

#### Scenario: Looking for how to cut off a lost phone

- **WHEN** the user opens Settings › Connections
- **THEN** the hint "To stop a lost device from listening, forget it on the baby device." is shown

### Requirement: Forget all in Settings

"Forget all connections" SHALL be at the bottom of Settings › Connections only. One confirmation SHALL name how many baby devices and parent devices are forgotten and say that the other devices still remember this device, with "Keep" and "Forget all" side by side and equal in size, without a press-and-hold step.

#### Scenario: Forget all confirmation

- **WHEN** a device with 3 saved baby devices and 2 saved parent devices taps "Forget all connections"
- **THEN** the confirmation says this device forgets 3 baby devices and 2 parent devices, with equal-size "Keep" and "Forget all"

### Requirement: Forgetting a connected parent device on the baby unit

After kiosk unlock, the baby unit SHALL allow renaming any time and forgetting a parent device while monitoring. When another parent device is connected, the confirmation SHALL name who keeps listening; when the forgotten parent device is the only connected one, it SHALL offer "Keep monitoring" and "Stop and forget", equal in size.

#### Scenario: Cut off a lost phone at night

- **WHEN** the baby device monitors with parent A and parent B connected and the user forgets B after kiosk unlock
- **THEN** the confirmation says "Forget B? A keeps listening.", and after Forget B's pairing is deleted and A keeps monitoring

#### Scenario: Forget the only connected parent

- **WHEN** the baby device monitors with only parent A connected and the user forgets A
- **THEN** the confirmation offers "Keep monitoring" and "Stop and forget" in equal size, and "Stop and forget" stops monitoring and deletes A
