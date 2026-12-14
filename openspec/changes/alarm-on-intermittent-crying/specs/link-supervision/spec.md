# Spec Delta

## ADDED Requirements

### Requirement: Window value in the gate message and the status

The remote gate request `set_noise_gate` SHALL accept an optional `window_ms`, and `DeviceStatus` SHALL carry an optional `noise_window_ms`. A request without `window_ms` SHALL leave the window as it is. A missing `noise_window_ms` SHALL be shown as the default of 20 seconds, and an old baby SHALL ignore `window_ms`. The same function that validates the threshold and hold SHALL validate it; an invalid request SHALL be rejected as a whole and answered as failed.

#### Scenario: Request without a window

- **WHEN** a parent sends `set_noise_gate` with a threshold and a hold time of 5 000 ms and no `window_ms`, and the stored window is 30 000 ms
- **THEN** the gate applies the threshold and hold time, the window stays 30 000 ms and the status reports applied

#### Scenario: Request with a window

- **WHEN** a parent sends `set_noise_gate` with `window_ms` 10 000 and a hold time of 5 000 ms
- **THEN** the status reports `noise_window_ms` 10 000

#### Scenario: Invalid window rejected

- **WHEN** a parent sends `window_ms` 9 000 with a hold time of 5 000 ms
- **THEN** nothing changes and the request is answered as failed

#### Scenario: Old baby device

- **WHEN** a baby without the window field sends a status without `noise_window_ms`
- **THEN** the parent shows 20 seconds and does not offer to change the window of that baby

#### Scenario: Window of each parent is separate

- **WHEN** parent A sets the window to 10 seconds
- **THEN** the status for parent B still shows its own window

### Requirement: Re-report marker on the noise alert

A `noise_alert` that opens a gate again inside the event window SHALL carry an optional `reopen` marker and the event number of that link. A parent that does not know the marker SHALL treat the message as a continuation. The core vectors SHALL cover the alert with and without the marker and a negative vector for a marker of the wrong type.

#### Scenario: Re-report carries the marker

- **WHEN** a gate re-reports inside the event window
- **THEN** the `noise_alert` has `reopen` true and the event number of the first alert of that event

#### Scenario: Normal alert has no marker

- **WHEN** a gate opens after the hold time and no event window is open
- **THEN** the `noise_alert` has no `reopen`

#### Scenario: Wrong marker type rejected

- **WHEN** a `noise_alert` carries `reopen` as a string
- **THEN** the message is rejected as invalid
