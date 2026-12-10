# Spec Delta

## MODIFIED Requirements

### Requirement: Fixed safety colours

The safety colours (info blue, warning orange, alert red, caution yellow, ok green), the full-screen alert palettes and the dim kiosk greens and oranges SHALL be defined outside the colour schemes and SHALL NOT change with Dusk, Day or night mode. Each dim kiosk colour SHALL be at most as luminous as `#5A1414`. In Dusk and Day, no non-alert element other than the logo SHALL use a hue within 20° of a safety hue; night mode is covered by "Night mode never hides safety signals".

#### Scenario: Day scheme at the orange stage

- **WHEN** the Day scheme is active and the link reaches level 1
- **THEN** the status bar uses the same orange safety colour, outline, symbol and words as in Dusk

#### Scenario: Token check

- **WHEN** the token test runs over the Dusk and Day schemes
- **THEN** no scheme colour except the logo lies within 20° of the hue of info, warning, alert, caution or ok

#### Scenario: Kiosk tokens

- **WHEN** the token test runs over the dim kiosk green and orange
- **THEN** both are safety tokens outside the schemes, each with a relative luminance at most that of `#5A1414`

### Requirement: Night mode

The parent device SHALL offer night mode with the choices Off (default), On and Automatic, from the monitor tool row and Settings › Display. Night mode SHALL dim the interface with red-shifted colours on black while keeping text at least 4.5:1, and the dimness SHALL come from the screen brightness, not from lower contrast.

#### Scenario: Switching on at the bedside

- **WHEN** the parent taps the night icon on the monitor
- **THEN** the monitor switches to night colours at once and the choice is still active after the app restarts

#### Scenario: More sheet without the choice

- **WHEN** the parent opens the More sheet
- **THEN** it holds no night-mode choice, and the tool row and Settings › Display still offer it

### Requirement: Night mode never hides safety signals

Night mode SHALL NOT apply to full-screen alerts, to the status bar in any state, including the green connected state, to warning banners or to safety chips, including the baby parent-monitoring chip; they SHALL take their colours from the fixed safety colours, never from the night-mode scheme. The baby kiosk chip and bars SHALL use the dim kiosk safety tokens at kiosk brightness (`KioskMinBrightness`).

#### Scenario: Orange stage at night (failure)

- **WHEN** night mode is on and the link reaches level 1
- **THEN** the status bar shows the fixed orange safety colour with outline, symbol and words, while the rest of the screen stays in night colours

#### Scenario: Green bar at night

- **WHEN** night mode is on and the link is connected
- **THEN** the status bar shows the same fixed green frame and background as in Dusk, while the rest of the screen stays in night colours
