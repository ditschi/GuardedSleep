# link-supervision Specification

## Purpose

Keep one monitoring relationship between a baby unit and a parent unit alive from "start" to "stop": detect loss on both sides, recover with fresh attempts, and escalate to the parent so that monitoring never stops silently. Migrated from ADR-017 §2–§9 and §11 (decided 2026-10-20); pairing proof and room derivation (§1) belong to `pairing`, the signaling server (§10) to `signaling-relay`.

## Requirements

### Requirement: Supervision lives only in the core Link

The Rust core `Link` SHALL own the state of every mailbox, attempts, liveness, escalation, listen intent, snooze, peer status and the missed-event buffer. Platforms SHALL talk only to the `Link` and SHALL NOT run their own reconnect loops, mailbox failover or timer-based alarms; they open, close and feed the mailboxes the `Link` asks for. A `Link` SHALL NOT be constructed without a PSK.

#### Scenario: Link without a PSK

- **WHEN** a platform constructs a `Link` with an empty or malformed PSK
- **THEN** construction fails with a configuration error and no attempt is ever created

#### Scenario: Platform loses the network

- **WHEN** the platform observes a network change
- **THEN** it only reports `network_available` to the `Link` and performs whatever actions the `Link` returns

#### Scenario: Wi-Fi to mobile data

- **WHEN** the parent device switches from Wi-Fi to mobile data during verified monitoring
- **THEN** the `Link` detects the loss on the DataChannel, reopens the mailboxes, and verifies a new attempt before escalation level 2 when the networks allow a direct path

### Requirement: Recovery is a new attempt, at most one live

Each recovery SHALL create a fresh `Attempt` (one peer connection with new DTLS certificates and its own pairing proof); an `Attempt` SHALL never retry itself. The `Link` SHALL keep at most one live attempt, always emitting `close_attempt` before `create_attempt`, and SHALL drop inputs that carry the handle of a closed attempt.

#### Scenario: Late callback from a closed attempt

- **WHEN** a WebRTC callback arrives for an attempt handle the `Link` already closed
- **THEN** the input is dropped without changing state or emitting actions

### Requirement: A verified attempt is closed only by its own failure

A verified attempt SHALL be closed only when its peer connection reports `failed` or `closed`, its DataChannel closes, its liveness timeout expires, or an authenticated stop notice arrives. Nothing received through signaling (a new offer, a new `aid`, a membership change, unauthenticated stops) SHALL close a verified attempt. Remote ICE candidates SHALL be ignored once an attempt is verified.

#### Scenario: Forged offer against a verified attempt

- **WHEN** a room member sends an offer with a new `aid` while an attempt is verified
- **THEN** the verified attempt stays open and monitoring continues

#### Scenario: Parent process restarts while the baby is verified

- **WHEN** the parent restarts and sends `request_offer` while the baby still holds a verified attempt
- **THEN** the baby ignores the request until its liveness timeout (25 s by default) closes the old attempt, and recovery completes below escalation level 2

### Requirement: Offer direction

Only the baby SHALL create offers, and only when it has no live verified attempt and a parent is present: the pinned parent (or, before pinning, any parent) has a confirmed current session (announced with `here` on any mailbox) and, for a relay mailbox, is a member of that relay's room with the client id the session last spoke from.

#### Scenario: Parent session not confirmed yet

- **WHEN** a parent's `here` has arrived but its session has not confirmed the baby's challenge
- **THEN** the baby creates no offer for it

### Requirement: Offer request

The parent SHALL send `request_offer` to the baby's current session when it starts or recovers without a live attempt. An offer answering a request SHALL carry `re` set to that request's id, and the parent SHALL adopt an offer only for its current request.

#### Scenario: Both sides start at the same time

- **WHEN** the parent and the baby start within the same tick and the parent's request crosses an earlier offer
- **THEN** the parent adopts only the offer whose `re` matches its request, and the two devices converge on one verified attempt

### Requirement: Offer grace period

