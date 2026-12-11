## ADDED Requirements

### Requirement: Pause a soft alert

Pause SHALL work on a running soft alert as on a full alert, on the alert screen and in the alert notification.

#### Scenario: Pause a soft alert

- **WHEN** a soft alert runs with screen and vibration and no tone yet, and the parent taps Pause on the alert screen
- **THEN** the vibration stops, the tone never starts, and the pause runs for 10 minutes

#### Scenario: Pause a soft alert from the notification

- **WHEN** a soft alert runs on a locked phone and the parent taps Pause in the notification
- **THEN** the alert stops without unlocking the phone and the pause runs for 10 minutes

### Requirement: A pause closes the gentle window

A pause SHALL close an open gentle-alert window, so the pause banner and the gentle-alerts banner never show together. A window closed this way SHALL NOT be restored after a restart; only a later quiet end of a pause SHALL open a new one (requirement "Soft alert window").

#### Scenario: Pause during the gentle window shows one banner

- **WHEN** a pause ended through quiet at 03:40, the gentle window runs until 03:50, and the parent taps Pause at 03:45
- **THEN** the monitor shows only "Paused until 03:55, or after 2 min of quiet" and never "Gentle alerts until 03:50"

#### Scenario: Quiet end after a pause in the window reopens it

- **WHEN** a pause started at 03:45 inside a gentle window that ran until 03:50, and that pause ends through quiet at 04:00
- **THEN** the window opens again until 04:10 and the monitor shows "Gentle alerts until 04:10"

#### Scenario: End after a pause in the window leaves it closed

- **WHEN** a pause started at 03:45 inside a gentle window that ran until 03:50, and the parent taps End at 03:47
- **THEN** no window is open and the next noise alert is a full alert

#### Scenario: Restart during a pause restores no window (failure)

- **WHEN** a pause started at 03:45 inside a gentle window that ran until 03:50, and the app restarts at 03:46
- **THEN** no gentle window is restored
