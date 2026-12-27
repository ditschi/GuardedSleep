# link-supervision Specification

## Purpose

Keep one monitoring relationship between a baby unit and a parent unit alive from "start" to "stop": detect loss on both sides, recover with fresh attempts, and escalate to the parent so that monitoring never stops silently. Migrated from ADR-017 §2–§9 and §11 (decided 2026-10-20); pairing proof and room derivation (§1) belong to `pairing`, the signaling server (§10) to `signaling-relay`.

## Requirements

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

### Requirement: A verified attempt is closed only by its own failure

A verified attempt SHALL be closed only when its peer connection reports `failed` or `closed`, its DataChannel closes, its liveness timeout expires, or an authenticated stop notice arrives. Nothing received through signaling (a new offer, a new `aid`, a membership change, unauthenticated stops) SHALL close a verified attempt. Remote ICE candidates SHALL be ignored once an attempt is verified.

#### Scenario: Forged offer against a verified attempt

- **WHEN** a signaling frame reaches the verified parent with an offer carrying a new `aid` from the baby's client id or from a stranger, or reaches the verified baby with `request_offer` from a stranger or the parent's client id
- **THEN** 500 ms after each frame the same attempt handle is still live, the link is `connected` and nothing failed

#### Scenario: Parent process restarts while the baby is verified

- **WHEN** the parent process restarts at t0 while the baby holds a verified attempt and no mailbox
- **THEN** the baby's liveness timeout closes the old attempt, the baby offers again at most 27 s after t0, both devices are `connected` again, neither exceeds level 1, and no `link_lost` is raised

#### Scenario: Room membership changes

- **WHEN** during a verified connection a `members` list without the peer arrives, followed by one with a new baby client id
- **THEN** the verified attempt stays open, the link stays `connected`, and no event or new attempt follows

#### Scenario: Unauthenticated stop

- **WHEN** a `stop_notice` without a valid seal arrives from a stranger or from the real peer's client id
- **THEN** there is no `peer_stopped`, the attempt stays open and the link stays `connected`

#### Scenario: Late ICE after verification

- **WHEN** the real peer sends an ICE candidate with exactly the verified attempt's `aid`
- **THEN** no `add_ice_candidate` is emitted

### Requirement: Offer direction

Only the baby SHALL create offers, and only when it has no live verified attempt and a parent is present: the pinned parent (or, before pinning, any parent) has a confirmed current session (announced with `here` on any mailbox) and, for a relay mailbox, is a member of that relay's room with the client id the session last spoke from.

#### Scenario: Parent session not confirmed yet

- **WHEN** a parent answers `here` with a challenge but its confirming echo is lost
- **THEN** the baby creates no attempt, repeats its challenge after 5 s, and starts the attempt within 1 s of the echo that then arrives

#### Scenario: Member that never answers

- **WHEN** a parent client is in the room but never answers
- **THEN** the baby creates no attempt for 400 s and sends `here` at 5 s, 15 s and 60 s, then every 5 minutes

#### Scenario: Parent client left the room

- **WHEN** the parent's session was confirmed from client id `p` and the members list then shows only another parent client `p2` without a confirmed session
- **THEN** the baby creates no offer until `p2` confirms the session with `here`, and offers within 1 s after that

#### Scenario: Only an unverified baby offers

- **WHEN** 300 random runs drive a parent and a baby
- **THEN** the parent never emits `create_offer`, and a baby with a verified attempt never emits `create_offer`

### Requirement: Offer request

The parent SHALL send `request_offer` to the baby's current session when it starts or recovers without a live attempt. An offer answering a request SHALL carry `re` set to that request's id. An offer whose `re` matches the parent's open request SHALL take the request id; any other authenticated offer SHALL get a fresh `aid` and leave the request open. The open request SHALL be dropped once an attempt verifies.

#### Scenario: Both sides start at the same time

- **WHEN** the parent and the baby start in the same tick at t = 0 and the baby's offer without `re` crosses the parent's request
- **THEN** by t = 10 s both are `connected`, the parent has exactly one verified attempt and no other attempt stays open

#### Scenario: Request lost (failure)

- **WHEN** the parent's `request_offer` is dropped
- **THEN** the baby offers unasked after 2.5 s, the parent builds the attempt with a fresh `aid`, both are `connected` by t = 10 s, and the level stays 0

#### Scenario: Offer answers an older request

- **WHEN** the parent has request `r2` open and an offer with `re = r1` arrives
- **THEN** the parent builds an attempt with a fresh `aid`, keeps `r2` open until a matching offer arrives or an attempt verifies, and then drops it

### Requirement: Offer grace period

A baby that sees a parent present SHALL wait a short grace period (2.5 s) for that parent's `request_offer` before it offers unasked, so that a clean setup builds one attempt per side.

#### Scenario: Clean setup builds one attempt

- **WHEN** a baby and a parent start together over the project server alone, over the project server and an own relay, or with an own relay that is down for the whole run, and nothing else fails
- **THEN** each core emits exactly one `create_attempt` and is `connected` within 10 s, without a replaced attempt

### Requirement: Accepted signaling senders

Offers and candidates SHALL be accepted only from envelopes that authenticate under the pairing's envelope key, carry the peer's role and the receiver's current session, and, once the pairing is pinned, a valid pin tag of the peer role. The wire `aid` SHALL only filter stale candidates and SHALL never be a trust decision.

#### Scenario: Stranger in the room

- **WHEN** a client without the pairing key sends the parent an offer through any mailbox
- **THEN** the parent emits no `create_attempt` and its state does not change

#### Scenario: Envelope from an old session

- **WHEN** the baby confirmed a new session and a correctly sealed offer from the previous session arrives
- **THEN** the offer is dropped

#### Scenario: Reflected envelope

- **WHEN** a device's own offer comes back to it with its own role
- **THEN** it is dropped

#### Scenario: PSK holder after pinning

- **WHEN** after pinning a device that knows the PSK but has no valid parent pin tag sends an offer
- **THEN** it is dropped

#### Scenario: Known aid from a stranger

- **WHEN** a stranger sends an ICE candidate with exactly the `aid` of the live unverified attempt
- **THEN** no `add_ice_candidate` is emitted

### Requirement: Deterministic attempt identity

Attempts SHALL be identified by a local `u32` handle between core and platform and by a 128-bit wire `aid` drawn from a PRNG seeded by `start{entropy}`, so that recorded traces replay deterministically. Envelope nonces, session nonces and the parent secret SHALL come from a separate cryptographic generator seeded by 32 random bytes in the `Link` configuration, freshly drawn by the platform for every run; only simulation traces with test keys SHALL record that seed.

#### Scenario: Trace replay

- **WHEN** every committed simulation trace is replayed with its recorded `start` entropy and seed
- **THEN** each replay produces identical `aid` values, envelope nonces and actions

#### Scenario: Missing seed

- **WHEN** a platform constructs a `Link` with a seed of 0, 1, 31, 33 or 64 bytes, or with a configuration without the seed field
- **THEN** construction fails with `InvalidSeed`, or the configuration does not parse

### Requirement: Bidirectional heartbeat

Both sides SHALL send `heartbeat` over the DataChannel every `heartbeat_interval_ms` (default 5 s, configurable 5–10 s). Each heartbeat SHALL carry the `seq` of the last heartbeat received from the peer (`ack`) and the milliseconds it held that value before sending (`ack_hold_ms`). The heartbeat `t` field SHALL be opaque to the receiver. `last_alive` SHALL be the time of the last DataChannel message from the peer, and all escalation timing SHALL be measured from it.

#### Scenario: Baby learns whether a parent listens

- **WHEN** from t = 20 s the parent's heartbeats stop reaching the baby while the baby's direction stays intact
- **THEN** the baby detects the loss 15 001 ms after the last message from the parent, as the parent would

#### Scenario: Heartbeat interval bounds

- **WHEN** a platform configures an interval of 4 999, 5 000, 10 000 or 10 001 ms
- **THEN** 4 999 and 10 001 are configuration errors, and 5 000 and 10 000 are valid with liveness 15 s and 25 s

#### Scenario: Opaque t

- **WHEN** a heartbeat arrives with `t` set to `"x"`, `-1` or a time one hour in the future
- **THEN** it keeps `last_alive` current like a normal heartbeat and changes neither the state nor the clock

#### Scenario: Round-trip time without synchronised clocks

- **WHEN** a heartbeat arrives whose `ack` names a heartbeat this side sent
- **THEN** the core computes the round-trip time as now minus that send time minus `ack_hold_ms`

### Requirement: Loss detection

A verified attempt SHALL be considered lost when its peer connection is `failed` or `closed`, its DataChannel closes, or no DataChannel message arrives for `liveness_ms = 2 × interval + 5 s` (15 s default, 25 s maximum). The `disconnected` state alone, absence from a relay room and the closing of mailboxes SHALL NOT count as loss.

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

### Requirement: Configuration invariants

The `Link` SHALL reject a configuration where `heartbeat_interval_ms` is outside 5–10 s, where `liveness_ms > alarm_after_ms − 20 s`, or where `alarm_after_ms` is not below the level-3 threshold (180 s), or where `noise_hold_ms` is outside 1–15 s.

#### Scenario: Alarm at the level-3 threshold

- **WHEN** a platform configures `alarm_after_ms` = 180 000 or 179 999
- **THEN** 180 000 is rejected and 179 999 is valid

#### Scenario: Alarm too close to liveness

- **WHEN** a platform configures an interval of 5 s (liveness 15 s) with `alarm_after_ms` = 34 999 or 35 000
- **THEN** 34 999 is rejected and 35 000 is valid

### Requirement: Attempt scheduling

Delays before a new attempt SHALL be 0, 1, 2, 4, 8 s and then 15 s (cap); after 10 minutes without success the cap SHALL rise to 30 s. The backoff SHALL reset after a verified attempt and SHALL reset with an immediate retry on `network_available`, when a mailbox reopens, and when the peer announces a new session. An attempt not verified within 20 s SHALL be abandoned.

