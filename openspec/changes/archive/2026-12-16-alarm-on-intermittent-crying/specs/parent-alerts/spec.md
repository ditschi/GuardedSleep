# Spec Delta

## ADDED Requirements

### Requirement: Re-report is one short vibration

When a `noise_alert` with the re-report marker arrives with the event number of the latest full alarm this parent received from the baby, the parent SHALL play one short vibration and nothing else: no audio, no tone, no new full-screen alert, no escalation step, no new event number. It SHALL run no event window of its own. A web parent SHALL show a short visible cue (own copy key) and vibrate where the browser has the Vibration API.

#### Scenario: Short vibration in the running event

- **WHEN** a re-report arrives 40 seconds after the last loud report of the running event, with the event number of the latest full alarm
- **THEN** the phone vibrates once briefly and no sound plays

#### Scenario: Web parent sees a cue

- **WHEN** a re-report arrives on a web parent in a browser without the Vibration API
- **THEN** the screen shows the short visible cue and no sound plays

### Requirement: The parent trusts the marker and the number

The parent SHALL trust the marker and the event number; a marker with any other event number SHALL be handled as a new sound, a normal alert. A parent that does not know the marker SHALL treat the message as a continuation.

#### Scenario: Unknown event falls back to a normal alert

- **WHEN** a re-report arrives with an event number that is not that of the latest full alarm the parent received (or none was received)
- **THEN** the parent handles it as a normal alert

#### Scenario: Old parent device

- **WHEN** a parent without the marker receives the message
- **THEN** it treats the message as a continuation of the running event, and in a household with a new parent only the old one plays it as a full alarm

### Requirement: When a re-report stays silent and a full alarm rings

A parent whose alert a live claim has silenced SHALL NOT vibrate for a re-report. A paused parent SHALL get no alert from it, and re-reports SHALL NOT count toward the pause-breakthrough rule. The parent SHALL NOT vibrate while it is talking or listening live. A full alarm, also one that follows a re-report, SHALL ring as any alert, including a parent silenced by another parent's claim.

#### Scenario: Silenced parent stays calm

- **WHEN** the other parent acknowledged the event and a re-report arrives
- **THEN** this parent neither vibrates nor plays a tone

#### Scenario: Full alarm rings the silenced parent

- **WHEN** the other parent acknowledged the event, a re-report arrived, and then a full alarm arrives without the marker
- **THEN** this parent's alert rings as for any new sound, while the parent who acknowledged, whose event is still running under the parent's 120-second rule, gets a continuation as today

#### Scenario: Paused parent gets nothing and no breakthrough

- **WHEN** this parent's alerts are paused and re-reports arrive every 30 seconds
- **THEN** no alert and no vibration follow, and the pause-breakthrough counter does not advance

#### Scenario: No vibration while talking or listening

- **WHEN** this parent holds the talk button or listens live and a re-report arrives
- **THEN** the phone does not vibrate
