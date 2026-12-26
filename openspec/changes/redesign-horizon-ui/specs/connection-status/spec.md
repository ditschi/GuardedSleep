# Spec Delta

## MODIFIED Requirements

### Requirement: Parent ambient bar

While monitoring is started, every parent screen, including Settings and open sheets, SHALL show a full-width status bar at the top that renders the core's link state and escalation level. The connected state SHALL be a line on the scheme surface, without frame and fill, with one status symbol in the fixed green safety colour and words that name the baby device; every other state SHALL keep its filled safety colour. No second link symbol SHALL be added next to it.

#### Scenario: Normal night

- **WHEN** the link is connected
- **THEN** the bar shows a green link symbol and reads "Connected · {baby device name}" on the scheme surface, without frame and fill

#### Scenario: Green in every scheme

- **WHEN** the link is connected under Dusk, Day or night mode
- **THEN** the symbol keeps the same fixed green in all three

#### Scenario: Colour-blind parent at the bedside

- **WHEN** a parent who cannot tell red from green looks at the connected bar
- **THEN** the symbol and the word "Connected" tell the state without the colour

#### Scenario: Settings opened while monitoring

- **WHEN** the parent opens Settings or the More sheet while monitoring
- **THEN** the status bar stays visible and keeps showing the current state

#### Scenario: Not connected keeps the filled bar (failure)

- **WHEN** the link has been down for 25 seconds
- **THEN** the bar is filled orange with the 2 px outline, the broken-link symbol and "Can't reach … · Still trying"

## ADDED Requirements

### Requirement: Level 1 tints the monitor

At level 1 the whole parent monitor SHALL take a fixed warning palette (background `#1C1008`) that is defined outside the colour schemes, with a framed headline, a warning triangle, the line that the child cannot be heard and the outage time. It SHALL add no sound and no vibration, and it SHALL NOT replace the full-screen connection alert, which starts at level 2.

#### Scenario: Outage reaches level 1

- **WHEN** the link has been down for 25 seconds
- **THEN** the monitor background is `#1C1008`, a framed headline reads "No connection" with a warning triangle and the line that the child cannot be heard, the outage time reads "25 s", nothing sounds or vibrates, and Listen and Talk are dimmed and say "not connected"

#### Scenario: Outage reaches level 2

- **WHEN** the link has been down for 70 seconds
- **THEN** the red full-screen connection alert replaces the tinted monitor

#### Scenario: Level 1 at night (failure)

- **WHEN** night mode is on and the link has been down for 25 seconds
- **THEN** the monitor shows the same warning palette, not night colours

#### Scenario: Link back during level 1

- **WHEN** the link comes back after 40 seconds
- **THEN** the monitor returns to the scheme at once and shows the restored notice

#### Scenario: Never connected in this run

- **WHEN** a link that never connected in this run has been running for 25 seconds
- **THEN** the monitor takes the same warning palette and the bar says "Not connected yet"
