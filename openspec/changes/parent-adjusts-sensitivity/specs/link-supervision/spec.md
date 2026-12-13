# Spec Delta

## ADDED Requirements

### Requirement: Remote noise gate message

A parent SHALL set the baby unit's noise gate with one DataChannel message `set_noise_gate` carrying `threshold` and `hold_ms`, both always present; later fields (the audio tail) SHALL be optional additions. The baby core SHALL validate it with the same range checks as the local `SetNoiseGate` input, apply it through the same input (the hub gate follows it), at most once per second per parent link, and confirm it in `DeviceStatus`, which carries the hold time next to the threshold.

#### Scenario: Message shape and golden vectors

- **WHEN** the parent encodes and the baby decodes `set_noise_gate` with threshold 0.0316 and hold_ms 10 000
- **THEN** the core, `ffi` and `wasm` bindings produce the same bytes and values, and the negative vectors (missing field, NaN, a negative or out-of-range value) are rejected by all three

#### Scenario: Status carries the hold time

- **WHEN** the baby unit sends its status
- **THEN** it shows the current threshold and hold time, and an older status without a hold time is read as unknown

#### Scenario: Hub gate follows a remote change

- **WHEN** a baby hub with two trusted parents takes a valid remote change from one of them
- **THEN** the shared gate takes it once and the next sample of both links uses it

### Requirement: Remote noise gate trust and scope

The baby core SHALL accept the message only on a verified attempt whose parent secret is pinned and whose proof passed on this attempt, with the link alive, and never from a mailbox. The message SHALL set the noise threshold and the hold time and nothing else: no parent message SHALL change any other baby setting, in particular the talk-back settings.

#### Scenario: Parent message cannot change another setting (attack)

- **WHEN** a trusted parent sends `set_noise_gate` with extra fields for the quiet mode, the talk-back volume or a permission
- **THEN** the baby unit applies only the threshold and hold time or rejects the message, and every other setting is unchanged

#### Scenario: New attempt after a drop

- **WHEN** the link drops and a new attempt is verified and pin-proven
- **THEN** the next message is accepted again and none from the old attempt is replayed