#### Scenario: Wi-Fi returns

- **WHEN** the platform reports `network_available` during a 15 s backoff wait
- **THEN** `create_attempt` is emitted in the same input, after 0 ms

#### Scenario: Backoff schedule

- **WHEN** successive attempts stay unanswered and are abandoned after 20 s each
- **THEN** the gaps before the following attempts are 0, 1, 2, 4, 8, 15 and 15 s

#### Scenario: Long outage cap

- **WHEN** attempts have failed for more than 10 minutes
- **THEN** the gaps are 30 s, and a verified attempt resets them to 0

#### Scenario: Unverified attempt is abandoned

- **WHEN** an attempt is created and never verifies
- **THEN** it is still open 19 999 ms after `create_attempt` and closed with `close_attempt` at 20 000 ms

#### Scenario: Other reset triggers

- **WHEN** during a 15 s wait a mailbox reopens, or the peer confirms a new session
- **THEN** a new attempt starts immediately in both cases

### Requirement: Error classification

A relay's errors `BABY_TAKEN`, `PARENT_CAP`, `NOT_JOINED` and `SIGNAL_TARGET_REQUIRED` SHALL be retryable at the mailbox layer. `UNSUPPORTED_PROTOCOL` as the reply to `hello` SHALL close only that mailbox. When every relay refuses it, a link that never verified its PSK SHALL end in `failed_needs_user{update_required}`; once paired before, the link SHALL set the sticky `update_required` hint, retry signaling every 30 s and never be terminal. After `welcome` the error SHALL be ignored.

#### Scenario: Stale baby socket

- **WHEN** a reconnecting baby is refused with `BABY_TAKEN` because its old socket is still registered
- **THEN** the `Link` retries and joins once server liveness has removed the old socket

#### Scenario: Outdated own relay while the project server works

- **WHEN** an own relay answers `hello` with `UNSUPPORTED_PROTOCOL` while the project server reaches the peer
- **THEN** only that mailbox closes, no `update_required` hint is set, the link becomes `connected` over the project server, and the own relay is retried every 30 s

#### Scenario: Every relay refuses at first pairing

- **WHEN** every relay answers `hello` with `UNSUPPORTED_PROTOCOL` on a link that never verified its PSK
- **THEN** the link ends in `failed_needs_user{update_required}`

#### Scenario: Relay rejects after loss

- **WHEN** a link that was paired before loses its attempt and every relay then answers `hello` with `UNSUPPORTED_PROTOCOL`
- **THEN** the sticky `update_required` hint is set, signaling is retried every 30 s, level 3 comes at 180 s, and the link is never terminal

#### Scenario: Signal target required

- **WHEN** a relay answers a send with `SIGNAL_TARGET_REQUIRED`
- **THEN** the mailbox stays open, the message is delivered again on the next send, and the link state does not change

### Requirement: Pairing mismatch handling

On a first pairing (the PSK never verified, `paired_before = false`) two consecutive mismatches of the pairing proof or the DTLS fingerprint binding SHALL end in `failed_needs_user` with key `pairing_key_mismatch`. After a successful pairing a mismatch SHALL never be terminal: it SHALL close that attempt, emit `security_warning`, and delay the next attempt by at least 15 s. `paired_before` SHALL be persisted by the platform so the rule survives a process restart.

#### Scenario: Certificate mismatch at first pairing

- **WHEN** both devices hold PSK A with `paired_before = false` and a man in the middle swaps the DTLS certificate, so attempts 1 and 2 fail with `dtls_fingerprint_mismatch`
- **THEN** within 10 s both reach `failed_needs_user{pairing_key_mismatch}` without `security_warning`, make no further attempt in the next 60 s, and reach `stopped` on `stop`

#### Scenario: Wrong code at first pairing

- **WHEN** the baby holds PSK A and the parent PSK B
- **THEN** after 70 s both are `connecting` at level 2 with cause `peer_absent`, no attempt and no mismatch event occurred, and only `here` was sent

#### Scenario: One mismatch, then success

- **WHEN** on a first pairing attempt 1 fails the pairing proof and attempt 2 verifies
- **THEN** the link is `connected` and was never `failed_needs_user`

#### Scenario: Spoofed mismatch after pairing

- **WHEN** with `paired_before = true` three pairing-proof mismatches happen in a row
- **THEN** each closes its attempt, the baby emits one `security_warning` per mismatch, the parent shows `wrong_key_attempt`, consecutive attempts are at least 15 s apart, and the link is never terminal

#### Scenario: Mismatch after a restart

- **WHEN** a link verified once, the process restarts with the persisted `paired_before = true`, and two mismatches follow
- **THEN** the link is not terminal and retries at least 15 s apart

### Requirement: Never give up while monitoring

The `Link` SHALL keep retrying while monitoring is on, unless the baby hub releases it while another parent link is trusted. From escalation level 2 it SHALL surface a troubleshooter while retrying, with the cause hint `server_unreachable` (no mailbox opens), `peer_absent` (a mailbox is open, the peer is neither `here` nor in the room), or `media_blocked` (offer and answer done, no verification after 3 attempts). "Try now" SHALL send `network_available`, which resets the backoff.

#### Scenario: Peer never arrives

- **WHEN** the parent starts alone with an open mailbox and no `here` arrives
- **THEN** level 2 with cause `peer_absent` comes 60 s after start and level 3 at 180 s, `here` keeps going at 5 s, 15 s and 60 s and then every 5 minutes for at least 10 minutes, and the link never reaches `failed_needs_user`

#### Scenario: Project server unreachable

- **WHEN** the project server is the only mailbox and it cannot be reached
- **THEN** the cause is `server_unreachable` from level 2 and the mailbox is reopened on the normal backoff, at most 15 s apart

#### Scenario: Media blocked

- **WHEN** offer and answer complete but media is blocked
- **THEN** after 3 unverified attempts and from level 2 the cause is `media_blocked`

### Requirement: Link states

The `Link` SHALL expose exactly the states `connecting` (never verified in this run), `connected`, `reconnecting`, `peer_stopped`, `failed_needs_user{key}` and `stopped`, and SHALL expose `last_alive_ms`, `down_since_ms` and `next_level_at_ms`, so the UI shows the outage and the next level without its own thresholds. Before the first verification escalation SHALL count from the start of the run. In `failed_needs_user` only `stop` SHALL have an effect.

#### Scenario: First start

- **WHEN** a link starts and no peer arrives for 70 s
- **THEN** its state is `connecting` and never `reconnecting`, `last_alive_ms` is empty, and level 2 came 60 s after start

#### Scenario: Last contact during an outage

- **WHEN** the last message arrived at T and a 90 s outage follows
- **THEN** the state is `reconnecting` and `last_alive_ms` is T for the whole outage

#### Scenario: Terminal state accepts only stop (failure)

- **WHEN** a link in `failed_needs_user` receives `network_available`, mailbox frames, attempt callbacks and ticks for 10 minutes, then `stop`
- **THEN** none of the earlier inputs produces an action or changes the state, and `stop` yields `stopped`

### Requirement: Escalation levels

While not connected, the core SHALL emit a level from `now − last_alive`: level 0 from 0 s, level 1 from 20 s, level 2 from `alarm_after_ms` (default 60 s) with `link_lost`, and level 3 from 180 s, and exactly one `link_lost` and one `link_restored` per outage. Before its first connection the parent's link SHALL stop at level 1 and run the not-connected chain; the baby's is not capped. Platforms SHALL only map the level to feedback. On real devices a 30 to 60 s outage MAY end either way.

#### Scenario: Short outage

- **WHEN** the baby's Wi-Fi is off for 20 s
- **THEN** the link recovers at level 1 at most and raises no `link_lost`

#### Scenario: Long outage

- **WHEN** the baby's Wi-Fi is off for 90 s
- **THEN** level 2 is raised at the latest at `last_alive` + 62 s with one `link_lost`, and `link_restored` follows recovery

#### Scenario: Grey zone

- **WHEN** an outage lasts 45 s in the core
- **THEN** the level reaches 1, no `link_lost` is raised, and `link_restored` follows recovery

#### Scenario: Baby device not started

- **WHEN** dad starts monitoring at 20:00:00 and the baby device is not started
- **THEN** the core emits level 1 at 20:00:20, soft chain tones at 20:00:15, 20:00:30, 20:00:45, 20:01:00, 20:01:15, 20:01:30, 20:01:45 and 20:02:00, then at 20:02:30, 20:03:00, 20:03:30, 20:04:00 and 20:04:30, the urgent tone with the prompt at 20:05:00 and the urgent tone at 20:05:30, and never level 2 or 3

#### Scenario: Parent device never arrives at the baby

- **WHEN** the baby device has monitored for 10 minutes and no saved parent device has connected
- **THEN** the baby's link is at level 3, plays no sound, and runs no not-connected chain

#### Scenario: Connected later

- **WHEN** the baby device starts at 20:07 after dad started monitoring at 20:00
- **THEN** the link connects and the chain ends

#### Scenario: Mum loses the connection after connecting

- **WHEN** mum's link connected at 21:00 and loses the connection at 23:00
- **THEN** level 1 follows at 23:00:20, level 2 at 23:01:00 and level 3 at 23:03:00

#### Scenario: Level thresholds

- **WHEN** `now − last_alive` is 19 999, 20 000, 59 999, 60 000, 179 999 or 180 000 ms
- **THEN** the levels are 0, 1, 1, 2, 2 and 3

#### Scenario: One alarm per outage

- **WHEN** an outage lasts 10 minutes and then recovers
- **THEN** exactly one `link_lost` and exactly one `link_restored` are emitted

### Requirement: Escalation feedback per device