A baby that sees a parent present SHALL wait a short grace period (2.5 s) for that parent's `request_offer` before it offers unasked, so that a clean setup builds one attempt per side.

#### Scenario: Clean setup builds one attempt

- **WHEN** a baby and a parent start together over the project server alone, or over the project server and an own relay, and nothing fails
- **THEN** each core creates exactly one attempt and the link verifies without a replaced attempt

### Requirement: Accepted signaling senders

Offers and candidates SHALL be accepted only from envelopes that authenticate under the pairing's envelope key, carry the peer's role and the receiver's current session, and, once the pairing is pinned, a valid pin tag of the peer role. The wire `aid` SHALL only filter stale candidates and SHALL never be a trust decision.

#### Scenario: Stranger in the room

- **WHEN** a client without the pairing key sends an offer to the parent through any mailbox
- **THEN** the parent ignores it

### Requirement: Deterministic attempt identity

Attempts SHALL be identified by a local `u32` handle between core and platform and by a 128-bit wire `aid` drawn from a PRNG seeded by `start{entropy}`, so that recorded traces replay deterministically. Envelope nonces, session nonces and the parent secret SHALL come from a separate cryptographic generator seeded by 32 random bytes in the `Link` configuration, freshly drawn by the platform for every run; only simulation traces with test keys SHALL record that seed.

#### Scenario: Trace replay

- **WHEN** a simulation trace is replayed with its recorded `start` entropy and seed
- **THEN** the replay produces the same `aid` values, envelope nonces and actions

#### Scenario: Missing seed

- **WHEN** a platform constructs a `Link` without a 32-byte seed
- **THEN** construction fails with a configuration error

### Requirement: Bidirectional heartbeat

Both sides SHALL send `heartbeat` over the DataChannel every `heartbeat_interval_ms` (default 10 s, configurable 5–15 s). The heartbeat `t` field SHALL be opaque to the receiver. `last_alive` SHALL be the time of the last DataChannel message from the peer, and all escalation timing SHALL be measured from it.

#### Scenario: Baby learns whether a parent listens

- **WHEN** the parent's heartbeats stop arriving at the baby
- **THEN** the baby's `last_alive` stops advancing and the baby detects the loss like the parent would

### Requirement: Loss detection

A verified attempt SHALL be considered lost when its peer connection is `failed` or `closed`, its DataChannel closes, or no DataChannel message arrives for `liveness_ms = 2 × interval + 5 s` (25 s default, 35 s maximum). The `disconnected` state alone, absence from a relay room and the closing of mailboxes SHALL NOT count as loss.

#### Scenario: Peer goes silent

- **WHEN** no DataChannel message arrives from the peer for `liveness_ms`
- **THEN** the `Link` closes the attempt and moves to `reconnecting`

#### Scenario: Signaling server restarts while connected

- **WHEN** the signaling server restarts and the peer briefly disappears from `members`
- **THEN** the verified attempt and the link state stay unchanged

### Requirement: Configuration invariants

The `Link` SHALL reject a configuration where `heartbeat_interval_ms` is outside 5–15 s, where `liveness_ms > alarm_after_ms − 20 s`, or where `alarm_after_ms` is not below the level-3 threshold (180 s).

#### Scenario: Alarm at the level-3 threshold

- **WHEN** a platform configures `alarm_after_ms = 180 s`
- **THEN** the configuration is rejected

### Requirement: Attempt scheduling

Delays before a new attempt SHALL be 0, 1, 2, 4, 8 s and then 15 s (cap); after 10 minutes without success the cap SHALL rise to 30 s. The backoff SHALL reset after a verified attempt and SHALL reset with an immediate retry on `network_available`, when a mailbox reopens, and when the peer announces a new session. An attempt not verified within 20 s SHALL be abandoned.

#### Scenario: Wi-Fi returns

- **WHEN** the platform reports `network_available` during a 15 s backoff wait
- **THEN** the `Link` starts a new attempt immediately

### Requirement: Error classification

