## ADDED Requirements

### Requirement: Settings closes when monitoring ends

Ending monitoring SHALL close the Settings overlay and show Home, whichever Settings page was open. The next opening of Settings SHALL show the overview. Back after the Open-at-start link on Home SHALL return to Home. Back inside Settings SHALL stay one level up, and Back from the alarm tone picker SHALL return to Settings. The same SHALL hold in the browser client for the settings route.

#### Scenario: Monitoring ends under Settings

- **WHEN** the parent is on Settings > Connections and monitoring stops
- **THEN** Home is shown, and opening Settings later shows the overview

#### Scenario: Back after the Open-at-start link

- **WHEN** the parent taps the Open-at-start line on Home and then Back
- **THEN** Home is shown, not the Settings overview

#### Scenario: Back inside Settings is unchanged

- **WHEN** the parent opens Settings from the gear, then Connections, and presses Back twice
- **THEN** the overview is shown first and Home second

#### Scenario: Alarm tone picker returns to Settings

- **WHEN** the parent opens the alarm tone picker from Settings and presses Back
- **THEN** the Settings overview is shown

#### Scenario: Web monitoring ends under Settings

- **WHEN** the browser parent is on the settings route while monitoring and monitoring stops
- **THEN** the route is Home