The parent SHALL render level 0 blue and silent and level 1 orange, visual only, with a low-priority notification; levels 2 and 3 follow "Parent alarm levels 2 and 3". The baby SHALL show no edge mark at level 0, a dashed edge at level 1 and a slow dim frame pulse from level 2 (`connection-status`), and SHALL never use sound or vibration. The baby's parent-monitoring chip follows `connection-status` "Baby parent-monitoring chip", not the escalation level.

#### Scenario: Baby side during a long outage

- **WHEN** the baby's link reaches level 3
- **THEN** the baby still shows only the dim frame pulse, plays no sound and starts no vibration

#### Scenario: Short drop stays calm

- **WHEN** the parent's link has been down for 10 seconds
- **THEN** the parent shows the blue reconnecting state without sound, vibration or an alert notification, and the baby shows no edge mark and plays no sound

### Requirement: Deliberate stop is not an outage

`stop` SHALL send a stop notice over the DataChannel and every open mailbox before closing. On an authenticated stop notice for the current session the peer link SHALL close the verified attempt and go to `peer_stopped`: the parent raises one non-repeating alert, the baby shows its `connection-status` state silently, and no escalation runs. The link SHALL then reopen its mailboxes, create no attempt toward the stopped peer, until the peer announces a new session that confirms.

#### Scenario: Baby is stopped on purpose

- **WHEN** the baby user stops monitoring and later starts it again
- **THEN** the parent shows exactly one "baby unit stopped monitoring" alert, stays at level 0 for 300 s without `link_lost`, makes no attempt toward the stopped baby for 30 s, and is `connected` within 20 s of the restart without `link_lost` or `link_restored`

#### Scenario: Parent is stopped on purpose

- **WHEN** the parent user stops monitoring
- **THEN** the baby is `peer_stopped` at level 0

#### Scenario: Stop notice lost (failure)

- **WHEN** the baby is stopped while its network is already gone, so the notice never reaches the parent
- **THEN** the parent treats it as an outage: `reconnecting`, level 2 at the latest at `last_alive` + 62 s and `link_lost`

#### Scenario: One of two parents stops

- **WHEN** parent B stops monitoring while parent A's link is trusted
- **THEN** the baby unit releases B's link at once and A stays connected

### Requirement: Authenticated signaling stop

A stop notice sent through a mailbox SHALL be a sealed envelope bound to the receiver's current session (`signaling-mailboxes`). Stop notices that fail authentication, name another recipient session, come from a sender session that is not the peer's current confirmed session, or repeat an envelope id SHALL be ignored, so a mailbox cannot mute escalation, including by replaying a stored stop after a restart.

#### Scenario: Relay forges a stop

- **WHEN** a mailbox injects a stop notice that does not authenticate
- **THEN** the parent ignores it and raises level 2 at the latest at `last_alive` + 62 s

#### Scenario: Stored stop after a restart

- **WHEN** a relay serves an authentic stop notice from an earlier session to a restarted parent
- **THEN** the parent ignores it and raises level 2 at the latest at `last_alive` + 62 s

#### Scenario: Stored stop from a retired sender session

- **WHEN** a mailbox injects an authentic stop from a baby session that has since been replaced by a new one
- **THEN** the parent ignores it and raises level 2 at the latest at `last_alive` + 62 s

#### Scenario: Replayed stop

- **WHEN** a real stop was delivered and the same envelope id arrives again after the restart
- **THEN** nothing changes

#### Scenario: Stop for another session

- **WHEN** a real stop addressed to an earlier parent session arrives
- **THEN** the parent ignores it

### Requirement: Acknowledge and snooze

The parent input `acknowledge_alarm` SHALL silence sound and vibration of levels 2 and 3 for 5 minutes while the state stays red and the level holds at 2, even past 180 s; if the link is still down afterwards the level SHALL jump straight to 3. The input SHALL be ignored below level 2 and on the baby, and cleared on recovery. Snooze SHALL affect noise alerts only, never escalation levels 1–3.

#### Scenario: Parent is checking

- **WHEN** the parent acknowledges a level-2 alarm after 80 s of outage and the link stays down
- **THEN** the link stays at level 2, silent and red, until acknowledgment + 299 999 ms, and reaches level 3 at acknowledgment + 300 000 ms

#### Scenario: Acknowledge below level 2 (failure)

- **WHEN** the parent acknowledges at 10 s of outage, at level 0
- **THEN** the input is ignored and no `alarm_acknowledged` follows

#### Scenario: Acknowledge on the baby

- **WHEN** the baby receives `acknowledge_alarm`
- **THEN** it has no effect

#### Scenario: Acknowledgment cleared on recovery

- **WHEN** an acknowledged outage recovers and a new outage follows
- **THEN** level 2 alarms normally at 60 s of the new outage

#### Scenario: Snooze never mutes escalation (failure)

- **WHEN** a noise snooze of 10 minutes is active and the link fails
- **THEN** level 2 and `link_lost` still come at 60 s

### Requirement: Restoration

After a verified attempt following level ≥ 1 the `Link` SHALL emit `link_restored{down_ms}` and stop alarm sound and vibration, and the parent SHALL show how long the baby was not monitored. `down_ms` SHALL run from `last_alive` to the new verification. Listen intent SHALL be re-sent after recovery if `down_ms` is below 60 000 and reset to off otherwise.

#### Scenario: Listen mode after a short outage

- **WHEN** the parent was listening and the link recovers after 30 s
- **THEN** listening resumes without a new tap, the baby's microphone is on again, and no `listen_changed` is emitted

#### Scenario: Listen mode after a long outage (failure)

- **WHEN** the parent was listening and the link recovers after 90 s
- **THEN** listening is off, exactly one `listen_changed{false}` is emitted, and the baby's microphone is off

#### Scenario: 60-second boundary

- **WHEN** the parent was listening and the link recovers with `down_ms` 59 999 or 60 000
- **THEN** listening resumes at 59 999 and is reset at 60 000

#### Scenario: Restored reports down time

- **WHEN** the last DataChannel message arrived at T and the next attempt verifies at T + 97 500 ms
- **THEN** the `Link` emits `link_restored{down_ms: 97500}` and alarm output ends

### Requirement: Missed events

The baby SHALL buffer noise events while not connected (count, maximum level, relative offsets; never audio) and send `missed_events{complete}` after verification. `complete` SHALL be true only when audio samples covered the whole outage without a gap above 2 000 ms. The parent SHALL show a count only when `complete`.

#### Scenario: Baby process restarted during the outage

- **WHEN** the baby process restarts while the link is down
- **THEN** the missed-events report is sent with `complete = false` and the parent shows only the unmonitored duration

#### Scenario: Noise during a fully covered outage

- **WHEN** an outage of at least 30 s has continuous samples and at least one loud event
- **THEN** the report has `complete = true`, a count of at least 1 and a maximum level of at least 0.5, and carries no audio

#### Scenario: Audio gap boundary (failure)

- **WHEN** the largest sample gap during the outage is 2 000 ms or 2 001 ms
- **THEN** the report is `complete = true` at 2 000 ms and `complete = false` at 2 001 ms

#### Scenario: No samples at all (failure)

- **WHEN** no audio sample arrives during the outage
- **THEN** the report is `complete = false`

### Requirement: Signaling transport liveness

On a relay mailbox, clients SHALL send an application `ping` every 15 s and treat a socket without any message for 35 s as dead. Mailbox loss while an attempt is verified SHALL NOT count as monitoring loss.

#### Scenario: Signaling drops, media continues

- **WHEN** a mailbox socket dies during the probe of a verified link
- **THEN** the link state stays `connected`

#### Scenario: Half-open relay socket in a browser

- **WHEN** while the link is down a relay socket stops delivering without closing
- **THEN** it is still open 34 999 ms after its last message, and at 35 000 ms the core emits `close_mailbox` and opens it again

#### Scenario: Ping cadence

- **WHEN** a mailbox stays open and quiet
- **THEN** exactly one `ping` is sent every 15 000 ms

### Requirement: Clock and time jumps

The core clock SHALL be monotonic milliseconds that include deep sleep (Android `SystemClock.elapsedRealtime()`; web `Date.now()` clamped never to go backwards), ticked at least every 500 ms while monitoring. Doze gaps SHALL be treated as time jumps. An input with an earlier time than the previous one SHALL count as the previous time.

#### Scenario: Ten-minute Doze gap

- **WHEN** the next tick arrives 600 000 ms after the previous one and the peer's next message arrives within the liveness window
- **THEN** the link stays `connected` and raises no `link_lost`

#### Scenario: Ten-minute Doze gap, peer gone (failure)

- **WHEN** the same gap occurs and no message from the peer follows
- **THEN** the link escalates as normal and recovers once the peer returns

#### Scenario: Clock runs backwards (failure)

- **WHEN** an input carries a smaller time than the previous one
- **THEN** the core treats it as the previous time with no jump in level or timers, and the web clock never returns a smaller value

### Requirement: Wall clock input

The platform SHALL report the wall clock in Unix seconds at start, every 60 seconds and after a time change. The core SHALL use it only for the invite expiry, the pin window and the clock comparison with the peer, never for liveness, escalation or any mailbox. Clocks count as skewed when they differ by more than 600 s.

#### Scenario: Wall clock jumps by an hour

- **WHEN** the wall clock of a verified link jumps by +3 600 s or −3 600 s
- **THEN** liveness and the level are unchanged, no `open_mailbox` and no event follow

#### Scenario: Clocks of the two devices disagree

- **WHEN** a `here` of the peer's confirmed session carries a wall clock 601 s or 600 s from this device's
- **THEN** at 601 s both devices raise the `clock_skew` hint and at 600 s neither does, and signaling and escalation are unaffected

### Requirement: Process death

The parent foreground service SHALL be sticky and resume monitoring from the persisted, encrypted pairing. When the OS kills the baby process, the baby SHALL post a "tap to resume monitoring" notification where possible, and the parent SHALL escalate as usual meanwhile. The parent setup screen SHALL state that alerts arrive only on this parent device, the single point of failure for alerting.

