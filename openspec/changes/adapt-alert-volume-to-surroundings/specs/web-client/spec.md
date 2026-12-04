# Spec Delta

## ADDED Requirements

### Requirement: Web parent measures the surroundings briefly

The web parent with the setting "Adapt start volume to surroundings" on SHALL open a microphone stream with echo cancellation, noise suppression and gain control off only for the measurement of a new alert, read about 1 000 ms of frame levels, stop every track at once and hand only the frame values to the core. It SHALL ask for the browser permission only when the setting is turned on, never during an alert.

#### Scenario: Web parent measures

- **WHEN** a noise alert starts on the web parent with the setting on and the permission granted
- **THEN** a stream with processing off is opened, about 1 000 ms of frame levels go to the core, and every track is stopped

#### Scenario: Web permission refused (failure)

- **WHEN** the browser refuses the microphone or provides no stream
- **THEN** the alert audio starts at the fixed start level

#### Scenario: Permission asked at the switch

- **WHEN** the parent turns the setting on in the browser
- **THEN** the browser permission prompt appears then, and no prompt ever appears when an alert arrives
