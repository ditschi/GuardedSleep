## MODIFIED Requirements

### Requirement: Copy conventions

The English catalogue SHALL use a neutral person and German SHALL use the formal form of address. Names SHALL appear only in a "State · Name" label or as a sentence subject that needs no case ending, never spliced into inflected text. Durations in prose SHALL be words with units ("1 min 48 s"), never `m:ss`, and screen readers SHALL get the spoken form.

#### Scenario: German connection name

- **WHEN** the connection "Kinderzimmer" is reconnecting and the locale is German
- **THEN** the bar reads "Verbindung wird wiederhergestellt · Kinderzimmer", not a sentence with the name inflected

#### Scenario: Duration in a restored notice

- **WHEN** the link recovers after 108 seconds
- **THEN** the notice says "1 min 48 s" and a screen reader says "1 minute 48 seconds"

## ADDED Requirements

### Requirement: Child and baby wording

The English catalogue SHALL call the person "the child"; "baby" SHALL appear only in the device role "baby device" or "baby devices", and generation SHALL fail on any other use. Code identifiers, test ids and protocol names SHALL keep the role name `baby`.

#### Scenario: Child named as child

- **WHEN** the parent sees the single-device hint during setup
- **THEN** it reads "Alerts for this child arrive only on this device. Keep it charged, nearby and with the sound on."

#### Scenario: Device keeps its role name

- **WHEN** the parent device is connected
- **THEN** the notification reads "Connected to the baby device"

#### Scenario: Baby outside the role name fails (failure)

- **WHEN** an English value reads "Your baby is making sounds"
- **THEN** `just gen` fails and names the key and the word