#### Scenario: OS kills the baby process

- **WHEN** the baby process is force-stopped
- **THEN** the parent raises `link_lost` at most 75 s later and level 3 at 180 s, held until the baby app runs again

#### Scenario: Baby cannot restart monitoring (failure)

- **WHEN** the baby service starts without a readable pairing or its foreground service is refused
- **THEN** it posts exactly one `babyResume` notification and ends, while the parent role never posts it

#### Scenario: Parent service is sticky

- **WHEN** the parent service runs with a valid pairing, and later after `stop`
- **THEN** it returns `START_STICKY` and monitoring runs again, and after `stop` it returns `START_NOT_STICKY`

#### Scenario: Onboarding names the single point of failure

- **WHEN** the user sets up a parent device on Android or the web
- **THEN** the setup screen shows one catalogue sentence that alerts arrive only on this parent device, found by test id

#### Scenario: Resume with two parents

- **WHEN** the baby resumes after process death and parent A reconnects within 20 s while parent B is still in backoff
- **THEN** B's link stays open for the 5-minute grace period and B reconnects without a rejoin

### Requirement: Sans-IO interface contract

The `Link` SHALL be driven only through serde-JSON inputs and actions (snake_case, `type`-tagged); `LinkInput` and `LinkAction` in `crates/guardedsleep-core/src/link/mod.rs` are the contract for every binding. The core SHALL export `message_keys()` so the i18n check can verify that each key exists in `locales/en.json`.

#### Scenario: Baby SDP would receive audio

- **WHEN** the baby platform reports a local description whose first audio m-line is `sendrecv`, `recvonly` or `inactive`
- **THEN** the attempt ends with `baby_sdp_bad_direction` and no offer leaves the device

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

### Requirement: Noise event lifecycle in the core

The parent core SHALL track its current noise event from non-probe noise alerts and loud peer heartbeats. A peer heartbeat SHALL count as loud when the baby's noise gate is loud at sending time, which the baby SHALL state in every heartbeat, or when its level is at or above the threshold. The event SHALL end 120 000 ms after the last loud signal, and the next noise alert SHALL start a new event with a fresh count and no acknowledgment.

#### Scenario: New event after quiet

- **WHEN** an event ended after 2 quiet minutes and noise returns
- **THEN** a new event starts with a fresh alert sequence and no reaction

#### Scenario: Quiet boundary

- **WHEN** the last loud signal arrived at L and the next noise alert arrives at L + 119 999 or at L + 120 000
- **THEN** at L + 119 999 it belongs to the same event and starts no new alert sequence, and at L + 120 000 a new event starts

#### Scenario: Loud heartbeat extends the event

- **WHEN** loud baby heartbeats keep arriving without a new noise alert
- **THEN** the event stays open and its alert sequence continues

#### Scenario: Short knocks never reach the parent

- **WHEN** two sounds of under 1 s each occur 30 s apart in the baby's room
- **THEN** no noise alert is sent and no noise event starts

#### Scenario: Crying in bursts after a pause ends (failure guard)

- **WHEN** noise alerts were paused, the child keeps crying in bursts with the gate loud throughout, and the pause ends while a heartbeat falls into a breath between bursts
- **THEN** the parent still treats the noise as ongoing and alerts

### Requirement: Outage timing fields

`down_since_ms` SHALL be the last contact, or the run start before any contact. `next_level_at_ms` SHALL be when the next level starts from the configured thresholds, and `None` while connected, at level 3, while acknowledged (`acknowledged_until` applies) and in `peer_stopped`, `failed_needs_user` and `stopped`. Both SHALL use the core clock, come from stored times and stay constant within a level.

#### Scenario: Status not re-emitted per tick

- **WHEN** the link stays at level 1 for 30 seconds of ticks
- **THEN** the core emits no new status, because `down_since_ms` and `next_level_at_ms` do not change

#### Scenario: Non-default alarm threshold

- **WHEN** `alarm_after_ms` is 45 s and the link reaches level 1 after a contact at time T
- **THEN** `down_since_ms` is T and `next_level_at_ms` is T + 45 s

#### Scenario: Acknowledged

- **WHEN** the parent acknowledges a level-2 alarm
- **THEN** `next_level_at_ms` is `None` and the UI shows when sound returns from `acknowledged_until`

#### Scenario: Never connected

- **WHEN** a link has run for 25 seconds without any contact
- **THEN** `down_since_ms` is the run start and `next_level_at_ms` is the run start plus `alarm_after_ms`

### Requirement: Parent alarm levels 2 and 3

The parent SHALL render level 2 red with repeating vibration, a full-screen alert and the soft tone of the chosen connection alarm tone every 10 s, and level 3 as an audible alarm that loops the alarm of the chosen connection alarm tone on the alarm stream with DND bypass (`parent-alerts` "Connection alarm tone").

#### Scenario: Alarm at level 3

- **WHEN** the link reaches level 3
- **THEN** the parent loops the alarm of the chosen connection alarm tone on the alarm stream with DND bypass

#### Scenario: Chosen tone at level 2

- **WHEN** the parent chose "Chime" and the link reaches level 2
- **THEN** the parent repeats the soft Chime tone every 10 s together with the vibration and the full-screen alert

#### Scenario: Soft tone at level 2

- **WHEN** the link reaches level 2
- **THEN** the parent shows red with repeating vibration and a full-screen alert and plays the soft tone of the chosen connection alarm tone every 10 s

### Requirement: Not-connected chain

Before the link has been connected once since monitoring started, the core SHALL emit, without raising the level, soft tones every 15 s from 15 s to 120 s and every 30 s from 150 s to 270 s, and at 300 s an urgent tone with a prompt, and then the urgent tone every 30 s until an action or a connection, measured from the run start or the last "Keep trying". A time jump SHALL yield one catch-up event, not a burst. "Keep trying" SHALL restart the chain and SHALL NOT touch the transport.

#### Scenario: Keep trying restarts the chain

- **WHEN** the prompt is shown at 20:05:00 and the user taps "Keep trying" at 20:05:20
- **THEN** the core emits soft chain tones at 20:05:35 and 20:05:50 and the urgent tone with the prompt at 20:10:20, and the transport attempt is unchanged

#### Scenario: Urgent tone repeats until an action

- **WHEN** the prompt of 20:05:00 stays unanswered
- **THEN** the core emits the urgent tone at 20:05:30, 20:06:00 and 20:06:30 and no soft tone, until "Keep trying", Stop or a connection

#### Scenario: Doze jump in the chain

- **WHEN** the device sleeps from 20:00:10 to 20:30:10 with no connection
- **THEN** the core emits one catch-up event on wake-up and the next one at the next slot after now, not one event per missed slot

#### Scenario: Stale prompt after connecting

- **WHEN** the link connects at 20:05:10 and the user taps "Keep trying" on the old prompt at 20:05:12
- **THEN** the core ignores the command and the link stays connected

### Requirement: Connected chime

When the link becomes connected, the core SHALL emit one connected-chime event after the persist-connected action and with the connected state.

#### Scenario: Chime on connection

- **WHEN** the link is proven and alive at 20:07
- **THEN** the core emits the persist-connected action, then the connected state and the connected-chime event, once

#### Scenario: Chime after a loss

- **WHEN** the link connected at 21:00, is lost at 23:00 and is proven and alive again at 23:00:40
- **THEN** the core emits the connected state and one connected-chime event

### Requirement: Connected since this start survives a restart

The platform SHALL store per pairing that the link has been connected since the user started monitoring, set when the pairing is first proven and alive and before "Connected" is shown, and cleared when the user stops. A run that resumes after a process restart SHALL start with this flag, so the core escalates fully. The web client keeps it in memory only.

#### Scenario: App killed in the night (failure guard)

- **WHEN** mum's link connected at 21:00, the system kills the app at 02:00, it resumes by itself and the baby device is unreachable
- **THEN** the resumed link escalates to level 3 as before, not with the quiet reminder

#### Scenario: New evening, new quiet phase

- **WHEN** mum stops monitoring at 07:00 and starts again at 20:00
- **THEN** the new run is quiet until its first connection

#### Scenario: Killed right after connecting (failure guard)

- **WHEN** mum's link connects at 21:00:00, the monitor shows "Connected" and the system kills the app at 21:00:01
- **THEN** the resumed run escalates fully when the baby device is unreachable

#### Scenario: Web page reloaded

- **WHEN** a web parent connected at 21:00 and the page is reloaded at 22:00
- **THEN** monitoring has stopped as before, and a new start is quiet until its first connection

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

### Requirement: Answers name their offer

An answer SHALL carry `re` set to the `aid` of the offer it answers, and the baby SHALL drop an answer whose `re` does not match the `aid` of its live attempt. There is no fallback for answers without `re`.

#### Scenario: Late answer for a replaced attempt

- **WHEN** the baby's attempt 2 is waiting for its answer and an answer with `re` set to attempt 1's `aid` arrives first
- **THEN** the baby drops it, binds the answer with attempt 2's `aid`, and attempt 2 verifies without timing out

#### Scenario: Answer without re (failure)

- **WHEN** an authenticated answer without `re` reaches the baby
- **THEN** the baby drops it and its live attempt stays waiting

### Requirement: Baby hub

While monitoring, the baby unit SHALL run one core `Link` per saved parent pairing, at most 10, under one sans-IO core baby hub that owns every rule between them, and SHALL trust at most 2 parent links at the same time. Platforms SHALL feed and execute the hub's link-tagged inputs and actions and SHALL NOT start, stop or prioritise links on their own. A parent link counts as trusted only while its attempt is pin-proven and alive.

#### Scenario: Two saved parents

- **WHEN** a baby unit with two saved parent pairings starts monitoring
- **THEN** the hub creates two links, each with its own room and mailboxes

