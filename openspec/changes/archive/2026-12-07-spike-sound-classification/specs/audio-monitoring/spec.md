# Spec Delta

## ADDED Requirements

### Requirement: Noise event notice on the baby

Each time the baby unit's core sends a noise event to the parent (not a connection probe), it SHALL also tell its own platform, with the same level. The notice means the event was handed to a trusted link, not that the parent displayed it.

#### Scenario: Loud with a trusted link gives a notice

- **WHEN** the noise gate turns loud at level 0.2 while the link to the parent is trusted
- **THEN** the core sends the noise event and emits a "noise event sent" notice with level 0.2 on the baby

#### Scenario: No trusted link gives no notice

- **WHEN** the noise gate turns loud while no link is trusted and turns quiet before a link becomes trusted
- **THEN** the core sends no noise event and emits no notice

#### Scenario: Link coming up during noise gives a notice

- **WHEN** the noise gate turned loud while no link was trusted and is still loud when the link becomes trusted
- **THEN** the core sends the noise event at that moment and emits the notice

#### Scenario: Probe gives no notice

- **WHEN** the core sends a connection-test noise message (probe)
- **THEN** it emits no notice
