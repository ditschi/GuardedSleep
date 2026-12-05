# Spec Delta

## MODIFIED Requirements

### Requirement: Parent ambient bar

While monitoring is started, every parent screen, including Settings and open sheets, SHALL show a full-width status bar at the top that renders the core's link state and escalation level. The connected state SHALL have a green frame and a green background taken from the fixed safety colours, one status symbol and words that name the baby device. No second link symbol SHALL be added next to it.

#### Scenario: Normal night

- **WHEN** the link is connected
- **THEN** the bar has the green safety frame and background with one symbol and reads "Connected" with the baby device's connection name

#### Scenario: Green in every scheme

- **WHEN** the link is connected under Dusk, Day or night mode
- **THEN** the bar uses the same green frame and background in all three

#### Scenario: Colour-blind parent at the bedside

- **WHEN** a parent who cannot tell red from green looks at the connected bar
- **THEN** the symbol and the word "Connected" tell the state without the colour

#### Scenario: Settings opened while monitoring

- **WHEN** the parent opens Settings or the More sheet while monitoring
- **THEN** the status bar stays visible and keeps showing the current state

### Requirement: Baby unit edge indicator

The baby unit SHALL code the link state by shape, not hue alone: a solid bar of 160 x 22 dp when a verified parent device is monitoring, no mark at level 0, a dashed top edge at level 1, and a full frame with a slow pulse (static with reduced motion) from level 2. Every kiosk mark colour SHALL have a relative luminance at most that of `#5A1414`, and the baby unit SHALL never use sound or vibration for any connection state.

#### Scenario: Parent phone goes away at night

- **WHEN** the parent device has been unreachable for 2 minutes
- **THEN** the baby unit shows a dim full frame with a slow pulse and stays silent

#### Scenario: Still trying

- **WHEN** the parent device has been unreachable for 30 seconds
- **THEN** the baby unit shows a dashed top edge, distinguishable from the fine and the lost marks without colour

#### Scenario: Bar size

- **WHEN** a verified parent device is monitoring
- **THEN** the kiosk shows one solid bar 160 dp wide and 22 dp high whose colour stays within the luminance cap

### Requirement: Monitoring notification text

The parent's persistent monitoring notification SHALL say whether it is connected, connecting or reconnecting to the baby unit, and that monitoring continues when the app is closed.

#### Scenario: Reconnecting in the background

- **WHEN** the link is reconnecting while the app is in the background
- **THEN** the notification says it is reconnecting to the baby unit and that monitoring continues when the app is closed

## ADDED Requirements

### Requirement: Baby parent-monitoring chip

While monitoring, the baby kiosk SHALL show one chip: "Parent is monitoring" in fixed safety green only while a live, verified parent device with a fresh heartbeat is connected, and otherwise, from the first second, "Parent isn't monitoring" in fixed safety orange. Wording and colours SHALL be the same bright and dimmed, within the kiosk luminance cap.

#### Scenario: Parent listening

- **WHEN** a live verified parent device with a fresh heartbeat is connected
- **THEN** the kiosk shows the green chip "Parent is monitoring"

#### Scenario: Parent stopped on purpose

- **WHEN** the parent stops monitoring on purpose
- **THEN** the kiosk shows the orange chip "Parent isn't monitoring" at once

#### Scenario: Start without a verified parent

- **WHEN** monitoring started on the baby device 1 second ago and no parent device has connected
- **THEN** the kiosk already shows the orange chip "Parent isn't monitoring"

#### Scenario: Stale heartbeat

- **WHEN** a verified parent device stops sending heartbeats while the link still looks open
- **THEN** the chip turns orange and never stays green on stale state

#### Scenario: Same wording dimmed

- **WHEN** the kiosk dims after 30 seconds without touch
- **THEN** the chip keeps its wording and colour family at kiosk brightness

#### Scenario: Swiped-away parent app

- **WHEN** the parent swipes the app away and the monitoring service stays connected
- **THEN** the baby chip still reads "Parent is monitoring"

### Requirement: Kiosk bar when the parent is not monitoring

When the parent deliberately stopped monitoring, the dimmed kiosk SHALL show an orange bar of 160 x 22 dp with a different shape from the green bar, within the kiosk luminance cap, instead of no mark. It SHALL NOT use sound, vibration or extra brightness.

#### Scenario: Parent stopped, kiosk dimmed

- **WHEN** the parent stops monitoring and the kiosk is dimmed
- **THEN** the kiosk shows the orange bar, distinguishable from the green bar without colour, and stays silent

#### Scenario: Parent stopped, kiosk at touch-wake

- **WHEN** someone touches the baby device after the parent stopped monitoring
- **THEN** the status says the parent unit stopped monitoring and the orange bar stays within the touch-wake brightness
