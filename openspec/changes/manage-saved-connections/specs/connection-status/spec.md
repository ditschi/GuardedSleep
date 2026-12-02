# Spec Delta

## ADDED Requirements

### Requirement: Troubleshooter step for a forgotten connection

When the troubleshooter shows the cause `peer_absent`, it SHALL also list the step "If the other device was reset or forgot this connection, forget it here too and set it up again." on Android and in the web client.

#### Scenario: Baby device forgot this parent

- **WHEN** the baby device forgot this parent device and the parent reaches level 2 with the cause `peer_absent`
- **THEN** the troubleshooter lists "If the other device was reset or forgot this connection, forget it here too and set it up again."

### Requirement: Saved baby devices that are not monitored

While a parent device monitors one baby device, the Home rows of its other saved baby devices SHALL say "Not monitored", and the monitor screen SHALL name the monitored baby device. No extra dialog SHALL be shown.

#### Scenario: Two children, one monitored

- **WHEN** the parent device monitors "Nursery" and "Leo's room" is also saved
- **THEN** the Home row of "Leo's room" says "Not monitored" and the monitor screen names "Nursery"

#### Scenario: Unmonitored baby device never shown as monitored (failure)

- **WHEN** the baby device "Leo's room" runs on its own while this parent device monitors "Nursery"
- **THEN** this parent device never shows "Leo's room" as monitored or connected