#### Scenario: Grandma alone

- **WHEN** a baby unit with 4 saved parent pairings starts at 19:00 and only grandma connects at 19:01
- **THEN** grandma is trusted and hears alerts, and nothing was chosen on the baby unit

#### Scenario: Mum and dad connect

- **WHEN** a baby unit with 5 saved parent pairings starts and mum and dad connect in the join window at 21:00
- **THEN** mum and dad are trusted and both receive alerts

#### Scenario: Two parent pairings

- **WHEN** a baby unit with two parent pairings starts monitoring
- **THEN** the hub creates two links, each with its own room and mailboxes

### Requirement: Released link

The hub SHALL release a link by closing its attempt and mailboxes without a stop notice, so the parent treats it as an outage on its own phone. A released link trusted in this session SHALL open its mailboxes for 60 seconds every 10 minutes, and at once while no parent link is trusted, so its parent can reconnect without help; one never trusted in this session SHALL stay closed until a rejoin. Which links were trusted in this session SHALL survive a restart of the baby unit's process.

#### Scenario: Release sends no stop notice

- **WHEN** the hub releases parent B's link
- **THEN** no stop notice is sent, and B's link treats it as a lost link

#### Scenario: Parent returns by itself

- **WHEN** dad was connected at 19:01, lost the network at 22:00 for 8 minutes and his grace ran out, and a place is free
- **THEN** dad reconnects at the next 60-second opening, within 10 minutes, without anyone asking

#### Scenario: No search for parents who never joined (failure)

- **WHEN** mum is connected all night and grandma, grandpa and the babysitter never joined
- **THEN** the baby unit never opens their links by itself after the join window

#### Scenario: Baby device Wi-Fi blip

- **WHEN** mum and dad are connected, grandma, who never joined, is monitoring, and the baby device's Wi-Fi drops for 1 minute at 23:00
- **THEN** mum and dad reconnect and grandma's link stays closed

#### Scenario: Baby app killed at 03:00 (failure guard)

- **WHEN** mum and dad were connected since 19:01, the system kills the baby app at 03:00 and it resumes by itself
- **THEN** mum and dad reconnect without help and grandma, who never joined, is not opened

#### Scenario: Never-trusted link stays closed

- **WHEN** a link was released at the end of the join window without ever being trusted
- **THEN** it opens no probe and opens its mailboxes only on a rejoin or at the next start of monitoring

### Requirement: Join window

The join window SHALL open when the baby unit starts monitoring and close at the later of 2 minutes after the start and 2 minutes after the first parent link became trusted. When it closes, every link that has not been trusted in this session SHALL be released and stay closed until a rejoin. Until the first parent link of the session is trusted, no link SHALL be released.

#### Scenario: Second parent stays away

- **WHEN** parent A is trusted 30 s after the start and parent B never connects
- **THEN** B's link is released 2 min 30 s after the start

#### Scenario: Nobody connects

- **WHEN** no parent is trusted within 2 minutes
- **THEN** both links keep waiting until a parent is trusted

#### Scenario: Grandma after the window

- **WHEN** the window closed at 19:02:30 with mum trusted and grandma starts at 21:00
- **THEN** the baby unit does not answer grandma until a rejoin opens her link

#### Scenario: Mum lets grandma join

- **WHEN** mum asks the baby unit at 21:01 to let another parent device join
- **THEN** grandma's link opens for 2 minutes and grandma connects

#### Scenario: Join from the baby device

- **WHEN** the user asks the unlocked baby unit to let another parent device join
- **THEN** every link that has not joined opens for 2 minutes

#### Scenario: Late second parent

- **WHEN** parent B starts monitoring 3 hours after the window closed and B was never trusted in this session
- **THEN** B connects only after a rejoin

### Requirement: Parent grace period

When a trusted parent link goes down while another parent link is trusted, the hub SHALL keep its place for 5 minutes and then release it. When the last trusted parent link goes down, the hub SHALL NOT release any link and SHALL hold no place for a link that is down, so the first parent link whose proof verifies gets a place.

#### Scenario: One parent's phone leaves

- **WHEN** both parents are connected and parent B's phone loses the network for 6 minutes
- **THEN** B's link is released after 5 minutes, parent A stays connected, and B's own link treats it as a lost link

#### Scenario: Back within the grace period

- **WHEN** parent B's phone returns after 3 minutes
- **THEN** B's link verifies a new attempt and both parents are connected again

#### Scenario: Last parent drops

- **WHEN** parent A is the only connected parent and loses the network, parent B was connected earlier tonight and grandma never joined
- **THEN** the baby unit keeps retrying A's link, B's link reopens, and grandma's link stays closed

#### Scenario: Grace keeps dad's place

- **WHEN** mum and dad are trusted, dad's network drops at 22:00, grandma starts monitoring in a rejoin window at 22:02, and starts again in another rejoin window at 22:06
- **THEN** grandma receives "places full" at 22:02 and connects at 22:06

#### Scenario: Nobody listening, first one wins (failure guard)

- **WHEN** mum and dad both lose the network at 22:00, grandma starts monitoring in a rejoin window opened on the baby device at 22:01, mum returns at 22:03 and dad at 22:04
- **THEN** grandma connects at once, mum takes the second place, and dad receives "places full"

#### Scenario: Both drop within A's grace

- **WHEN** parent A drops, then parent B drops 2 minutes later while A is still down
- **THEN** neither link is released at A's 5-minute mark, both places are free, and whichever parent connects first is served

### Requirement: Rejoin limits

The hub SHALL open a rejoin only while no rejoin window is open. A rejoin requested by a parent link SHALL be accepted at most 6 times per session; further parent requests SHALL be ignored. A rejoin from the unlocked baby unit SHALL NOT count towards this limit. An ignored request SHALL show nothing on the parent device.

#### Scenario: Rejoin all night (attack)

- **WHEN** a trusted parent device asks for a rejoin every 2 minutes all night
- **THEN** the baby unit opens 6 rejoin windows and ignores every later request from parent devices

#### Scenario: Request during an open window

- **WHEN** mum asks for a rejoin at 21:01 and dad asks again at 21:02
- **THEN** the window of 21:01 stays as it is and closes at 21:03

#### Scenario: Remote rejoin

- **WHEN** parent A asks the baby unit to let the other parent rejoin
- **THEN** B's link opens its mailboxes for 2 minutes and B can connect without touching the baby unit

### Requirement: Shared noise gate and event ids

The hub SHALL run one noise gate and one alert log for all parent links. Every noise event SHALL get an id made of a random nonce chosen at each start of the hub and a counter, carried in each `noise_alert`, so ids never repeat across restarts. A rejoining parent SHALL receive the missed events since its link was released in its missed-events list, and they SHALL NOT ring.

#### Scenario: Same event on both parents

- **WHEN** the room gets loud while both parents are connected
- **THEN** both receive a noise alert with the same event id

#### Scenario: Missed events after rejoin

- **WHEN** parent B rejoins after its link was released and a noise event happened meanwhile
- **THEN** B receives that event in its missed-events list and it does not ring

### Requirement: Link after a deliberate stop

After a deliberate stop the link SHALL reopen its mailboxes and wait until the peer announces a new session that confirms; on the baby unit, the hub SHALL instead release the link at once when another parent link is trusted.

#### Scenario: Baby waits for a new session

- **WHEN** the peer stopped on purpose and no other parent link is trusted
- **THEN** the link reopens its mailboxes and waits until the peer announces a new session that confirms

### Requirement: Grace period after the baby resumes

When the baby resumes, links that were trusted or in grace when it was interrupted SHALL start in the grace period instead of a new join window; links released after being trusted in the session SHALL start released with their probe due.

#### Scenario: Trusted parent starts in the grace period

- **WHEN** the baby resumes and a parent was trusted in the interrupted session
- **THEN** that parent's link starts in the grace period instead of a new join window

#### Scenario: Released parent returns after baby restart

- **WHEN** parent B was trusted, then released, and the baby process dies and resumes
- **THEN** B's link starts released with its probe due and B can reconnect, while a link never trusted in the session stays closed

### Requirement: Acknowledging a deliberate stop

The parent core SHALL accept an acknowledgment of a deliberate baby stop and SHALL stop monitoring for it only while the link is still `peer_stopped`. If the baby announced a new session and the link left `peer_stopped` before the acknowledgment, the acknowledgment SHALL be ignored and monitoring SHALL continue. No notification action SHALL send this acknowledgment.

#### Scenario: Baby stopped on purpose

- **WHEN** the link is `peer_stopped` and the parent acknowledges the stop
- **THEN** the parent stops monitoring

#### Scenario: Baby restarted before the tap (failure)

- **WHEN** the baby restarted monitoring and the link is connecting or connected again when the parent's acknowledgment arrives
- **THEN** the parent keeps monitoring

### Requirement: Baby waits after a parent stop

After an authenticated stop notice from the parent ("Deliberate stop is not an outage"), the baby unit SHALL keep monitoring with the microphone on and its link waiting for the parent, SHALL NOT stop itself on a timer, and SHALL say in plain words that the parent device stopped and that this device keeps listening and waits for it. When the parent starts again, the link SHALL connect without any action on the baby unit.

#### Scenario: Parent stops for a while

- **WHEN** the parent stops monitoring on purpose
- **THEN** the baby unit shows that the parent device stopped and that it waits with the microphone on, and it keeps running

#### Scenario: Parent resumes

- **WHEN** the parent taps Start on the same connection after a deliberate stop
- **THEN** the link connects and nobody has to touch the baby unit

### Requirement: Link quality from the alert path

The core SHALL rate a verified link as `good`, `slow` with an expected alert delay in whole seconds, or `poor`, over a 2-minute window, from heartbeat round-trip times and late heartbeats (gap above interval + 2 s). Where the platform reports them every 5 s, the ICE candidate-pair round-trip time, consent replies and the local candidate type (never addresses) SHALL be added, and RTP loss while audio flows. The rating SHALL NOT need audio or ICE statistics.

