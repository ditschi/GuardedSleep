# Spec Delta

## ADDED Requirements

### Requirement: Browser deliberate hold and screen-reader talk

The browser parent unit SHALL use the same 500 ms hold, filling ring (static with `prefers-reduced-motion`) and hint as the Android parent unit, with Space or Enter held as the keyboard hold. A screen-reader activation of the talk button (a click without a hold) SHALL request a talk that runs until the Stop button of at least 48 px, the "Stop talking" action or the 30 second cap.

#### Scenario: Browser press shorter than the hold

- **WHEN** the talk button is held for 400 ms and released in the browser
- **THEN** no talk request is sent and the hint "Hold the button to talk" shows

#### Scenario: Browser hold reaches 500 ms

- **WHEN** the talk button or Space is held for 500 ms
- **THEN** a talk is requested and a ring fills during the hold

#### Scenario: Screen reader in the browser

- **WHEN** a screen reader activates the talk button and later the Stop button
- **THEN** the talk runs until Stop and the microphone is released at once
