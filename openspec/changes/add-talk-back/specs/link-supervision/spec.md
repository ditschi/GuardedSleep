# Spec Delta

## MODIFIED Requirements

### Requirement: Sans-IO interface contract

The `Link` SHALL be driven only through serde-JSON inputs and actions (snake_case, `type`-tagged); `LinkInput` and `LinkAction` in `crates/guardedsleep-core/src/link.rs` are the contract for every binding. The core SHALL export `message_keys()` so the i18n check can verify that each key exists in `locales/en.json`.

#### Scenario: Baby SDP would receive audio

- **WHEN** the baby platform reports a local description whose first audio m-line is not `sendonly`
- **THEN** the core refuses it and the attempt does not proceed

#### Scenario: Baby SDP would send on the talk line

- **WHEN** the baby platform reports a local description whose second audio m-line is not `recvonly`
- **THEN** the core refuses it and the attempt does not proceed

#### Scenario: Parent SDP would send on the monitoring line

- **WHEN** the parent platform reports a local description whose first audio m-line is not `recvonly`
- **THEN** the core refuses it and the attempt does not proceed

#### Scenario: Parent without talk support

- **WHEN** the parent's answer marks the talk line `inactive` or rejects it
- **THEN** the attempt verifies as usual and the baby unit denies talk requests on it as not supported

#### Scenario: Answer would send on the monitoring line (failure)

- **WHEN** the parent's answer marks the monitoring line `sendrecv` or `sendonly`
- **THEN** the baby core fails the attempt

## ADDED Requirements

### Requirement: Two audio m-lines per session description

Every local session description SHALL contain exactly two audio m-lines, the monitoring line first and the talk line second, otherwise the core refuses it: the baby's monitoring line SHALL be `sendonly` and its talk line `recvonly`; the parent's monitoring line SHALL be `recvonly` and its talk line `sendonly` or `inactive`.

#### Scenario: Baby description with the right directions

- **WHEN** the baby platform reports a local description with a `sendonly` monitoring line followed by a `recvonly` talk line
- **THEN** the core accepts it

#### Scenario: Parent description with the right directions

- **WHEN** the parent platform reports a local description with a `recvonly` monitoring line followed by a `sendonly` or `inactive` talk line
- **THEN** the core accepts it

### Requirement: Talk line direction read from the answer

The baby core SHALL also read the talk line's direction from the accepted remote answer: `sendonly` allows talk on that attempt; `inactive`, a rejected line (port 0) or a missing line SHALL mean that this parent cannot talk on that attempt; a monitoring line in the answer that is not `recvonly` SHALL fail the attempt.

#### Scenario: Answer allows talk

- **WHEN** the parent's answer marks the talk line `sendonly`
- **THEN** talk is allowed on that attempt

#### Scenario: Talk line missing from the answer

- **WHEN** the parent's answer has no talk line or rejects it with port 0
- **THEN** this parent cannot talk on that attempt
