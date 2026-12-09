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

### Requirement: Deliberate stop is not an outage

`stop` SHALL send a stop notice over the DataChannel and every open mailbox before closing. On an authenticated stop notice for the current session the peer link SHALL close the verified attempt and go to `peer_stopped`: the parent raises one non-repeating alert, the baby shows "Parent isn't monitoring" silently, and no escalation runs. The link SHALL then reopen its mailboxes, create no attempt toward the stopped peer, and wait until the peer announces a new session that confirms.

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
