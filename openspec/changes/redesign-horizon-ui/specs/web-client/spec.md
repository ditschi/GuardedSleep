# Spec Delta

## ADDED Requirements

### Requirement: Two-column monitor in a wide window

From a window width of 960 px the browser parent monitor SHALL use two columns: the state words and the strip on the left, Listen, Talk and Quiet in a right column of 320 px, and the status bar across both. Below 960 px it SHALL use the phone layout. The sound gate SHALL cover both columns.

#### Scenario: Wide window

- **WHEN** the window is 1280 px wide
- **THEN** the state words and the strip fill the left column, Listen, Talk and Quiet stand in a right column of 320 px, and the status bar spans both

#### Scenario: Narrow window

- **WHEN** the window is 800 px wide
- **THEN** the monitor uses the phone layout

#### Scenario: Sound gate in a wide window (failure)

- **WHEN** sound is not unlocked in a 1280 px window
- **THEN** the sound gate spans both columns above their content and leaves the status bar visible
