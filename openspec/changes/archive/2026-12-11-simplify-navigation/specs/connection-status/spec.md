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

The baby unit SHALL code the link state by shape, not hue alone: a solid bar of 160 x 22 dp while a verified parent device monitors, no mark at level 0, a dashed top edge at level 1, and a full frame with a slow pulse (static with reduced motion) from level 2; with several parent links, the best link sets the mark. Every kiosk mark colour SHALL have a relative luminance at most that of `#5A1414`, and the baby unit SHALL never use sound or vibration for any connection state.

#### Scenario: Parent phone goes away at night

- **WHEN** the parent device has been unreachable for 2 minutes
- **THEN** the baby unit shows a dim full frame with a slow pulse and stays silent

#### Scenario: Still trying

- **WHEN** the parent device has been unreachable for 30 seconds
- **THEN** the baby unit shows a dashed top edge, distinguishable from the fine and the lost marks without colour

#### Scenario: Bar size

- **WHEN** a verified parent device is monitoring
- **THEN** the kiosk shows one solid bar 160 dp wide and 22 dp high whose colour stays within the luminance cap

#### Scenario: Best link drives the bar

- **WHEN** mum's link is `connected` and dad's link has been reconnecting for 2 minutes
- **THEN** the kiosk shows the solid bar and no frame

### Requirement: Monitoring notification text

The parent's persistent monitoring notification SHALL say whether it is connected, connecting or reconnecting to the baby unit, and that monitoring continues when the app is closed.

#### Scenario: Reconnecting in the background

- **WHEN** the link is reconnecting while the app is in the background
- **THEN** the notification says it is reconnecting to the baby unit and that monitoring continues when the app is closed

### Requirement: Baby status line

While monitoring, the baby kiosk SHALL always show one dim status line (at least 4.5:1 against black at kiosk brightness) with the state in words and the connection name, such as "Listening · Travel cot" or "Parent device not responding — still trying". The parent-monitoring chip SHALL sit directly above it as its own element; neither replaces the other. The needs-attention square SHALL stay next to the bar. During a granted talk only the talk indicator SHALL show; the chip hides too.

#### Scenario: Adult glances at the tablet

- **WHEN** an adult looks at the locked baby kiosk while it is connected
- **THEN** the status line says it is listening and names the connection, without a touch

#### Scenario: Talk running

- **WHEN** the parent talks to the baby device
- **THEN** the chip, the status line and the edge mark are hidden and only the talk indicator shows

#### Scenario: Chip above the status line

- **WHEN** a verified parent device is connected and the kiosk is dimmed
- **THEN** "Parent is monitoring" sits directly above "Listening · Travel cot", and the bar sits below them

## ADDED Requirements

### Requirement: Baby parent-monitoring chip

While monitoring, the baby kiosk SHALL show one chip driven only by the core link states of its parent links, with no platform timer, as the state table says: green "Parent is monitoring", neutral grey "Waiting for a parent device" or orange "Parent isn't monitoring", all from the fixed safety colours. A parent link in grace SHALL NOT change the chip while another link is `connected`. Wording and colours SHALL stay the same when dimmed.

#### Scenario: Parent listening

- **WHEN** the link to a verified parent device is `connected`
- **THEN** the kiosk shows the green chip "Parent is monitoring"

#### Scenario: Parent stopped on purpose

- **WHEN** the only connected parent device stops monitoring on purpose
- **THEN** the kiosk shows the orange chip "Parent isn't monitoring" at once

#### Scenario: One of two parents stops

- **WHEN** mum and dad are connected and dad stops monitoring on purpose
- **THEN** the chip stays green "Parent is monitoring" and the solid bar stays

#### Scenario: One of two parents drops

- **WHEN** mum and dad are connected and dad's network drops for 3 minutes
- **THEN** the chip stays green while mum's link is `connected`, during and after dad's grace period

#### Scenario: Last parent stops

- **WHEN** mum stopped monitoring earlier and dad, the last connected parent device, stops on purpose
- **THEN** the kiosk shows the orange chip "Parent isn't monitoring" at once

#### Scenario: Last parent link lost

- **WHEN** the last connected parent device loses the network
- **THEN** the chip turns grey "Waiting for a parent device" when the core leaves `connected`, and orange when that link reaches level 2 with `link_lost`

#### Scenario: Start without a verified parent

- **WHEN** monitoring started on the baby device 1 second ago and no parent device has connected
- **THEN** the kiosk shows the grey chip "Waiting for a parent device", not orange

#### Scenario: Stale heartbeat

- **WHEN** the only verified parent device stops sending DataChannel messages at time T while the transport still looks open
- **THEN** the chip leaves green when the core leaves `connected`, at the latest `liveness_ms` after T (25 s by default, 35 s at most, `link-supervision` "Loss detection"), and the platform runs no timer of its own

#### Scenario: Same wording dimmed

- **WHEN** the kiosk dims after 30 seconds without touch
- **THEN** the chip keeps its wording and colour family at kiosk brightness

#### Scenario: Swiped-away parent app

- **WHEN** the parent swipes the app away and the monitoring service stays connected
- **THEN** the baby chip still reads "Parent is monitoring"

### Requirement: Kiosk bar when the parent is not monitoring

When the last connected parent device deliberately stopped monitoring, the dimmed kiosk SHALL show an orange bar of 160 x 22 dp with a different shape from the green bar, within the kiosk luminance cap, instead of no mark. It SHALL NOT use sound, vibration or extra brightness.

#### Scenario: Parent stopped, kiosk dimmed

- **WHEN** the parent stops monitoring and the kiosk is dimmed
- **THEN** the kiosk shows the orange bar, distinguishable from the green bar without colour, and stays silent

#### Scenario: Parent stopped, kiosk at touch-wake

- **WHEN** someone touches the baby device after the parent stopped monitoring
- **THEN** the status says the parent unit stopped monitoring and the orange bar stays within the touch-wake brightness

### Requirement: Baby parent-monitoring state table

The baby chip and the kiosk bar SHALL follow one table over the core states of all parent links. Green chip and solid bar while a verified link is `connected`. Otherwise, with the last link that was connected: grey chip if none was connected in this run or it is `reconnecting` below level 2; orange chip if it is `peer_stopped` (orange bar) or at level 2 or more. Needs attention adds its square; talk hides both. Design section 6 has the table.

#### Scenario: Two parents listening

- **WHEN** mum and dad are connected and verified
- **THEN** the chip is green "Parent is monitoring" and the green solid bar shows

#### Scenario: Needs attention keeps the chip

- **WHEN** someone unplugs the baby tablet while a verified parent device is connected
- **THEN** the chip stays green, the solid bar stays, and the needs-attention square appears beside the bar

#### Scenario: Talk hides chip and bar

- **WHEN** a verified parent device is connected and a talk is granted
- **THEN** the chip and the bar are hidden and only the talk indicator shows

#### Scenario: Parent never arrives

- **WHEN** the baby device has monitored for 10 minutes and no saved parent device has connected
- **THEN** the chip stays grey "Waiting for a parent device", because no parent device was there to stop, and the kiosk shows the dim full frame with the slow pulse of level 2 and up

#### Scenario: Last parent reconnecting

- **WHEN** the only connected parent device has been unreachable for 40 seconds
- **THEN** the chip is grey "Waiting for a parent device" and the kiosk shows the dashed top edge

#### Scenario: Last parent lost

- **WHEN** the only connected parent device has been unreachable for 60 seconds and the core raised `link_lost`
- **THEN** the chip is orange "Parent isn't monitoring" and the kiosk shows the dim full frame