A relay's errors `BABY_TAKEN`, `PARENT_CAP`, `NOT_JOINED` and `SIGNAL_TARGET_REQUIRED` SHALL be retryable at the mailbox layer. `UNSUPPORTED_PROTOCOL` SHALL be terminal (`failed_needs_user`, key `update_required`) only as the reply to `hello` before `welcome` and only when no other mailbox works; with a verified attempt it SHALL only close that mailbox and set a sticky `update_required` hint.

#### Scenario: Stale baby socket

- **WHEN** a reconnecting baby is refused with `BABY_TAKEN` because its old socket is still registered
- **THEN** the `Link` retries and joins once server liveness has removed the old socket

#### Scenario: Outdated own relay while the project server works

- **WHEN** an own relay answers `hello` with `UNSUPPORTED_PROTOCOL` while the project server reaches the peer
- **THEN** only that mailbox closes, with the sticky `update_required` hint, and the link continues on the project server

### Requirement: Pairing mismatch handling

On a first pairing (the PSK never verified, `paired_before = false`) two consecutive pairing-proof mismatches SHALL end in `failed_needs_user` with key `pairing_key_mismatch`. After a successful pairing a mismatch SHALL never be terminal: it SHALL close that attempt, emit `security_warning`, and delay the next attempt by at least 15 s. `paired_before` SHALL be persisted by the platform so the rule survives a process restart.

#### Scenario: Wrong code at first pairing

- **WHEN** the first two attempts with a new PSK both fail the pairing proof
- **THEN** the link reaches `failed_needs_user{pairing_key_mismatch}` and asks to scan the code again

#### Scenario: Spoofed mismatch after pairing

- **WHEN** an attacker causes a proof mismatch on a link that was verified before
- **THEN** monitoring keeps retrying, the parent sees a security warning, and the link is never terminal

### Requirement: Never give up while monitoring

The `Link` SHALL keep retrying while monitoring is on. From escalation level 2 it SHALL surface a troubleshooter while retrying, with the cause hint `server_unreachable` (no mailbox opens), `peer_absent` (at least one mailbox open, no current `here` or room membership of the peer), or `media_blocked` (offer and answer done, no verification after 3 attempts). "Try now" SHALL reset the backoff.

#### Scenario: Peer never arrives

- **WHEN** mailboxes are open but the other device announces no session past level 2
- **THEN** the parent sees the troubleshooter with hint `peer_absent` while the link keeps retrying

#### Scenario: Project server unreachable

- **WHEN** the project server is the only mailbox and it cannot be reached
- **THEN** the parent sees the troubleshooter with hint `server_unreachable` and the link keeps retrying it on the normal backoff

### Requirement: Link states

The `Link` SHALL expose exactly the states `connecting` (never verified in this run), `connected`, `reconnecting`, `peer_stopped`, `failed_needs_user{key}` and `stopped`, and SHALL expose `last_alive_ms`, `down_since_ms` and `next_level_at_ms` so the UI can show how long the peer has been unreachable and when the next escalation level starts, without its own thresholds.

#### Scenario: First start

- **WHEN** a link starts and has not verified any attempt in this run
- **THEN** its state is `connecting`, not `reconnecting`

### Requirement: Escalation levels

While not connected, the core SHALL emit an escalation level from `now − last_alive`: level 0 from 0 s, level 1 from 20 s, level 2 from `alarm_after_ms` (default 60 s) with the `link_lost` alarm, and level 3 from 180 s. Before the link has been connected once since monitoring started, it SHALL emit level 1 at most and run the not-connected chain instead. Platforms SHALL only map the emitted level to feedback.

#### Scenario: Short outage

- **WHEN** the baby's Wi-Fi is off for 20 s
- **THEN** the link recovers without reaching level 2

#### Scenario: Long outage

- **WHEN** the baby's Wi-Fi is off for 90 s
- **THEN** level 2 is raised within `alarm_after_ms` + 2 s of `last_alive`, and `link_restored` follows recovery

#### Scenario: Grey zone

- **WHEN** an outage lasts between 30 s and 60 s
- **THEN** either recovering without level 2 or raising level 2 is a valid outcome