#### Scenario: Quiet night on a good network

- **WHEN** no audio flows for an hour and heartbeats return within 100 ms
- **THEN** the link stays rated `good`

#### Scenario: Browser without ICE statistics

- **WHEN** the platform reports no ICE round-trip time or consent counters
- **THEN** the core rates the link from heartbeats alone

### Requirement: Link quality thresholds

`good` SHALL need a p90 round-trip time below 400 ms and no late heartbeat. `poor` SHALL follow from a p90 above 2 s, two late heartbeats, consent replies below 70 % (over the 2-minute window, or over the last 30 s with one reply allowed to be in flight) or RTP loss of 10 % or more. Everything between SHALL be `slow`. A better rating SHALL apply only after 60 s in it; a worse one at once.

#### Scenario: Congested mobile cell

- **WHEN** heartbeat round-trip times rise to 1.5 s without any loss
- **THEN** the link is rated `slow` with an expected delay of 2 s within two heartbeats

#### Scenario: Short recovery

- **WHEN** a `slow` link returns to fast heartbeats for 30 s
- **THEN** it stays rated `slow` until 60 s have passed

#### Scenario: Consent reply still in flight

- **WHEN** for some minutes the 5 s reports alternate between 2 consent checks with 1 reply and 2 checks with 3 replies
- **THEN** the link stays rated `good`

#### Scenario: Consent replies stop

- **WHEN** after 2 minutes in which every consent check was answered, no reply arrives any more
- **THEN** the link is rated `poor` within 15 s

### Requirement: Places full

When 2 places are held, the hub SHALL answer a further parent link whose pairing proof verified with a "places full" outcome bound to that attempt and authenticated with the parent's pinned secret, and SHALL then close that link's window. At a first connection after pairing, the baby unit SHALL keep the pin and answer "places full" instead of confirming it. A parent SHALL accept it only after verifying it for the current attempt. Any other attempt SHALL receive no "places full".

#### Scenario: Grandma joins while mum and dad listen

- **WHEN** mum and dad are trusted and grandma connects in a rejoin window at 21:05
- **THEN** grandma's device receives "places full" and stops monitoring, without a connection alarm and without escalation

#### Scenario: New parent paired a minute ago (failure)

- **WHEN** two parents hold both places and a parent device paired a minute ago makes its first connection
- **THEN** it receives "places full" and is not trusted, both devices keep the pairing, and it connects in a later open window without a new code

#### Scenario: Forged places full from an old pairing (attack)

- **WHEN** a device holding an old pairing of the baby device acts as the baby device and sends "places full" to dad's device
- **THEN** dad's device ignores it and keeps trying to connect

#### Scenario: Replayed places full (attack)

- **WHEN** a relay replays a "places full" from an earlier attempt to dad's device
- **THEN** dad's device ignores it

#### Scenario: Stranger probes a full baby device (attack)

- **WHEN** both places are held and a device without a valid pairing proof joins the room of a saved pairing
- **THEN** it receives no "places full" and no message that reveals how many parent devices are connected

### Requirement: Places full ends only a session that never connected

A parent link SHALL treat "places full" as the end of its session only when it has not been connected since the user started monitoring, counting a run that resumes with that flag set; it SHALL then stop without escalation, clear its resume state and SHALL NOT retry by itself, also after a process restart, as an exception to "Never give up while monitoring". A parent link connected since its start SHALL keep retrying and escalating as usual.

#### Scenario: Grandma stays on Home

- **WHEN** grandma's device received "places full" and dad stops monitoring at 23:00
- **THEN** grandma's device stays on Home, and it connects only when grandma starts it again in a join or rejoin window

#### Scenario: Mum after a restart (failure guard)

- **WHEN** mum's device was connected at 21:00, the app was killed at 01:00 and resumed by itself, and grandma took the free place in the meantime
- **THEN** mum's device ignores "places full" and escalates as a lost connection

#### Scenario: Grandma's app killed on the notice (failure guard)

- **WHEN** grandma's device shows the "places full" notice and the system kills the app
- **THEN** the app does not resume monitoring by itself

### Requirement: Forgetting a parent link that is not connected

While monitoring, the hub SHALL drop a parent link that is not trusted when its pairing is forgotten: it SHALL close that link's attempt, mailboxes, project-server room and LAN admission for good, drop the link's key material, and SHALL never accept that parent again, while every other link stays unchanged. A trusted link SHALL NOT be dropped this way.

#### Scenario: Forget B while A keeps listening

- **WHEN** the baby hub trusts parent A, parent B is saved but not connected, and the user forgets B
- **THEN** B's link is closed for good, B's pairing and key are deleted, and A stays trusted without interruption

#### Scenario: Forgotten parent can no longer connect (failure)

- **WHEN** parent B, forgotten while the baby device monitors, tries to connect again over the internet or the LAN, in the same session or later
- **THEN** the baby device never accepts B

#### Scenario: Connected parent is not dropped

- **WHEN** the platform asks the hub to drop parent A while A is trusted
- **THEN** the hub refuses, and A stays trusted

### Requirement: A removed pairing leaves a tombstone, not a place

When a manager removes a parent that is not connected, the hub SHALL delete that parent's pairing from the saved list, end its child state, and keep a tombstone (`parent-manager`). A tombstone SHALL hold no place, SHALL receive no media, alert or status, and SHALL open only where a saved pairing would: the join window and a rejoin window. A verified attempt on a tombstone SHALL end in the existing refusal phase with the outcome "removed" and then release the link, never in a session.

#### Scenario: Tombstone answers once

- **WHEN** the removed tablet reaches the baby unit in the join window
- **THEN** the hub answers "removed" through the refusal phase, drops the tombstone and releases the link

#### Scenario: No place, no audio (failure guard)

- **WHEN** a tombstone exists and the baby makes noise
- **THEN** the tombstone receives nothing and holds no place

#### Scenario: Removal does not touch running links (failure guard)

- **WHEN** mum removes grandma's tablet while mum and dad are connected
- **THEN** mum's and dad's links, child states and alerts continue without a break

### Requirement: Join-window links open in waves

The hub SHALL open at most 5 links at once in the join window, and open the next saved pairings, in order, as soon as one has answered or after 20 seconds, so that up to 10 saved pairings never exceed the signaling limits of one address. Links trusted tonight keep the open-for-60-seconds-every-10-minutes rule and are not part of a wave.

#### Scenario: Ten saved, one mailbox

- **WHEN** 10 parent devices are saved and the join window opens
- **THEN** the hub opens 5 links first and the next 5 within 20 seconds, and no room limit of the project server is hit

#### Scenario: Nobody answers

- **WHEN** the first wave of 5 gets no answer
- **THEN** the second wave opens after 20 seconds

### Requirement: Remote noise gate message

A parent SHALL set its own link's noise gate with one DataChannel message `set_noise_gate` carrying an optional `threshold` and `hold_ms`, at least one present; an absent field stays unchanged. Present fields SHALL be finite JSON numbers, unknown fields are ignored, and an oversized frame is dropped before parsing. The baby core SHALL validate present fields all or nothing with the local `SetNoiseGate` ranges and drop an invalid message without an event or log line.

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

The baby core SHALL check each message per link against live state: current, verified, alive attempt, parent in the current pin set, proof passed on this attempt. It SHALL handle it only after the proof gate, and the signaling envelope decoder SHALL reject its type structurally. It SHALL set that link's threshold and hold time and nothing else; a replay is idempotent.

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

### Requirement: Per-link gates in the hub

A baby hub SHALL run one noise gate per parent link on the same microphone levels, with that link's own threshold and hold time and its own audio tail. A link that accepts `set_noise_gate` SHALL change only its own gate, and the hub SHALL NOT copy one link's parameters to another. The microphone path of a link SHALL open only while that link's gate is loud (or for Listen or a probe).

#### Scenario: Two links, two gates

- **WHEN** a hub with two trusted parents takes a change from the second link
- **THEN** only the second link's gate and status change and the first keeps its values

#### Scenario: One level, two decisions

- **WHEN** one microphone sample is above link A's threshold and below link B's
- **THEN** A's gate counts it loud and B's does not

#### Scenario: Microphone path per link

- **WHEN** only A's gate is loud
- **THEN** audio flows to A and not to B

#### Scenario: Two parents with different values from the start

- **WHEN** a hub is built with two links whose configurations carry different thresholds
- **THEN** each link's gate starts with its own configuration, not the first link's

#### Scenario: A talk pauses every gate

- **WHEN** parent A talks and the talk pauses noise detection
- **THEN** every link's gate restarts when the talk ends and B's gate does not open on A's voice

#### Scenario: Local change before any own setting

- **WHEN** the baby user changes the threshold and no parent has its own values
- **THEN** every link's gate follows it, as before this change

#### Scenario: Link leaves the hub

- **WHEN** a link closes or the parent is forgotten
- **THEN** its gate is dropped and the others continue unchanged

### Requirement: Remote noise gate rate limit

The baby unit SHALL apply at most one message per parent link (across attempts) every 750 ms, and a dropped message SHALL NOT start the timer. The parent core SHALL refuse a request less than 1 000 ms after its last one, without sending it.

#### Scenario: Baby rate limit boundaries

- **WHEN** the parent sends at t0, t0 + 749 ms and t0 + 750 ms
- **THEN** the baby unit applies the first and the third and does not let the second move its timer

#### Scenario: Legal request survives jitter

- **WHEN** the parent sends exactly 1 000 ms apart and the second arrives 800 ms after the first
- **THEN** the baby unit applies it

#### Scenario: Parent core refuses a request that comes too soon

- **WHEN** the parent asks again 500 ms after a request
- **THEN** nothing is sent, the parent shows that it is too soon and the first request stays pending

