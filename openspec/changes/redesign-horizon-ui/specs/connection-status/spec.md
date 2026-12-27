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

### Requirement: Weak connection

When the link is connected but rated `poor`, the parent SHALL show a "Weak connection — sound may break up" chip without changing the bar's connected state. When it is rated `slow`, the parent SHALL show "Slow connection — alerts may be delayed by about {seconds} s" with the cause when known (mobile data, relayed through TURN), also without changing the connected state.

#### Scenario: Poor quality while connected

- **WHEN** the link quality drops to poor while the attempt stays verified
- **THEN** the weak-connection chip appears and the bar stays in its connected state

#### Scenario: Slow link

- **WHEN** the link is rated `slow` with an expected delay of 3 s over mobile data
- **THEN** the parent shows that alerts may be delayed by about 3 s over mobile data, and the bar stays in its connected state

### Requirement: Other parent status

When the baby unit has more than one saved parent pairing, the parent monitoring screen SHALL show a quiet line saying whether another parent device is connected, from the status the baby unit sends, and SHALL hide it while its own link is not connected. It SHALL NOT change the ambient bar, which reflects only this parent's own link.

#### Scenario: Other parent leaves

- **WHEN** the other parent device's link stops
- **THEN** this parent's screen says the other parent device is not connected and its bar stays in its connected state

#### Scenario: Own link down

- **WHEN** this parent's own link is lost
- **THEN** the other-parent line is hidden until the link is connected again

#### Scenario: Five saved, two connected

- **WHEN** the baby unit has 5 saved parent pairings and mum and dad are connected
- **THEN** mum's screen says that another parent device is connected

## ADDED Requirements

### Requirement: Level 1 tints the monitor

At level 1 the whole parent monitor SHALL take a fixed warning palette (background `#1C1008`) that is defined outside the colour schemes, with a framed headline, a warning triangle, the line that the child cannot be heard and the outage time. It SHALL add no sound and no vibration of its own, SHALL NOT use the full-screen alert template and SHALL NOT replace the full-screen connection alert, which starts at level 2.

#### Scenario: Outage reaches level 1

- **WHEN** the link has been down for 25 seconds
- **THEN** the monitor background is `#1C1008`, a framed headline reads "No connection" with a warning triangle and the line that the child cannot be heard, the outage time reads "25 s", the tint adds no sound and no vibration, and Listen and Talk are dimmed and say "not connected"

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

### Requirement: The tinted monitor keeps its content

The level 1 tint SHALL change colours and add the headline only. Banners, a running Quiet, child-state cards, the prompt at 5 minutes, More and "Stop monitoring" SHALL stay visible and usable; only Listen and Talk SHALL be disabled. Text on the warning palette SHALL keep the contrast floors of `ui-appearance`. The headline SHALL carry the broken-link warning symbol, so the tinted monitor is told apart from the amber baby battery alert by symbol and words.

#### Scenario: Quiet runs when level 1 starts

- **WHEN** Quiet runs until 03:12 and the link has been down for 25 seconds
- **THEN** the tinted monitor still shows "Quiet until 03:12", its banners, More and "Stop monitoring", and only Listen and Talk are disabled

#### Scenario: Tinted monitor next to the battery alert (failure)

- **WHEN** the tinted level 1 monitor and the baby battery alert are compared
- **THEN** the monitor shows the headline "No connection" with the broken-link warning symbol and no filled pinned action, and the battery alert keeps the full-screen template with its own headline
