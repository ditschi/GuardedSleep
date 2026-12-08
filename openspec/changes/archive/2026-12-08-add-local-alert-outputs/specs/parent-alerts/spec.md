## ADDED Requirements

### Requirement: Readiness hint for a failing output

When an alert event to a smart home output (`alert-outputs`) has failed all its tries, the readiness list SHALL show a hint of the lowest priority, below every item that affects the parent device's own alert, until a later event or a test event to that output is delivered. The hint SHALL NOT raise a notification, a sound or a vibration.

#### Scenario: Failed output appears in the readiness list

- **WHEN** the first alert event after the webhook stops answering fails all 3 tries
- **THEN** the readiness list shows a low-priority hint for the smart home output, and no notification, sound or vibration follows