#### Scenario: Baby device not started

- **WHEN** dad starts monitoring at 20:00:00 and the baby device is not started
- **THEN** the core emits level 1 at 20:00:20, soft chain tones at 20:00:15, 20:00:30, 20:00:45, 20:01:00, 20:01:15, 20:01:30, 20:01:45 and 20:02:00, then at 20:02:30, 20:03:00, 20:03:30, 20:04:00 and 20:04:30, the urgent tone with the prompt at 20:05:00 and the urgent tone at 20:05:30, and never level 2 or 3

#### Scenario: Connected later

- **WHEN** the baby device starts at 20:07 after dad started monitoring at 20:00
- **THEN** the link connects and the chain ends

#### Scenario: Mum loses the connection after connecting

- **WHEN** mum's link connected at 21:00 and loses the connection at 23:00
- **THEN** level 1 follows at 23:00:20, level 2 at 23:01:00 and level 3 at 23:03:00

### Requirement: Escalation feedback per device

The parent SHALL render level 0 blue and silent and level 1 orange, visual only, with a low-priority notification; levels 2 and 3 follow "Parent alarm levels 2 and 3". The baby SHALL show no mark at level 0, a dashed edge at level 1 and a slow dim frame pulse from level 2 (`connection-status`), and SHALL never use sound or vibration.

#### Scenario: Baby side during a long outage

- **WHEN** the baby's link reaches level 3
- **THEN** the baby still shows only the dim frame pulse, without sound or vibration

#### Scenario: Short drop stays calm

- **WHEN** the parent's link has been down for 10 seconds
- **THEN** the parent shows the blue reconnecting state without sound, vibration or an alert notification, and the baby shows no mark

### Requirement: Deliberate stop is not an outage

`stop` SHALL send a stop notice over the DataChannel and over every open mailbox before closing. On an authenticated stop notice for the current session the peer link SHALL close the verified attempt and go to `peer_stopped`: the parent raises one non-repeating alert, the baby shows a calm grey state, and no escalation runs. The link SHALL then reopen its mailboxes and wait until the peer announces a new session that confirms.

#### Scenario: Baby is stopped on purpose

- **WHEN** the baby user stops monitoring
- **THEN** the parent shows one "baby unit stopped monitoring" alert and does not escalate

### Requirement: Authenticated signaling stop

A stop notice sent through a mailbox SHALL be a sealed envelope bound to the receiver's current session (`signaling-mailboxes`). Stop notices that fail authentication, name another recipient session, come from a sender session that is not the peer's current confirmed session, or repeat an envelope id SHALL be ignored, so a mailbox cannot mute escalation, including by replaying a stored stop after a restart.

#### Scenario: Relay forges a stop

- **WHEN** a mailbox injects a stop notice that does not authenticate
- **THEN** the parent ignores it and escalation continues as normal

#### Scenario: Stored stop after a restart

- **WHEN** a relay serves an authentic stop notice from an earlier session to a restarted parent
- **THEN** the parent ignores it and escalation continues as normal

#### Scenario: Stored stop from a retired sender session

- **WHEN** a mailbox injects an authentic stop from a baby session that has since been replaced by a new one
- **THEN** the parent ignores it and escalation continues as normal

### Requirement: Acknowledge and snooze

The parent input `acknowledge_alarm` SHALL silence sound and vibration of levels 2 and 3 for 5 minutes while the state stays red; if the link is still down afterwards the level SHALL jump straight to 3. Snooze SHALL affect noise alerts only, never escalation levels 1–3.

#### Scenario: Parent is checking

- **WHEN** the parent acknowledges a level-2 alarm and the link is still down 5 minutes later
- **THEN** the alarm resumes at level 3

### Requirement: Restoration

After a verified attempt following level ≥ 1 the `Link` SHALL emit `link_restored{down_ms}` and stop alarm sound and vibration, and the parent SHALL show how long the baby was not monitored. Listen intent SHALL be re-sent after recovery if the outage was under 60 s and reset to off otherwise.

