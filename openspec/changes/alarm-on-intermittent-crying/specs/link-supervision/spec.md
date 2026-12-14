# Spec Delta

## ADDED Requirements

### Requirement: Window value in the gate message and the status

The remote gate request `set_noise_gate` SHALL accept an optional `window_ms`, and `DeviceStatus` SHALL carry an optional `noise_window_ms`, both between 2 000 and 60 000 ms. A request without `window_ms` SHALL leave the window as it is. An invalid request SHALL be rejected as a whole: the baby changes nothing and sends no status, and the parent marks the request failed when its own timer runs out; the range is checked by the function that checks threshold and hold, the stored-hold rule by one resolver for the local and the remote path.

#### Scenario: Request without a window

- **WHEN** a parent sends `set_noise_gate` with a threshold and a hold time of 5 000 ms and no `window_ms`, and the stored window is 30 000 ms
- **THEN** the gate applies the threshold and hold time, the window stays 30 000 ms and the status reports applied

#### Scenario: Request with a window

- **WHEN** a parent sends `set_noise_gate` with `window_ms` 10 000 and a hold time of 5 000 ms
- **THEN** the status reports `noise_window_ms` 10 000

#### Scenario: Invalid window rejected

- **WHEN** a parent sends `window_ms` 9 000 with a hold time of 5 000 ms
- **THEN** nothing changes, the baby sends no status and the parent marks the request failed when its timer runs out

#### Scenario: Odd window values rejected

- **WHEN** a request carries `window_ms` as NaN, 1e400, -0.0, a subnormal number, a string or 60 001
- **THEN** the whole request is rejected, nothing changes and the link stays up

#### Scenario: Window of each parent is separate

- **WHEN** parent A sets the window to 10 seconds
- **THEN** the status for parent B still shows its own window

### Requirement: Old baby without a window

A status without `noise_window_ms`, or with a value out of range or of the wrong type, SHALL be read as an old baby: the parent SHALL show no window setting and send no `window_ms`, and the status as a whole SHALL NOT be rejected. An old baby SHALL keep the old rule only.

#### Scenario: Old baby device

- **WHEN** a baby without the window field sends a status without `noise_window_ms`
- **THEN** the parent shows no window setting for that baby and sends no `window_ms`

#### Scenario: Status window out of range is ignored

- **WHEN** a status carries `noise_window_ms` 70 000 or a string
- **THEN** the parent treats the baby as an old baby, the rest of the status is used, and the link stays up

### Requirement: Re-report marker on the noise alert

Every `noise_alert` SHALL carry the baby's per-link event number. A short re-report SHALL carry an optional `reopen` marker and the event number of the link's latest full alarm, and SHALL NOT take a new number. A full alarm, also one inside the event window, SHALL carry no marker. The core vectors SHALL cover the alert with and without the marker and a negative vector for a marker of the wrong type.

#### Scenario: Re-report carries the marker

- **WHEN** a gate re-reports inside the event window
- **THEN** the `noise_alert` has `reopen` true and the event number of the latest full alarm of that link, and the event number counter does not advance

#### Scenario: Normal alert has no marker

- **WHEN** a gate opens after the hold time and no event window is open
- **THEN** the `noise_alert` has no `reopen`

#### Scenario: Full alarm inside the event window has no marker

- **WHEN** the loud time since the gate turned quiet reaches the hold time inside the event window
- **THEN** the `noise_alert` has no `reopen` and the next event number

#### Scenario: Wrong marker type rejected

- **WHEN** a `noise_alert` carries `reopen` as a string
- **THEN** the message is rejected as invalid
