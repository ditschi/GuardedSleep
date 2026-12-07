# Spec Delta

## MODIFIED Requirements

### Requirement: Reaction to an alert

Only Pause, Listen or a talk press SHALL count as a reaction to a noise alert. Until a reaction or the end of the event, the alert SHALL continue its steps and repeat its tone. Opening the app or unlocking the phone SHALL NOT be a reaction.

#### Scenario: Opening the app is no reaction (failure)

- **WHEN** an alert runs and the parent unlocks the phone and opens the app without tapping Pause or Listen
- **THEN** the steps and the repeating tone continue

#### Scenario: Parent talks to the crying child

- **WHEN** a noise alert is running and the parent presses the talk button
- **THEN** the event counts as acknowledged and no channel that has not started yet starts
