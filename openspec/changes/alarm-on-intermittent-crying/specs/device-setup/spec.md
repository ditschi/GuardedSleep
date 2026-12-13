# Spec Delta


## ADDED Requirements

### Requirement: Window setting in Advanced

The baby unit's Advanced settings SHALL offer the window (choices 10, 20, 30, 45 and 60 seconds, only values of at least twice the hold time, the exact stored value kept), and the parent's Sensitivity control SHALL offer the same under "More". The row SHALL have a one-line hint ("Sound adds up within this time") and SHALL show no warning chip. Test ids SHALL start with `gate_window_`. Copy SHALL live only in `locales/*.json`, and none of the new keys SHALL be tagged `critical`.

#### Scenario: Default shown

- **WHEN** a user opens Advanced on a fresh baby unit
- **THEN** the window shows 30 seconds

#### Scenario: Choices limited by the hold time

- **WHEN** the hold time is 15 seconds
- **THEN** only 30, 45 and 60 seconds are offered

#### Scenario: Hold raised moves the window

- **WHEN** the window is 20 seconds and the user raises the hold time to 15 seconds
- **THEN** the window row shows 30 seconds

#### Scenario: Parent changes the window

- **WHEN** a parent picks 20 seconds under "More" and the baby applies it
- **THEN** the control shows 20 seconds as applied, and a failed request shows the failed state with the old value
