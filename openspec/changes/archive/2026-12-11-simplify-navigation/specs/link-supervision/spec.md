# Spec Delta

## MODIFIED Requirements

### Requirement: Escalation feedback per device

The parent SHALL render level 0 blue and silent and level 1 orange, visual only, with a low-priority notification; levels 2 and 3 follow "Parent alarm levels 2 and 3". The baby SHALL show no edge mark at level 0, a dashed edge at level 1 and a slow dim frame pulse from level 2 (`connection-status`), and SHALL never use sound or vibration. The baby's parent-monitoring chip follows `connection-status` "Baby parent-monitoring chip", not the escalation level.

#### Scenario: Baby side during a long outage

- **WHEN** the baby's link reaches level 3
- **THEN** the baby still shows only the dim frame pulse, plays no sound and starts no vibration

#### Scenario: Short drop stays calm

- **WHEN** the parent's link has been down for 10 seconds
- **THEN** the parent shows the blue reconnecting state without sound, vibration or an alert notification, and the baby shows no edge mark and plays no sound

### Requirement: Escalation levels

While not connected, the core SHALL emit a level from `now − last_alive`: level 0 from 0 s, level 1 from 20 s, level 2 from `alarm_after_ms` (default 60 s) with `link_lost`, and level 3 from 180 s, and exactly one `link_lost` and one `link_restored` per outage. Before its first connection the parent's link SHALL stop at level 1 and run the not-connected chain; the baby's is not capped. Platforms SHALL only map the level to feedback. On real devices a 30 to 60 s outage MAY end either way.

#### Scenario: Short outage

- **WHEN** the baby's Wi-Fi is off for 20 s
- **THEN** the link recovers at level 1 at most and raises no `link_lost`

#### Scenario: Long outage

- **WHEN** the baby's Wi-Fi is off for 90 s
- **THEN** level 2 is raised at the latest at `last_alive` + 62 s with one `link_lost`, and `link_restored` follows recovery

#### Scenario: Grey zone

- **WHEN** an outage lasts 45 s in the core
- **THEN** the level reaches 1, no `link_lost` is raised, and `link_restored` follows recovery

#### Scenario: Baby device not started

- **WHEN** dad starts monitoring at 20:00:00 and the baby device is not started
- **THEN** the core emits level 1 at 20:00:20, soft chain tones at 20:00:15, 20:00:30, 20:00:45, 20:01:00, 20:01:15, 20:01:30, 20:01:45 and 20:02:00, then at 20:02:30, 20:03:00, 20:03:30, 20:04:00 and 20:04:30, the urgent tone with the prompt at 20:05:00 and the urgent tone at 20:05:30, and never level 2 or 3

#### Scenario: Parent device never arrives at the baby

- **WHEN** the baby device has monitored for 10 minutes and no saved parent device has connected
- **THEN** the baby's link is at level 3, plays no sound, and runs no not-connected chain

#### Scenario: Connected later

- **WHEN** the baby device starts at 20:07 after dad started monitoring at 20:00
- **THEN** the link connects and the chain ends

#### Scenario: Mum loses the connection after connecting

- **WHEN** mum's link connected at 21:00 and loses the connection at 23:00
- **THEN** level 1 follows at 23:00:20, level 2 at 23:01:00 and level 3 at 23:03:00

#### Scenario: Level thresholds

- **WHEN** `now − last_alive` is 19 999, 20 000, 59 999, 60 000, 179 999 or 180 000 ms
- **THEN** the levels are 0, 1, 1, 2, 2 and 3

#### Scenario: One alarm per outage

- **WHEN** an outage lasts 10 minutes and then recovers
- **THEN** exactly one `link_lost` and exactly one `link_restored` are emitted

### Requirement: Deliberate stop is not an outage

`stop` SHALL send a stop notice over the DataChannel and every open mailbox before closing. On an authenticated stop notice for the current session the peer link SHALL close the verified attempt and go to `peer_stopped`: the parent raises one non-repeating alert, the baby shows its `connection-status` state silently, and no escalation runs. The link SHALL then reopen its mailboxes, create no attempt toward the stopped peer, until the peer announces a new session that confirms.

#### Scenario: Baby is stopped on purpose

- **WHEN** the baby user stops monitoring and later starts it again
- **THEN** the parent shows exactly one "baby unit stopped monitoring" alert, stays at level 0 for 300 s without `link_lost`, makes no attempt toward the stopped baby for 30 s, and is `connected` within 20 s of the restart without `link_lost` or `link_restored`

#### Scenario: Parent is stopped on purpose

- **WHEN** the parent user stops monitoring
- **THEN** the baby is `peer_stopped` at level 0

#### Scenario: Stop notice lost (failure)

- **WHEN** the baby is stopped while its network is already gone, so the notice never reaches the parent
- **THEN** the parent treats it as an outage: `reconnecting`, level 2 at the latest at `last_alive` + 62 s and `link_lost`

#### Scenario: One of two parents stops

- **WHEN** parent B stops monitoring while parent A's link is trusted
- **THEN** the baby unit releases B's link at once and A stays connected
