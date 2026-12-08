# Spec Delta

## ADDED Requirements

### Requirement: Audio per parent link

With several parent links the baby unit SHALL open one microphone and SHALL enable audio separately for each link, in addition to "Audio only on demand". Audio SHALL reach a link only when that link is trusted and has a reason to send: noise from the shared noise gate (every trusted link), its own parent listening, or its own test alert. While a test alert's probe tone runs, every other link SHALL send no audio.

#### Scenario: Parent A listens

- **WHEN** parent A listens and the room is quiet
- **THEN** audio is sent on A's link only

#### Scenario: Unverified second attempt

- **WHEN** A's link sends audio and B's link has an attempt that has not passed its proof
- **THEN** no audio is sent on B's link

#### Scenario: Test during noise

- **WHEN** parent A runs a test alert while the room is loud
- **THEN** parent B's link sends no audio until the probe tone has ended

#### Scenario: Noise alert during another link's probe

- **WHEN** parent A runs a test alert while the room is loud
- **THEN** parent B still receives the `noise_alert` message at once and only its audio waits for the end of the probe tone

### Requirement: New attempts start with audio off

A new attempt on any parent link SHALL start with its audio track off, and the hub SHALL enable it only after the attempt is trusted and has a reason to send. The probe tone SHALL end 300 ms before other links may send audio again.

#### Scenario: Reconnect during noise

- **WHEN** parent B's link reconnects while the room is loud
- **THEN** no audio flows on B's new attempt until it is trusted, then it follows the noise gate
