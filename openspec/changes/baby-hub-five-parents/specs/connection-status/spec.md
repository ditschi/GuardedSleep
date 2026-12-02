# Spec Delta

## MODIFIED Requirements

### Requirement: Baby unit status on touch-wake

When someone wakes the baby unit's screen, it SHALL show the link status in plain words: connected, waiting for the parent unit, reconnecting, parent unit not responding — still trying, or parent unit stopped monitoring. With more than one saved parent pairing it SHALL say how many of the 2 places are connected and name each connected parent device by its connection name.

#### Scenario: Adult checks the baby phone

- **WHEN** an adult touches the baby phone while the parent unit is unreachable
- **THEN** the screen says the parent unit is not responding and that the app is still trying

#### Scenario: Who is listening

- **WHEN** mum and dad are connected and an adult touches the baby device
- **THEN** the screen says "2 of 2 parent devices connected: Mum's phone, Dad's phone"

#### Scenario: One of two connected

- **WHEN** an adult touches the baby phone while one parent device is connected and 3 more are saved
- **THEN** the screen says 1 of 2 parent devices is connected and names the connected one

### Requirement: Other parent status

When the baby unit has more than one saved parent pairing, the parent monitoring screen SHALL show a quiet line saying whether another parent device is connected, from the status the baby unit sends, and SHALL hide it while its own link is not connected. It SHALL NOT change the ambient bar, which reflects only this parent's own link.

#### Scenario: Other parent leaves

- **WHEN** the other parent device's link stops
- **THEN** this parent's screen says the other parent device is not connected and its bar stays green

#### Scenario: Own link down

- **WHEN** this parent's own link is lost
- **THEN** the other-parent line is hidden until the link is connected again

#### Scenario: Five saved, two connected

- **WHEN** the baby unit has 5 saved parent pairings and mum and dad are connected
- **THEN** mum's screen says that another parent device is connected

## ADDED Requirements

### Requirement: Places full notice on the parent

When its session ends with "places full", the parent device SHALL show "Not listening: two other parent devices are connected to {name}." with OK, play one notification sound, and keep a notification on the lock screen until OK is tapped. It SHALL NOT show the monitoring screen or "Connected" for that baby device. OK SHALL return to Home.

#### Scenario: Grandma is told she is not listening

- **WHEN** grandma's device receives "places full" at 21:05
- **THEN** it shows "Not listening: two other parent devices are connected to {name}." with OK and plays one notification sound

#### Scenario: Screen off at the start

- **WHEN** grandma started monitoring with the screen off and "places full" arrives
- **THEN** the notification stays on the lock screen until grandma taps OK

#### Scenario: After OK

- **WHEN** grandma taps OK on the notice
- **THEN** her device shows Home and is not monitoring

#### Scenario: Never looks monitored (failure)

- **WHEN** grandma's device has received "places full"
- **THEN** it never shows the monitoring screen or "Connected" for that baby device

#### Scenario: Neutral until the answer

- **WHEN** grandma's device waits for the baby device's answer while both places are held
- **THEN** it shows "Connecting…" and at most the quiet hint after about 20 seconds, and never the vibration stage or the alarm
