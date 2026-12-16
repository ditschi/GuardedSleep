# Spec Delta

## ADDED Requirements

### Requirement: Window setting in Advanced

The baby unit's Advanced settings SHALL offer the window (choices 10, 20, 30, 45 and 60 seconds, only values of at least twice the hold time, the exact stored value kept), and the parent's Sensitivity control SHALL offer the same under "More", without a warning chip. Test ids SHALL start with `gate_window_`. Copy SHALL live only in `locales/*.json`, none of the new keys `critical`. A web baby SHALL store no window.

#### Scenario: Default shown

- **WHEN** a user opens Advanced on a fresh baby unit
- **THEN** the window shows 20 seconds

#### Scenario: Choices limited by the hold time

- **WHEN** the hold time is 15 seconds
- **THEN** only 30, 45 and 60 seconds are offered

#### Scenario: Hold raised moves the window

- **WHEN** the window is 20 seconds and the user raises the hold time to 15 seconds
- **THEN** the window row shows 30 seconds

#### Scenario: Parent changes the window

- **WHEN** a parent picks 10 seconds under "More" and the baby applies it
- **THEN** the control shows 10 seconds as applied, and a failed request shows the failed state with the old value

#### Scenario: Web baby stores nothing

- **WHEN** a web baby changes the window and the page is reloaded
- **THEN** the window is the default again and nothing is stored

### Requirement: Window copy in plain words

The row SHALL ask in plain words and SHALL NOT use the words "window" or "hold": the label is "Add up sound within how many seconds" and the hint is "Sound that adds up to the alarm time within this many seconds raises an alert". The "More" row and the Advanced row SHALL have their own copy keys.

#### Scenario: Plain copy

- **WHEN** a user reads the window row
- **THEN** it asks "within how many seconds" and shows neither the word "window" nor "hold"

### Requirement: Window for old babies and after a reset

For an old baby (a status without `noise_window_ms`) the parent SHALL show no window row. Reset all parents SHALL return every link's window to the baby's default, and a parent with a window that differs from it SHALL show the "Own setting" chip.

#### Scenario: Old baby shows no window row

- **WHEN** the connected baby sends a status without `noise_window_ms`
- **THEN** the parent's "More" area shows no window row and sends no window

#### Scenario: Reset all parents returns the window

- **WHEN** the baby resets all parents and one parent had its own window
- **THEN** every link's window returns to the baby's default and the "Own setting" chip goes away

#### Scenario: Own setting chip for a window

- **WHEN** a parent has a window that differs from the baby's default
- **THEN** that parent shows the "Own setting" chip
