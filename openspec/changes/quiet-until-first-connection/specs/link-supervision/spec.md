# Spec Delta

## MODIFIED Requirements

### Requirement: Escalation levels

While not connected, the core SHALL emit an escalation level from `now − last_alive`: level 0 from 0 s, level 1 from 20 s, level 2 from `alarm_after_ms` (default 60 s) with the `link_lost` alarm, and level 3 from 180 s. Before the link has been connected once since monitoring started, it SHALL emit level 1 at most and run the not-connected chain instead. Platforms SHALL only map the emitted level to feedback.

#### Scenario: Short outage

- **WHEN** the baby's Wi-Fi is off for 20 s
- **THEN** the link recovers without reaching level 2

#### Scenario: Long outage

- **WHEN** the baby's Wi-Fi is off for 90 s
- **THEN** level 2 is raised within `alarm_after_ms` + 2 s of `last_alive`, and `link_restored` follows recovery

#### Scenario: Grey zone

- **WHEN** an outage lasts between 30 s and 60 s
- **THEN** either recovering without level 2 or raising level 2 is a valid outcome

#### Scenario: Baby device not started

- **WHEN** dad starts monitoring at 20:00:00 and the baby device is not started
- **THEN** the core emits level 1 at 20:00:20, soft chain tones at 20:00:15, 20:00:30, 20:00:45, 20:01:00, 20:01:15, 20:01:30, 20:01:45 and 20:02:00, then at 20:02:30, 20:03:00, 20:03:30, 20:04:00 and 20:04:30, the urgent tone with the prompt at 20:05:00 and the urgent tone at 20:05:30, and never level 2 or 3

#### Scenario: Connected later

- **WHEN** the baby device starts at 20:07 after dad started monitoring at 20:00
- **THEN** the link connects and the chain ends

#### Scenario: Mum loses the connection after connecting

- **WHEN** mum's link connected at 21:00 and loses the connection at 23:00
- **THEN** level 1 follows at 23:00:20, level 2 at 23:01:00 and level 3 at 23:03:00

## ADDED Requirements

### Requirement: Not-connected chain

Before the link has been connected once since monitoring started, the core SHALL emit, without raising the level, soft tones every 15 s from 15 s to 120 s and every 30 s from 150 s to 270 s, and at 300 s an urgent tone with a prompt, and then the urgent tone every 30 s until an action or a connection, measured from the run start or the last "Keep trying". A time jump SHALL yield one catch-up event, not a burst. "Keep trying" SHALL restart the chain and SHALL NOT touch the transport.

#### Scenario: Keep trying restarts the chain

- **WHEN** the prompt is shown at 20:05:00 and the user taps "Keep trying" at 20:05:20
- **THEN** the core emits soft chain tones at 20:05:35 and 20:05:50 and the urgent tone with the prompt at 20:10:20, and the transport attempt is unchanged

#### Scenario: Urgent tone repeats until an action

- **WHEN** the prompt of 20:05:00 stays unanswered
- **THEN** the core emits the urgent tone at 20:05:30, 20:06:00 and 20:06:30 and no soft tone, until "Keep trying", Stop or a connection

#### Scenario: Doze jump in the chain

- **WHEN** the device sleeps from 20:00:10 to 20:30:10 with no connection
- **THEN** the core emits one catch-up event on wake-up and the next one at the next slot after now, not one event per missed slot

#### Scenario: Stale prompt after connecting

- **WHEN** the link connects at 20:05:10 and the user taps "Keep trying" on the old prompt at 20:05:12
- **THEN** the core ignores the command and the link stays connected

### Requirement: Connected chime

When the link becomes connected, the core SHALL emit one connected-chime event after the persist-connected action and with the connected state.

#### Scenario: Chime on connection

- **WHEN** the link is proven and alive at 20:07
- **THEN** the core emits the persist-connected action, then the connected state and the connected-chime event, once

#### Scenario: Chime after a loss

- **WHEN** the link connected at 21:00, is lost at 23:00 and is proven and alive again at 23:00:40
- **THEN** the core emits the connected state and one connected-chime event

### Requirement: Connected since this start survives a restart

The platform SHALL store per pairing that the link has been connected since the user started monitoring, set when the pairing is first proven and alive and before "Connected" is shown, and cleared when the user stops. A run that resumes after a process restart SHALL start with this flag, so the core escalates fully. The web client keeps it in memory only.

#### Scenario: App killed in the night (failure guard)

- **WHEN** mum's link connected at 21:00, the system kills the app at 02:00, it resumes by itself and the baby device is unreachable
- **THEN** the resumed link escalates to level 3 as before, not with the quiet reminder

#### Scenario: New evening, new quiet phase

- **WHEN** mum stops monitoring at 07:00 and starts again at 20:00
- **THEN** the new run is quiet until its first connection

#### Scenario: Killed right after connecting (failure guard)

- **WHEN** mum's link connects at 21:00:00, the monitor shows "Connected" and the system kills the app at 21:00:01
- **THEN** the resumed run escalates fully when the baby device is unreachable

#### Scenario: Web page reloaded

- **WHEN** a web parent connected at 21:00 and the page is reloaded at 22:00
- **THEN** monitoring has stopped as before, and a new start is quiet until its first connection
