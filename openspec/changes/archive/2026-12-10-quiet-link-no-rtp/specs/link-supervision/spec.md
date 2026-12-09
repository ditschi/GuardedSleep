# Spec Delta

## MODIFIED Requirements

### Requirement: Supervision lives only in the core Link

The Rust core `Link` SHALL own the state of every mailbox, attempts, liveness, escalation, listen intent, snooze, peer status, the link quality rating and the missed-event buffer. Platforms SHALL talk only to the `Link` and SHALL NOT run their own reconnect loops, mailbox failover, timer-based alarms or quality ratings; they open, close and feed the mailboxes the `Link` asks for, and report measurements to it. A `Link` SHALL NOT be constructed without a valid 32-byte PSK.

#### Scenario: Link without a PSK

- **WHEN** a platform constructs a `Link` with the PSK `""`, `"%%%"` (not base64url), 16 bytes or 33 bytes
- **THEN** construction fails with `InvalidPsk` and no `create_attempt` is ever emitted, while exactly 32 bytes are accepted

#### Scenario: Platform loses the network

- **WHEN** the parent device loses its network for 40 s during connected monitoring and the network then returns
- **THEN** the platform reports `network_available` exactly once, a new attempt starts within 1 s, and the platform opens exactly as many peer connections as the core emitted `create_attempt`

#### Scenario: Wi-Fi to mobile data

- **WHEN** the parent or the baby switches from Wi-Fi to mobile data at t = 20 s with a 1.5 s gap in which the old path dies silently
- **THEN** both sides detect the loss by liveness at most 15.5 s after the last DataChannel message, are `connected` again by t = 40 s, reach at most level 1, raise no `link_lost`, and report `link_restored` with `down_ms` below 30 000 only if level 1 was reached

### Requirement: Recovery is a new attempt, at most one live

Each recovery SHALL create a fresh `Attempt` (one peer connection with new DTLS certificates and its own pairing proof); an `Attempt` SHALL never retry itself. The `Link` SHALL keep at most one live attempt, always emitting `close_attempt` before `create_attempt`, and SHALL drop inputs that carry the handle of a closed attempt. Both sides SHALL remember the wire `aid`s of their last 8 closed attempts and drop signaling that carries one of them.

#### Scenario: Late callback from a closed attempt

- **WHEN** the baby loses its network for 60 s after connecting and a DataChannel message and the peer-connection state `connected` then arrive for the old handle
- **THEN** both inputs are dropped: no `send_data`, no event, and the state is unchanged

#### Scenario: Replacing a failed attempt

- **WHEN** the live attempt of either device fails by liveness 15 001 ms after the last message
- **THEN** the next action list holds `close_attempt` for the old handle before `create_attempt` with a handle never used before, and two attempts are never live at once

#### Scenario: A failed attempt is never resumed

- **WHEN** attempt 1 failed, attempt 2 is in progress with its own `aid` and pairing proof, and an offer, answer or ICE candidate carrying attempt 1's `aid` arrives late
- **THEN** it neither restarts attempt 1 nor replaces or binds to attempt 2

### Requirement: Loss detection

A verified attempt SHALL be considered lost when its peer connection is `failed` or `closed`, its DataChannel closes, or no DataChannel message arrives for `liveness_ms = 2 × interval + 5 s` (15 s default, 35 s maximum). The `disconnected` state alone, absence from a relay room and the closing of mailboxes SHALL NOT count as loss.

#### Scenario: Peer goes silent

- **WHEN** the last DataChannel message from the peer arrived at T and none follows
- **THEN** at T + 15 000 ms the link is still `connected`, and at T + 15 001 ms the `Link` emits `close_attempt` and moves to `reconnecting` at level 0, on either device; level 1 follows at T + 20 000 ms if the link is still down

#### Scenario: Disconnected alone is not loss

- **WHEN** the peer connection reports `disconnected` for 20 s while heartbeats keep arriving
- **THEN** the link stays `connected` with no `close_attempt`, and if silence follows the `disconnected` report, the loss comes only at 15 001 ms after the last message

#### Scenario: Peer connection fails or DataChannel closes

- **WHEN** the peer connection reports `failed` or `closed`, or the DataChannel closes
- **THEN** the same input yields `close_attempt` and the state `reconnecting`

#### Scenario: Signaling server restarts while connected

- **WHEN** the signaling server restarts while an attempt is verified
- **THEN** the verified attempt and the link state stay unchanged and no mailbox is opened

### Requirement: Bidirectional heartbeat

Both sides SHALL send `heartbeat` over the DataChannel every `heartbeat_interval_ms` (default 5 s, configurable 5–15 s). Each heartbeat SHALL carry the `seq` of the last heartbeat received from the peer (`ack`) and the milliseconds it held that value before sending (`ack_hold_ms`). The heartbeat `t` field SHALL be opaque to the receiver. `last_alive` SHALL be the time of the last DataChannel message from the peer, and all escalation timing SHALL be measured from it.

#### Scenario: Baby learns whether a parent listens

- **WHEN** from t = 20 s the parent's heartbeats stop reaching the baby while the baby's direction stays intact
- **THEN** the baby detects the loss 15 001 ms after the last message from the parent, as the parent would

#### Scenario: Heartbeat interval bounds

- **WHEN** a platform configures an interval of 4 999, 5 000, 15 000 or 15 001 ms
- **THEN** 4 999 and 15 001 are configuration errors, and 5 000 and 15 000 are valid with liveness 15 s and 35 s

#### Scenario: Opaque t

- **WHEN** a heartbeat arrives with `t` set to `"x"`, `-1` or a time one hour in the future
- **THEN** it keeps `last_alive` current like a normal heartbeat and changes neither the state nor the clock

#### Scenario: Round-trip time without synchronised clocks

- **WHEN** a heartbeat arrives whose `ack` names a heartbeat this side sent
- **THEN** the core computes the round-trip time as now minus that send time minus `ack_hold_ms`

## ADDED Requirements

### Requirement: Link quality from the alert path

The core SHALL rate a verified link as `good`, `slow` with an expected alert delay in whole seconds, or `poor`, over a 2-minute window, from heartbeat round-trip times and late heartbeats (gap above interval + 2 s). Where the platform reports them every 5 s, the ICE candidate-pair round-trip time, consent replies and the local candidate type (never addresses) SHALL be added, and RTP loss while audio flows. The rating SHALL NOT need audio or ICE statistics.

#### Scenario: Quiet night on a good network

- **WHEN** no audio flows for an hour and heartbeats return within 100 ms
- **THEN** the link stays rated `good`

#### Scenario: Browser without ICE statistics

- **WHEN** the platform reports no ICE round-trip time or consent counters
- **THEN** the core rates the link from heartbeats alone

### Requirement: Link quality thresholds

`good` SHALL need a p90 round-trip time below 400 ms and no late heartbeat. `poor` SHALL follow from a p90 above 2 s, two late heartbeats, consent replies below 70 % or RTP loss of 10 % or more. Everything between SHALL be `slow`. A better rating SHALL apply only after 60 s in it; a worse one at once.

#### Scenario: Congested mobile cell

- **WHEN** heartbeat round-trip times rise to 1.5 s without any loss
- **THEN** the link is rated `slow` with an expected delay of 2 s within two heartbeats

#### Scenario: Short recovery

- **WHEN** a `slow` link returns to fast heartbeats for 30 s
- **THEN** it stays rated `slow` until 60 s have passed
