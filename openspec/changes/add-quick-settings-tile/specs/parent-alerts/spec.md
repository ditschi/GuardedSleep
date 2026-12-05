## ADDED Requirements

### Requirement: Quick Settings tile status

The Android parent device SHALL offer a Quick Settings tile. While a parent session monitors, the tile SHALL be active and its subtitle SHALL show the connection state in plain words: "Connected" while the link is up, "Connecting" at level 1, "No connection" at level 2 or higher, and "Paused until" with the end time while a pause of noise alerts runs. Without a parent session the tile SHALL be unavailable with the subtitle "Not monitoring".

#### Scenario: Tile while connected

- **WHEN** the parent monitors and the link is up
- **THEN** the tile is active with the subtitle "Connected"

#### Scenario: Tile during an outage

- **WHEN** the link is at level 1, and later at level 2
- **THEN** the subtitle is "Connecting" at level 1 and "No connection" at level 2

#### Scenario: Tile during a pause

- **WHEN** a pause of noise alerts runs until 21:40
- **THEN** the subtitle is "Paused until 21:40"

#### Scenario: Tile without a parent session

- **WHEN** only the baby role runs, or the app does not monitor
- **THEN** the tile is unavailable with the subtitle "Not monitoring"

### Requirement: Pause from the Quick Settings tile

A tap on the tile while the parent monitors and no pause runs SHALL start the same 10-minute pause as Pause on the monitor, with the same Undo and the same end rules (quiet end, breakthrough, link loss). A tap during a pause SHALL open the app at the pause banner. On the lock screen a tap SHALL start no pause before the device is unlocked. Without a parent session a tap SHALL start nothing and SHALL open the app at Home.

#### Scenario: Tap pauses for 10 minutes

- **WHEN** the parent taps the tile at 21:30 while monitoring without a pause
- **THEN** a pause runs until 21:40 with Undo for 8 seconds (30 seconds with a screen reader), and the quiet end, breakthrough and link-loss rules apply

#### Scenario: Tap during a pause

- **WHEN** the parent taps the tile while a pause runs
- **THEN** the app opens at the pause banner, where the parent changes or ends the pause

#### Scenario: Tap on the lock screen

- **WHEN** the parent taps the tile while the device is locked
- **THEN** Android asks to unlock and no pause starts before the device is unlocked

#### Scenario: Tap without a parent session

- **WHEN** the parent taps the tile while no parent session runs
- **THEN** nothing starts and the app opens at Home
