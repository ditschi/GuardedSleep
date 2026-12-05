# Spec Delta

## ADDED Requirements

### Requirement: Troubleshooter step for a forgotten connection

Whenever the troubleshooter shows the cause `peer_absent`, at level 2 or opened from "Not connected yet", it SHALL also list the step "If the other device was reset or forgot this connection, forget it here too and set it up again." on Android and in the web client.

#### Scenario: Baby device forgot this parent

- **WHEN** the baby device forgot this parent device and the parent, monitoring again, opens the troubleshooter with the cause `peer_absent`
- **THEN** the troubleshooter lists "If the other device was reset or forgot this connection, forget it here too and set it up again."

### Requirement: The monitor names the monitored baby device

While a parent device monitors one baby device, connected or not, the monitor screen SHALL always name that baby device. No extra dialog SHALL be shown.

#### Scenario: Two children, one monitored

- **WHEN** the parent device monitors "Nursery" and "Leo's room" is also saved
- **THEN** the monitor screen names "Nursery"

#### Scenario: Monitor names the device while reconnecting

- **WHEN** the parent device monitors "Nursery" and its link is reconnecting
- **THEN** the monitor screen still names "Nursery"