#### Scenario: Reconnecting does not reset the limit

- **WHEN** a parent's link drops, a new attempt is verified and pin-proven, and it sends 400 ms after its last applied message
- **THEN** the baby unit drops the message, because the limit is kept per link across attempts

#### Scenario: An unproven link does not consume the limit

- **WHEN** a link still owing its proof sends the message before a proven link sends
- **THEN** the message is dropped before any timer starts and the proven link's limit is unchanged

#### Scenario: Each parent link has its own limit

- **WHEN** parent A sends at t0 and parent B at t0 + 100 ms
- **THEN** the baby unit applies both, each to its own link

### Requirement: Window value in the gate message and the status

The remote gate request `set_noise_gate` SHALL accept an optional `window_ms`, and `DeviceStatus` SHALL carry an optional `noise_window_ms`, both between 2 000 and 60 000 ms. A request without `window_ms` SHALL leave the window as it is. An invalid request SHALL be rejected as a whole: the baby changes nothing and sends no status, and the parent marks the request failed when its timer runs out.

#### Scenario: Request without a window

- **WHEN** a parent sends `set_noise_gate` with a threshold and a hold time of 5 000 ms and no `window_ms`, and the stored window is 30 000 ms
- **THEN** the gate applies the threshold and hold time, the window stays 30 000 ms and the status reports applied

#### Scenario: Request with a window

- **WHEN** a parent sends `set_noise_gate` with `window_ms` 10 000 and a hold time of 5 000 ms
- **THEN** the status reports `noise_window_ms` 10 000

#### Scenario: Invalid window rejected

- **WHEN** a parent sends `window_ms` 9 000 with a hold time of 5 000 ms
- **THEN** nothing changes, the baby sends no status and the parent marks the request failed when its timer runs out

#### Scenario: Odd window values rejected

- **WHEN** a request carries `window_ms` as NaN, 1e400, -0.0, a subnormal number, a string or 60 001
- **THEN** the whole request is rejected, nothing changes and the link stays up

#### Scenario: Window of each parent is separate

- **WHEN** parent A sets the window to 10 seconds
- **THEN** the status for parent B still shows its own window

### Requirement: Old baby without a window

A status without `noise_window_ms`, or with a value out of range or of the wrong type, SHALL be read as an old baby: the parent SHALL show no window setting and send no `window_ms`, and the status as a whole SHALL NOT be rejected. An old baby SHALL keep the old rule only.

#### Scenario: Old baby device

- **WHEN** a baby without the window field sends a status without `noise_window_ms`
- **THEN** the parent shows no window setting for that baby and sends no `window_ms`

#### Scenario: Status window out of range is ignored

- **WHEN** a status carries `noise_window_ms` 70 000 or a string
- **THEN** the parent treats the baby as an old baby, the rest of the status is used, and the link stays up

### Requirement: Re-report marker on the noise alert

Every `noise_alert` SHALL carry the baby's per-link event number. A short re-report SHALL carry an optional `reopen` marker and the event number of the link's latest full alarm, and SHALL NOT take a new number. A full alarm, also one inside the event window, SHALL carry no marker. The core vectors SHALL cover the alert with and without the marker and a negative vector for a marker of the wrong type.

#### Scenario: Re-report carries the marker

- **WHEN** a gate re-reports inside the event window
- **THEN** the `noise_alert` has `reopen` true and the event number of the latest full alarm of that link, and the event number counter does not advance

#### Scenario: Normal alert has no marker

- **WHEN** a gate opens after the hold time and no event window is open
- **THEN** the `noise_alert` has no `reopen`

#### Scenario: Full alarm inside the event window has no marker

- **WHEN** the loud time since the gate turned quiet reaches the hold time inside the event window
- **THEN** the `noise_alert` has no `reopen` and the next event number

#### Scenario: Wrong marker type rejected

- **WHEN** a `noise_alert` carries `reopen` as a string
- **THEN** the message is rejected as invalid

### Requirement: A failing core ends the run loudly

The Android platform SHALL end a run when the core throws an unexpected exception while it handles an input, and SHALL report the run as `failed_needs_user` before the teardown, so the parent's connection alarm and the baby's own screen tell the user. It SHALL NOT go on silently, retry or restart on a timer, and it SHALL log only the exception class. Under a baby hub only the failing link ends. An exception from a platform task the runner posted keeps its tolerant handling.

#### Scenario: A core exception ends the run as a failure

- **WHEN** the core throws an unexpected exception while handling an input
- **THEN** the run reports `failed_needs_user` and is torn down, and the core is closed

### Requirement: Child state lease in the baby hub

The baby hub SHALL hold at most one child state, `visit` or `stay`, keyed by the holder's LinkId. The holder SHALL send a refresh every 20 seconds. The hub SHALL end the state when the holder ends it, when the holder's link has been down 60 seconds (`lost`), or when 90 seconds pass without a refresh while the link is up. On every parent link open it SHALL send the current state or an explicit none. After a restart there SHALL be no state, and the holder SHALL send it again on link-up.

#### Scenario: Holder's connection lost during a visit (failure)

- **WHEN** Anna is with the child, her device loses the connection at 03:08 and is not back by 03:09, more than 60 s, without an active ending
- **THEN** Ben's device vibrates, shows "Anna's device is not connected. Alerts on again." and alerts normally from then

#### Scenario: Holder's connection lost while staying (failure)

- **WHEN** Anna is staying with the child and her battery dies at 04:10, and there is no connection by 04:11, more than 60 s
- **THEN** Ben's device vibrates, shows "Anna's device is not connected. Alerts on again." and alerts normally

#### Scenario: Active ending

- **WHEN** Anna taps "No longer with the child" at 03:10
- **THEN** the state ends on both devices, and Ben's device changes its line only, with no vibration

#### Scenario: Stopping the monitoring while staying (failure)

- **WHEN** Anna stops the monitoring on her device while she stays with the child
- **THEN** the confirmation says "Ben's device alerts again", and Ben's device alerts normally for noise afterwards, without an alert at that moment

#### Scenario: Refreshes stop while the link stays up (failure)

- **WHEN** Anna's link is up and the hub gets no refresh for 90 s
- **THEN** the hub ends the state and Ben's device alerts normally

#### Scenario: The hub restarts (failure)

- **WHEN** the baby device restarts while Anna holds a state
- **THEN** no state exists after the restart, every parent link open gets an explicit none, and Anna's device sends the state again when its link is up

#### Scenario: A second start is refused (failure)

- **WHEN** Ben's device starts a child state while Anna's state is held
- **THEN** the hub keeps Anna's state, answers Ben's start with the result `held`, and Ben's device shows Anna's state

### Requirement: A forgotten child state ends at a ceiling

The hub SHALL end a visit when 32 minutes have passed since the last confirmation, and a stay when 8 hours and 2 minutes have passed since the last confirmation, whatever the holder's refreshes say. A holder that stops monitoring or forgets the pairing SHALL end its state at once. A modified paired client that keeps confirming is an accepted risk.

#### Scenario: No confirmation for 32 minutes (failure)

- **WHEN** a visit started at 03:00 and no confirmation arrived by 03:32 although refreshes continue
- **THEN** the hub ends the visit and the other parent device alerts normally

#### Scenario: No confirmation for 8 hours and 2 minutes (failure)

- **WHEN** a stay started at 23:30 and no confirmation arrived by 07:32 although refreshes continue
- **THEN** the hub ends the stay and the other parent device alerts normally

### Requirement: Child state messages

A child state SHALL travel only as `child_state`, `child_state_result`, `child_state_other` and `child_state_seen`. Each message SHALL be at most 512 bytes, strictly parsed, and at most 1 per second per link; excess is dropped and counted. `child_state` is accepted only from a pinned parent link, the others only from the hub. A hub-only reason from a parent is rejected. An `id` is scoped to the link and hub run.

#### Scenario: A parent sends a hub-only reason (failure)

- **WHEN** a parent link sends `child_state` with the reason `lost`
- **THEN** the hub rejects the message and changes no state

#### Scenario: An oversize or too frequent message is dropped (failure)

- **WHEN** a parent link sends a message of more than 512 bytes, or more than 1 message in a second
- **THEN** the hub drops it and counts it, and no state changes

### Requirement: The other parent's name comes from the hub

A parent SHALL NOT send a name in `child_state`; the strict parser SHALL reject a name field. When the hub relays a state, it SHALL add the holder's stored device name (`name` in `child_state_other`) and SHALL add the other parent's stored name to its answer (`other_name` in `child_state_result`). A name saved on the baby unit wins (names: cleaned, 64 characters at most). An empty name falls back to "The other parent". A device keeps a name in memory for the state only and never logs it.

#### Scenario: The hub adds the holder's name

- **WHEN** Anna's device named itself "Anna" in its proven hello and starts a visit
- **THEN** Ben's device reads "Anna is with the child until 03:17" and Anna's own message carried no name

#### Scenario: The other parent reads the time of the next question

- **WHEN** Anna's core starts or refreshes a visit, it adds `ask_in_ms` (the time to its next question, at most 30 min) to `child_state`; a stay, an end and a repeat without a visit carry none, and the strict parser rejects the field there and above 30 min
- **THEN** the hub relays it unchanged in `child_state_other`, Ben's core raises `OtherChildState` with `until_in_ms` (the time left when it arrives, so the platform can show "until 03:17"), and an absent field shows no time

#### Scenario: The baby unit's saved name wins

- **WHEN** the baby unit's user saved "Mum" for Anna's device, which announced "Anna", and Anna starts a visit
- **THEN** Ben's device reads "Mum is with the child until 03:17", the answer to Ben's own start carries "Mum", and a rename during the visit shows in the next message

#### Scenario: An announcement never replaces the saved name

- **WHEN** Anna's device announces another name after the baby unit saved "Mum"
- **THEN** the hub keeps using "Mum"

