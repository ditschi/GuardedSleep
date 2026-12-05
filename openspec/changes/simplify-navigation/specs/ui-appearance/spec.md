# Spec Delta

## MODIFIED Requirements

### Requirement: Night mode

The parent device SHALL offer night mode with the choices Off (default), On and Automatic, from the monitor tool row and Settings › Display. Night mode SHALL dim the interface with red-shifted colours on black while keeping text at least 4.5:1, and the dimness SHALL come from the screen brightness, not from lower contrast.

#### Scenario: Switching on at the bedside

- **WHEN** the parent taps the night icon on the monitor
- **THEN** the monitor switches to night colours at once and the choice is still active after the app restarts

#### Scenario: More sheet without the choice

- **WHEN** the parent opens the More sheet
- **THEN** it holds no night-mode choice, and the tool row and Settings › Display still offer it
