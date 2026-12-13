# Spec Delta


## ADDED Requirements

### Requirement: Re-report is one short vibration

When a `noise_alert` with the re-report marker arrives for the event that the parent has running, the parent SHALL play one short vibration and nothing else: no audio on the speaker, no tone, no new full-screen alert, no escalation step and no new event number. A marker for an event the parent does not know SHALL be handled as a normal alert. A parent whose alert a live claim has silenced SHALL NOT vibrate.

#### Scenario: Short vibration in the running event

- **WHEN** a re-report arrives 40 seconds after the last loud report of the running event
- **THEN** the phone vibrates once briefly and no sound plays

#### Scenario: Unknown event falls back to a normal alert

- **WHEN** a re-report arrives for an event number the parent does not know
- **THEN** the parent handles it as a normal alert

#### Scenario: Silenced parent stays calm

- **WHEN** the other parent acknowledged the event and a re-report arrives
- **THEN** this parent neither vibrates nor plays a tone

#### Scenario: Old parent device

- **WHEN** a parent without the marker receives the message
- **THEN** it treats the message as a continuation of the running event
