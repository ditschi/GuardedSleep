# Spec Delta

## ADDED Requirements

### Requirement: Remote noise gate message

A parent SHALL set the noise gate with one DataChannel message `set_noise_gate` carrying an optional `threshold` and `hold_ms`, at least one present; an absent field stays unchanged. Present fields SHALL be finite JSON numbers, unknown fields are ignored, and an oversized frame is dropped before parsing. The baby core SHALL validate present fields all or nothing with the local `SetNoiseGate` ranges and drop an invalid message without an event or log line.

#### Scenario: Message shape and golden vectors

- **WHEN** the parent encodes and the baby decodes `set_noise_gate` with threshold 0.0316 and hold_ms 10 000
- **THEN** the core, `ffi` and `wasm` bindings produce the same bytes and values, and the negative vectors (empty, NaN, a string, null, a negative or out-of-range value) are rejected by all three

#### Scenario: Status carries the hold time

- **WHEN** the baby unit sends its status
- **THEN** it shows the current threshold and hold time, and an older status without a hold time is read as unknown

#### Scenario: Subnormal and negative zero

- **WHEN** the message carries a subnormal number, −0.0 or 1e400
- **THEN** the baby unit rejects it through the parse path

### Requirement: Remote noise gate trust and scope

The baby core SHALL check each message per link against live state: current, verified, alive attempt, parent in the current pin set, proof passed on this attempt. It SHALL handle it only after the proof gate, and the signaling envelope decoder SHALL reject its type structurally. It SHALL set the threshold and hold time and nothing else; a replay is idempotent.

#### Scenario: Untrusted link is ignored (attack)

- **WHEN** a link whose attempt is verified but whose parent secret is not pinned, or whose proof was not passed on this attempt, sends the message
- **THEN** the baby unit ignores it, the gate stays as it was and no status is sent for it

#### Scenario: Mailbox never carries it (attack)

- **WHEN** the message arrives sealed in a signaling envelope through a mailbox, also from a holder of the PSK without a pin
- **THEN** the decoder rejects its type through the core, `ffi` and `wasm` bindings and the gate stays as it was

#### Scenario: Forgotten parent with an open link (attack)

- **WHEN** the baby unit forgot a parent while its DataChannel is still open and the parent sends the message
- **THEN** the baby unit ignores it

#### Scenario: Message from a superseded attempt (attack)

- **WHEN** a message queued on an attempt that a new attempt has replaced arrives
- **THEN** the baby unit drops it

#### Scenario: Per link in a hub (attack)

- **WHEN** one link of a hub is trusted and another is not, and the untrusted one sends the message
- **THEN** the baby unit ignores it although another parent link is trusted

#### Scenario: Parent message cannot change another setting (attack)

- **WHEN** a trusted parent sends `set_noise_gate` with extra fields for the quiet mode, the talk-back volume or a permission
- **THEN** the baby unit applies only the threshold and hold time or rejects the message, and every other setting is unchanged

#### Scenario: New attempt after a drop

- **WHEN** the link drops and a new attempt is verified and pin-proven
- **THEN** the next message is accepted again and none from the old attempt is replayed

### Requirement: Remote noise gate through the hub

A link that accepts the message SHALL hand it to the baby hub as an action. The hub SHALL set its shared gate with the parameters of the writing link, give them to every link, and flush every trusted parent's status, in the same tick. A baby without a hub SHALL apply it on its single link.

#### Scenario: Hub gate follows a remote change

- **WHEN** a baby hub with two trusted parents takes a valid remote change from the second link
- **THEN** the shared gate takes the second link's values once and the next sample of both links uses them

### Requirement: Remote noise gate rate limit

The baby unit SHALL apply at most one message per parent link every 750 ms, and a dropped message SHALL NOT start the timer. The parent core SHALL refuse a request less than 1 000 ms after its last one, without sending it.

#### Scenario: Baby rate limit boundaries

- **WHEN** the parent sends at t0, t0 + 749 ms and t0 + 750 ms
- **THEN** the baby unit applies the first and the third and does not let the second move its timer

#### Scenario: Legal request survives jitter

- **WHEN** the parent sends exactly 1 000 ms apart and the second arrives 800 ms after the first
- **THEN** the baby unit applies it

#### Scenario: Parent core refuses a request that comes too soon

- **WHEN** the parent asks again 500 ms after a request
- **THEN** nothing is sent, the parent shows that it is too soon and the first request stays pending

#### Scenario: Each parent link has its own limit

- **WHEN** parent A sends at t0 and parent B at t0 + 100 ms
- **THEN** the baby unit applies both and the later one in tick order wins
