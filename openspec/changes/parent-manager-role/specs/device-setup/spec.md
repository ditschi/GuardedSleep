# Spec Delta

## ADDED Requirements

### Requirement: Manager switch in the baby's parent list

The unlocked parent list on the baby device SHALL show, for each saved parent device, a switch "May manage this baby device" with the line "This device can remove parent devices that are not connected." The switch SHALL work while monitoring, and a change SHALL take effect at once. The device with the permission SHALL show a "Manager" label. The existing rule that a connected parent cannot be forgotten on the baby device is unchanged.

#### Scenario: Switch while monitoring

- **WHEN** the user turns the switch on for Dad's phone after kiosk unlock during a night session
- **THEN** Dad keeps listening and gains "Manage places"

#### Scenario: Label

- **WHEN** the parent list shows Mum's phone with the permission on
- **THEN** it shows the label "Manager" next to the name

## MODIFIED Requirements

### Requirement: Adding a second parent device

While not monitoring, the Android baby unit SHALL offer "Add parent device" in every state; below its cap of saved parent pairings it SHALL show a new invite, and at the cap it SHALL explain the full role instead. While monitoring it SHALL NOT be offered.

#### Scenario: Add the partner's phone

- **WHEN** a baby unit with one saved parent pairing selects "Add parent device"
- **THEN** it shows a new invite, and after the second parent verified both pairings are saved

#### Scenario: Baby device full

- **WHEN** a baby unit with 10 saved parent pairings selects "Add parent device"
- **THEN** it shows no invite, shows "10 of 10 saved" and opens the cap sheet for parent devices
