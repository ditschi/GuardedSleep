# Spec Delta

## MODIFIED Requirements

### Requirement: Adding a second parent device

While not monitoring, the Android baby unit SHALL offer "Add parent device" in every state; below its cap of saved parent pairings it SHALL show a new invite, and at the cap it SHALL explain the full role instead. While monitoring it SHALL NOT be offered.

#### Scenario: Add the partner's phone

- **WHEN** a baby unit with one saved parent pairing selects "Add parent device"
- **THEN** it shows a new invite, and after the second parent verified both pairings are saved

#### Scenario: Baby device full

- **WHEN** a baby unit with 5 saved parent pairings selects "Add parent device"
- **THEN** it shows no invite, shows "5 of 5 saved" and opens the cap sheet for parent devices

## ADDED Requirements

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

## REMOVED Requirements

### Requirement: Forgetting a parent device on the baby unit

**Reason**: Superseded by "Forgetting a parent device that is not connected": with up to 5 parent devices, a parent that is not connected can be forgotten during a night; only a connected parent is locked.
**Migration**: The "Stop monitoring to forget a parent device." dialog and its key `native.ui.connections.babyMonitoringLocked` are removed; a connected parent's sheet shows "Connected now. You can forget it when it is not connected." instead.
