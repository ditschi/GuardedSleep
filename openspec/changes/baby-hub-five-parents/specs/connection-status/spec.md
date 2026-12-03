# Spec Delta

## MODIFIED Requirements

### Requirement: Baby unit status on touch-wake

When someone wakes the baby unit's screen, it SHALL show the link status in plain words: connected, waiting for the parent unit, reconnecting, parent unit not responding — still trying, or parent unit stopped monitoring. With more than one saved parent pairing it SHALL say how many of the 2 places are connected, counting only connected parent devices and not one in its grace period, without names.

#### Scenario: Adult checks the baby phone

- **WHEN** an adult touches the baby phone while the parent unit is unreachable
- **THEN** the screen says the parent unit is not responding and that the app is still trying

#### Scenario: Count on touch-wake

- **WHEN** mum and dad are connected and an adult touches the baby device
- **THEN** the screen says "2 of 2 parent devices connected" and shows no names

#### Scenario: One of two connected

- **WHEN** an adult touches the baby phone while one parent device is connected and 3 more are saved
- **THEN** the screen says "1 of 2 parent devices connected"

#### Scenario: Dad in grace

- **WHEN** mum is connected, dad's network dropped 2 minutes ago and an adult touches the baby phone
- **THEN** the screen says "1 of 2 parent devices connected"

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

### Requirement: Who is listening after unlock

After kiosk unlock, the baby unit's connection list SHALL mark the connected parent devices by their local connection names and show the other saved parent devices with their last-used line.

#### Scenario: Names after unlock

- **WHEN** mum and dad are connected and the user unlocks the baby device and opens its connections
- **THEN** "Mum's phone" and "Dad's phone" are marked as connected and the other saved parent devices show their last-used line

### Requirement: Places full notice on the parent

When its session ends with "places full", the parent device SHALL show "Not listening: two other parent devices are using {name}." with OK, play one notification sound without bypassing Do Not Disturb, and keep a notification without the connection name until OK is tapped. It SHALL end the reminders and the "Not monitoring" notification of the run. It SHALL NOT show the monitoring screen or "Connected" for that baby device. OK SHALL return to Home.

#### Scenario: Grandma is told she is not listening

- **WHEN** grandma's device receives "places full" at 21:05
- **THEN** it shows "Not listening: two other parent devices are using {name}." with OK, plays one notification sound and the reminders end

#### Scenario: Screen off at the start

- **WHEN** grandma started monitoring with the screen off and "places full" arrives
- **THEN** the notification stays on the lock screen, without the connection name, until grandma taps OK

#### Scenario: After OK

- **WHEN** grandma taps OK on the notice
- **THEN** her device shows Home and is not monitoring

#### Scenario: Never looks monitored (failure)

- **WHEN** grandma's device has received "places full"
- **THEN** it never shows the monitoring screen or "Connected" for that baby device

### Requirement: Cause line when the place is taken

When a parent link connected since its start receives a verified "places full", its connection alarm SHALL add the cause line "Two other parent devices are using the baby device.", without the connection name, without changing the level, sound or escalation.

#### Scenario: Mum learns why

- **WHEN** mum's device, connected since its start, receives a verified "places full" while it escalates
- **THEN** its connection alarm shows "Two other parent devices are using the baby device." and escalates exactly as before

### Requirement: Join hint before the first connection

When the troubleshooter is opened before the first connection of a run, or from a connection alarm while other parent devices of the baby device may be connected, it SHALL also list the step "If the baby device is on and other parent devices are connected, ask one of them, or the baby device, to let you join." on Android and in the web client.

#### Scenario: Grandma missed the start

- **WHEN** grandma starts at 21:00 after the join window closed and taps the orange "Not connected yet"
- **THEN** the troubleshooter lists "If the baby device is on and other parent devices are connected, ask one of them, or the baby device, to let you join."

#### Scenario: Mum missed the window after a baby restart

- **WHEN** the baby device was restarted by hand at 22:00, dad joined at once, mum's device was out of range until 22:05 and her connection alarm escalates
- **THEN** the troubleshooter of her alarm lists "If the baby device is on and other parent devices are connected, ask one of them, or the baby device, to let you join."