#### Scenario: Listen mode after a short outage

- **WHEN** the parent was listening and the link recovers after 30 s
- **THEN** listening resumes without a new tap

### Requirement: Missed events

The baby SHALL buffer noise events while not connected (count, maximum level, relative offsets; never audio) and send `missed_events{complete}` after verification, with `complete = false` when the buffer did not cover the whole outage. The parent SHALL show a count only when `complete`.

#### Scenario: Baby process restarted during the outage

- **WHEN** the baby process restarts while the link is down
- **THEN** the missed-events report is sent with `complete = false` and the parent shows only the unmonitored duration

### Requirement: Signaling transport liveness

On a relay mailbox, clients SHALL send an application `ping` every 15 s and treat a socket without any message for 35 s as dead. Mailbox loss while an attempt is verified SHALL NOT count as monitoring loss.

#### Scenario: Signaling drops, media continues

- **WHEN** a mailbox socket dies while the attempt is verified
- **THEN** the link state stays `connected`

#### Scenario: Half-open relay socket in a browser

- **WHEN** a relay socket in the browser stops delivering without closing while the link is down
- **THEN** after 35 s without any message the core treats it as dead and reopens that mailbox

### Requirement: Clock and time jumps

The core clock SHALL be monotonic milliseconds that include deep sleep (Android `SystemClock.elapsedRealtime()`; web `Date.now()` clamped never to go backwards), ticked at least every 500 ms while monitoring. Doze gaps SHALL be treated as time jumps.

#### Scenario: Ten-minute Doze gap

- **WHEN** the next tick arrives 10 minutes after the previous one and the peer is still alive
- **THEN** the link stays connected once the peer's next message arrives within the liveness window, and escalates as normal if it does not

### Requirement: Wall clock input

The platform SHALL report the wall clock in Unix seconds at start, every 60 seconds and after a time change. The core SHALL use it only for the invite expiry, the pin window and the clock comparison with the peer, never for liveness, escalation or any mailbox.

#### Scenario: Wall clock jumps by an hour

- **WHEN** the user changes the device time by an hour during monitoring
- **THEN** liveness and escalation timing are unaffected, and no mailbox is reopened because of it

#### Scenario: Clocks of the two devices disagree

- **WHEN** a `here` of the peer's confirmed session carries a wall clock more than 10 minutes from this device's
- **THEN** both devices raise the `clock_skew` hint, and signaling and escalation are unaffected

### Requirement: Process death

The parent foreground service SHALL be sticky and resume monitoring from the persisted, encrypted pairing. When the OS kills the baby process, the baby SHALL post a "tap to resume monitoring" notification where possible, and the parent SHALL escalate as usual meanwhile. Onboarding SHALL state that the parent phone is a single point of failure for alerting.

#### Scenario: OS kills the baby process

- **WHEN** Android kills the baby process and cannot restart the microphone service from the background
- **THEN** the parent escalates through levels 1–3 until the baby app is reopened

### Requirement: Sans-IO interface contract

The `Link` SHALL be driven only through serde-JSON inputs and actions (snake_case, `type`-tagged); `LinkInput` and `LinkAction` in `crates/guardedsleep-core/src/link.rs` are the contract for every binding. The core SHALL export `message_keys()` so the i18n check can verify that each key exists in `locales/en.json`. The baby's local SDP SHALL contain a `sendonly` audio m-line, otherwise the core refuses it.

#### Scenario: Baby SDP would receive audio

- **WHEN** the baby platform reports a local description whose audio m-line is not `sendonly`
- **THEN** the core refuses it and the attempt does not proceed

### Requirement: Noise event lifecycle in the core

The parent core SHALL track its current noise event from non-probe noise alerts and loud peer heartbeats; the event SHALL end after 2 minutes without a loud signal, and the next noise alert SHALL start a new event with a fresh count and no acknowledgment.

#### Scenario: New event after quiet

- **WHEN** an escalated event ended after 2 quiet minutes and noise returns
- **THEN** a new event starts and escalates only after the delay passes again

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