#### Scenario: An empty saved name falls back

- **WHEN** the saved name is cleared
- **THEN** the hub uses the announced name again

#### Scenario: The hub answers with the other parent's name

- **WHEN** Ben's device named itself "Ben" in its hello and Anna starts a state
- **THEN** the answer to Anna carries "Ben", so her device can say "Ben's device stays quiet." and "Ben's device not reached, it keeps alerting"

#### Scenario: An empty name falls back

- **WHEN** Anna's device sent no name and starts a visit
- **THEN** Ben's device reads "The other parent is with the child until 03:17" and, for a lost holder, "The other parent's device is not connected. Alerts on again."

#### Scenario: A long name is cut

- **WHEN** the stored name has 80 characters and the hub relays a state
- **THEN** the relayed name has 64 characters, and a name of 64 characters of 4 bytes each fits in a message of 512 bytes

#### Scenario: A parent sends a name (failure)

- **WHEN** a parent link sends `child_state` with a field `name`
- **THEN** the hub rejects the message, changes no state, and the other parent device never shows that name

### Requirement: The hub reports delivery and never silences blind

The hub SHALL report `delivered` only when another parent answered `child_state_seen` within 5 seconds, and `nobody_else` when no other parent link is connected. If `child_state_seen` is missing after 5 seconds, the hub SHALL send an end to that link and tell the holder "not reached". It SHALL ignore an old `noise_ack`.

#### Scenario: Message does not reach the other device (failure)

- **WHEN** Anna's message does not reach Ben's device at 03:02
- **THEN** Anna's device shows "Ben's device not reached, it keeps alerting", the hub sends an end to Ben's link, and Ben's device alerts on
- **WHEN** the message reaches Ben's device
- **THEN** no line about the other device appears on Anna's device

#### Scenario: A late answer is not delivered (failure)

- **WHEN** Ben's device answers `child_state_seen` at 03:02:04.9, and in another run at 03:02:05.0, after Anna's start at 03:02:00
- **THEN** the first is delivered, and in the second the hub sends an end to Ben's link and tells Anna's device "not reached"

#### Scenario: An old noise acknowledgment is ignored (failure)

- **WHEN** a captured old `noise_ack` arrives
- **THEN** the hub ignores it and changes no state

#### Scenario: Only one parent device connected

- **WHEN** Anna is the only connected parent device and holds "I'm staying with the child"
- **THEN** the card adds "No other device is connected. Nobody else is alerted."

### Requirement: The other parent device follows the relayed state

The other parent device SHALL hold a relayed child state only as long as the hub relays it. The hub SHALL relay each refresh. The device SHALL drop its silence 90 seconds after the last relayed refresh while its link is up, and at once on an explicit none or an end. An app restart on either device SHALL restore no child state; the hub is the only source.

#### Scenario: Relayed refreshes stop (failure)

- **WHEN** Ben's link is up and the last relayed refresh was 90 s ago
- **THEN** Ben's device drops its silence and alerts normally

#### Scenario: A parent joins during a state

- **WHEN** Ben's link opens while Anna holds a state
- **THEN** the hub sends him the state and his device is silent for noise

#### Scenario: An app restart restores no child state (failure)

- **WHEN** Ben's app restarts while Anna holds a state
- **THEN** his device holds no state until the hub sends one on the link open

### Requirement: Parent device status on the baby unit

The baby hub SHALL report one status for every saved parent device: connected; reconnecting by itself (a trusted link inside its parent grace period, or the last trusted parent while it is down); not connected (released); allowed (released and inside a rejoin window); or not connected because both places are held. A probe of a released link SHALL NOT change its status. A change of status SHALL make no sound.

#### Scenario: Both parents connected

- **WHEN** Mum's phone and Dad's phone are connected at 20:00 and Grandma's tablet is saved but not connected
- **THEN** the rows read "Mum's phone · Connected now." and "Dad's phone · Connected now.", and Grandma's row reads "Not connected. Two devices are connected; only two can be at once." without a button

#### Scenario: Dad drops past his grace period

- **WHEN** Dad's phone loses the network at 22:00 while Mum's phone stays connected
- **THEN** Dad's row reads "Reconnecting by itself." without a button at 22:03, and "Not connected." with "Allow" from 22:05

#### Scenario: Last parent away

- **WHEN** Mum's phone is the only connected parent and loses the network at 23:00
- **THEN** her row reads "Reconnecting by itself." for as long as she is away and never "Not connected."

#### Scenario: Probe is not allowed (failure guard)

- **WHEN** Dad's link was released at 22:05 and the probe opens it from 22:05:00 to 22:06:00 and again at 22:15
- **THEN** during both, Dad's row stays "Not connected." with "Allow"

#### Scenario: Waiting in the join window

- **WHEN** it is 19:01, inside the join window, and Grandma's tablet has not connected yet
- **THEN** her row reads "Waiting for this device." without a button

#### Scenario: Stopped on the parent device

- **WHEN** Mum's phone is the only parent and stops monitoring at 23:00
- **THEN** her row reads "Monitoring has stopped on this device." without a button

#### Scenario: Needs pairing again

- **WHEN** Dad's phone can no longer show its pin
- **THEN** his row reads "Not connected. Pair this device again." without a button

#### Scenario: Lasting failure has no Allow (failure guard)

- **WHEN** Dad's link is in a lasting failure that needs the user
- **THEN** his row reads "Not connected." without "Allow"

#### Scenario: No status outside monitoring

- **WHEN** the baby device is not monitoring
- **THEN** the parent device list on Home shows no status line

### Requirement: Parent devices list on the baby unit

The Android baby unit SHALL show the status of each saved parent device as one sentence per row of its Parent devices list, with "Allow" only on a released row while both places are not held, and no "Allow" on any other row; the rows keep their rename, forget and manager controls. The list SHALL NOT show a row for a tombstone or for the pending device of an invite in progress; while the baby unit's own invite is open, its code or confirmation (`parent-invite`) is shown in place of the list.

#### Scenario: Removed and pending devices stay off the list

- **WHEN** the baby unit holds a tombstone of a removed parent device and an invite is in progress
- **THEN** the Parent devices list shows a row for neither, also after the invite screen closed without "Add"

### Requirement: Allow from the baby unit

"Allow" on a released row of the unlocked baby unit SHALL open the rejoin for every released parent link for 2 minutes, SHALL show each of their rows as allowed until the window ends, and SHALL NOT count towards the parent rejoin limit. The Parent devices list SHALL offer no control that disconnects a connected parent device.

#### Scenario: Dad is allowed back

- **WHEN** Dad's link was released at 22:05, someone taps "Allow" on his row at 22:10 and Dad opens the app on his phone at 22:11
- **THEN** his row reads "Can connect for 2 minutes. Open GuardedSleep on Dad's phone." from 22:10, and "Connected now." once Dad's phone connects at 22:11

#### Scenario: Allowed window ends unused

- **WHEN** someone taps "Allow" on Dad's row at 22:10 and Dad's phone does not connect
- **THEN** at 22:12 his row reads "Not connected." with "Allow" again, and nothing sounds

#### Scenario: Allow opens every released device

- **WHEN** Dad's and Grandma's links are both released and someone taps "Allow" on Dad's row at 22:10
- **THEN** both rows read "Can connect for 2 minutes …" until 22:12

#### Scenario: Nothing to tap that disconnects (failure guard)

- **WHEN** Mum's phone and Dad's phone are connected and Grandma's tablet is not
- **THEN** Grandma's row has no "Allow" and no control in the list disconnects Mum or Dad

#### Scenario: Allow on the baby unit is not a parent rejoin

- **WHEN** parent devices already used all 6 rejoins of the night and someone taps "Allow" on the unlocked baby unit
- **THEN** the rejoin window opens, and the 6 parent rejoins are still used up

### Requirement: Pending invite link

A running hub SHALL accept one pending invite link next to its saved parent pairings, opened by an invite request of a trusted parent link (`parent-invite`), on the mailboxes of the invite only. The pending link SHALL count as one of the saved parent places (10) and SHALL be closed when the invite window ends. It SHALL carry a stable link id that the hub never reuses within a session, so that a later removal or the platform's list cannot hit another device.

#### Scenario: Hub with four pairings

- **WHEN** a hub holds 9 saved parent pairings and mum asks for an invite
- **THEN** the pending link is the tenth place and a further request is refused until it ends

#### Scenario: Invite window ends

- **WHEN** no parent proved the pairing within 5 minutes
- **THEN** the pending link and its mailboxes are closed and no pairing is stored

### Requirement: Pending link takes no part before confirmation

Until the inviter confirmed it, the pending link SHALL NOT count towards the 2 connected places and SHALL be excluded from the grace rules, the rejoin limits, the shared noise gate and every alert fan-out. After the confirmation it SHALL become a normal parent link in its own pairing: it follows the join and places rules, a rejoin window is not needed for its first connection, and a "places full" outcome keeps the pairing.

#### Scenario: Pending link is silent (failure guard)

- **WHEN** a noise event happens while a new device waits for the inviter's answer
- **THEN** the event reaches only the saved pairings and the new device receives nothing

#### Scenario: Confirmed device and places full

- **WHEN** mum and dad are trusted, mum invites grandma and adds her tablet
- **THEN** grandma's tablet receives "places full", keeps its pairing, and connects when a place is free

### Requirement: Add time on the parent device row

For 24 hours after a parent device was added during monitoring, its row in the baby unit's parent device list SHALL show "Added today at <time>" in place of the last-used line, after midnight "Added yesterday at <time>", and after the 24 hours the usual last-used line. The line is display only; no rule depends on it.

#### Scenario: Added tonight

- **WHEN** grandma's tablet was added at 19:31
- **THEN** her row shows "Added today at 19:31" at 19:32, "Added yesterday at 19:31" at 02:00 and at 19:30 the next day, and the usual last-used line at 19:32 the next day
