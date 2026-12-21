# Spec Delta

## MODIFIED Requirements

### Requirement: Parent device shown on the baby unit

After pinning, the unlocked baby unit SHALL show "Connected: " followed by the saved connection name of every connected parent device, in the order they connected in this session, or "No parent device is connected" when none is, and keep its "Not my device" action on the monitor screen, outside the Parent devices list; over the system lock screen it SHALL show only the number of connected parents. It SHALL show the security warning when it refuses a parent.

#### Scenario: Someone else paired first

- **WHEN** the baby unit shows "Connected: " with a device name the user does not recognise
- **THEN** "Not my device" forgets the pairing and a new invite can be shown

#### Scenario: Refused parent

- **WHEN** someone with the PSK but without the parent secret tries to connect to a pinned baby unit
- **THEN** the baby unit shows a security warning and never opens its microphone path for them

#### Scenario: Every connected name

- **WHEN** Mum's phone connected at 19:01 and Dad's phone at 19:02
- **THEN** the baby unit shows "Connected: Mum's phone, Dad's phone", and after Dad's link is released it shows "Connected: Mum's phone"

#### Scenario: Nobody connected

- **WHEN** no parent device is connected
- **THEN** the baby unit shows "No parent device is connected"

#### Scenario: No names over the lock screen (failure guard)

- **WHEN** Mum's phone and Dad's phone are connected and the baby monitor shows over the system lock screen
- **THEN** it shows "2 parents connected" and no device name

## ADDED Requirements

### Requirement: Rejoin from the baby unit only through Allow

The unlocked baby unit SHALL offer the rejoin only through "Allow" in its Parent devices list and SHALL NOT show a "Let another parent device join" button; the parent device keeps its own request.

#### Scenario: Join button gone from the baby unit

- **WHEN** the baby unit is unlocked during monitoring
- **THEN** it shows the "Parent devices" button and no "Let another parent device join" button, and the parent screen keeps its own "Let another parent device join"
