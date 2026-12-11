# Spec Delta

## ADDED Requirements

### Requirement: Manager switch in the baby's parent list

The unlocked parent list on the baby device SHALL show, for each saved parent device, a switch "May manage this baby device" with the line "This device can remove other parent devices to free a place." The switch SHALL work while monitoring, and a change SHALL take effect at once. The device with the permission SHALL show a "Manager" label. The existing rule that a connected parent cannot be forgotten on the baby device is unchanged.

#### Scenario: Switch while monitoring

- **WHEN** the user turns the switch on for Dad's phone after kiosk unlock during a night session
- **THEN** Dad keeps listening and gains "Manage places"

#### Scenario: Label

- **WHEN** the parent list shows Mum's phone with the permission on
- **THEN** it shows the label "Manager" next to the name
