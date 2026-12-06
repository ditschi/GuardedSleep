## MODIFIED Requirements

### Requirement: Alert state line and risky chip

The monitor SHALL always show the effect of the active setting in words, for example "Alerts: screen, vibration, sound". For a risky setting it SHALL also show a chip in the warning colours with one tap "Switch to {default, or Sound and vibration}" and a dismiss button. Dismissing SHALL hide the chip for the running monitoring session only, without changing the setting; the dismiss SHALL be held in memory only and the chip SHALL show again at the next monitoring start. The chip SHALL never be folded into "+N more".

#### Scenario: State line names the effect

- **WHEN** the parent monitors with "Vibrate first"
- **THEN** the monitor shows "Alerts: screen, vibration, sound after 1 min"

#### Scenario: Hint on the monitor, one tap to switch

- **WHEN** the parent monitors with "Vibrate only" and taps the chip "Switch to Sound and vibration"
- **THEN** "Sound and vibration" is active and the chip is gone

#### Scenario: Chip is never folded (failure)

- **WHEN** a risky setting is active and three banners are shown
- **THEN** the chip stays visible and is not part of the "+N more" row

#### Scenario: Chip in warning colours

- **WHEN** the parent monitors with "Vibrate only"
- **THEN** the chip shows in the warning colours with "Switch to Sound and vibration" and a dismiss button

#### Scenario: Dismiss hides the chip for the session

- **WHEN** the parent monitors with "Vibrate only" and taps dismiss on the chip
- **THEN** the chip is gone and "Vibrate only" stays active

#### Scenario: Chip returns at the next start

- **WHEN** the parent dismissed the chip, stops monitoring and starts again with "Vibrate only"
- **THEN** the chip shows again

#### Scenario: Dismiss is never stored (failure)

- **WHEN** the parent dismissed the chip and the app process restarts while monitoring continues
- **THEN** no stored file holds the dismiss and alerts are unchanged
