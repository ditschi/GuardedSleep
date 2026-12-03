# Spec Delta

## MODIFIED Requirements

### Requirement: Escalation levels

While not connected, the core SHALL emit an escalation level from `now − last_alive`: level 0 from 0 s, level 1 from 20 s, level 2 from `alarm_after_ms` (default 60 s) with the `link_lost` alarm, and level 3 from 180 s. Before the link has been connected once since monitoring started, it SHALL emit level 1 at most and, as a separate event that does not raise the level, a reminder at `alarm_after_ms` and every 5 minutes. Platforms SHALL only map the emitted level to feedback.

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

- **WHEN** dad starts monitoring at 20:00 and the baby device is not started
- **THEN** the core emits level 1 at 20:00:20, a reminder at 20:01:00, 20:06:00 and 20:11:00, and never level 2 or 3

#### Scenario: Connected later

- **WHEN** the baby device starts at 20:07 after dad started monitoring at 20:00
- **THEN** the link connects and the reminders end

#### Scenario: Mum loses the connection after connecting

- **WHEN** mum's link connected at 21:00 and loses the connection at 23:00
- **THEN** level 1 follows at 23:00:20, level 2 at 23:01:00 and level 3 at 23:03:00

## ADDED Requirements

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
