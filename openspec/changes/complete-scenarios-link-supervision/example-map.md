# Example map

Source: gap report of 2026-11-29 (link-supervision audit). Seams: core = Rust tests in `crates/guardedsleep-core`, sim = `gs-scenario`, DSL = Kotlin acceptance DSL over `TestPhones`.

## Scope (round 1)

- [x] Q1 Scope: all 30 requirements; contradictions, failure scenarios, concrete values, value alignment, marker backfill. Owner: yes, but every place where code and spec differ is listed and decided by the owner (section "Divergences").
- [x] Q2 Order: contradictions first (R14, R5, mailbox drift R3/R10/R13, R18), then the rest in spec order. Owner: yes.
- [x] Q3 Duplicate: removed from R1, kept once under R3 as "Parent restarts while the baby is verified", rewritten in the mailbox round. Owner: yes.

## Rule: Pairing mismatch (R14) — on a first pairing two consecutive pairing-proof mismatches are terminal; after a successful pairing a mismatch never is

### Examples

- confirmed: "Certificate mismatch at first pairing" — both hold PSK A, `paired_before = false`, a man in the middle swaps the DTLS certificate; attempts 1 and 2 fail with `dtls_fingerprint_mismatch`; within 10 s both reach `failed_needs_user{pairing_key_mismatch}` with no `security_warning`; no further attempt in the next 60 s; `stop` leads to `stopped`. (existing: `link_pair.rs` `mismatching_certificates_at_first_pairing_are_terminal_after_two_mismatches_on_both_sides`)
- confirmed: "Wrong code at first pairing" (failure) — baby PSK A, parent PSK B; after 70 s both `connecting`, cause `peer_absent`, level 2 (from 60 s); no attempt, no mismatch event, only `here` sent. (existing: `link_pair.rs` `devices_with_different_keys_never_confirm_a_session_and_start_no_attempt`)
- confirmed: "One mismatch, then success" (edge) — first pairing; attempt 1 fails the proof, attempt 2 verifies; the link is `connected`, never `failed_needs_user`. (new test)
- confirmed: "Spoofed mismatch after pairing" (failure) — `paired_before = true`; 3 mismatches in a row; each closes its attempt, the baby emits one `security_warning` per mismatch, the parent shows `wrong_key_attempt`, consecutive attempts are at least 15 s apart, never terminal. (existing: `link_pair.rs` mismatch-after-pairing tests, baby and parent side)
- confirmed: "Mismatch after a restart" (failure) — verified once, process restarts with persisted `paired_before = true`, two mismatches follow; not terminal, retries at least 15 s apart. (new test unless one exists)

### Questions

- [x] Q4 A wrong code cannot be detected (envelopes do not authenticate, the devices never meet); the parent sees the level-2 troubleshooter with `peer_absent` after 60 s, no code change. Owner: yes.
- [x] Q5 Values of the examples above. Owner: yes.
- [x] Q6 Rename the old scenario to "Certificate mismatch at first pairing"; "Wrong code at first pairing" names the different-PSK case. Owner: yes.

### Seam

core (`crates/guardedsleep-core/tests/link_pair.rs`). Does not catch: what the troubleshooter shows (UI, `connection-status`).

## Rule: Offer request (R5) — the parent sends `request_offer` when it starts or recovers without a live attempt; an offer whose `re` matches gets the request id, any other offer gets a fresh `aid` and the request stays open

### Examples

- confirmed: "Both sides start at the same time" — baby and parent start in the same tick at t = 0, the baby's offer without `re` crosses the parent's request `r1`; by t = 10 s both are `connected`, the parent has exactly one verified attempt and no attempt stays open. (new test: no existing test forces the crossing)
- confirmed: "Request lost" (failure) — the parent's `request_offer` is dropped; the baby offers unasked after 2.5 s; the parent builds the attempt with a fresh `aid`; by t = 10 s both are `connected`, level stays 0. (new test)
- confirmed: "Offer answers an older request" (edge) — parent has request `r2` open, an offer with `re = r1` arrives; the parent builds an attempt with a fresh `aid`, not `r2`; `r2` stays open until a matching answer arrives or an attempt verifies, and is then dropped. (new test)

### Questions

- [x] Q7 Deadline 10 s for E1 and E2 (as in `sim/single-attempt-setup.json`). Owner: yes.
- [x] Q8 A lost request stays at level 0. Owner: yes.
- [x] Q9 The open request is dropped once an attempt verifies; a late offer is ignored anyway because a verified attempt closes only by its own failure. Owner: yes. If the code keeps it, the slice changes behaviour and gets the Critical Reviewer.

### Seam

core (`link_pair.rs`); E1 also sim. Does not catch: real network reordering.

## Rule: Supervision lives only in the core Link (R1) — the core `Link` owns all supervision; platforms only report inputs and execute actions; no `Link` without a valid PSK

### Examples

- confirmed: "Link without a PSK" (failure) — PSK `""`, `"%%%"` (not base64url), 16 bytes or 33 bytes: construction fails with `InvalidPsk` and no `create_attempt` is ever emitted; exactly 32 bytes are valid. (existing: `link.rs` `config_validation_enforces_interval_and_liveness_invariants`)
- confirmed: "Network returns on the device" (replaces "Platform loses the network") — the parent device loses its network for 40 s during connected monitoring, then it returns; the platform reports `network_available` exactly once and a new attempt starts within 1 s; throughout, the platform opens exactly as many peer connections as the core emitted `create_attempt`. (new DSL test; `TestPhones` must call `onAvailable` when the network is restored)
- confirmed: "Wi-Fi to mobile data" — the parent switches path at t = 20 s (gap 1.5 s, old socket and media path silently dead); both sides detect the loss by liveness at most 25.5 s after the last DataChannel message, go `reconnecting` at level 1, are `connected` again by t = 40 s; max level 1, no `link_lost`, `link_restored` with `down_ms` below 30 000. Same for the baby switching path. (existing `sim/path-switch-{parent,baby}.json`, add `max_level 1` and `never link_lost`; measured 2026-11-30: loss at 36.0/36.3 s, restored at 37.4 s, `down_ms` 26 627)

### Questions

- [x] Q10 E1 values. Owner: yes.
- [x] Q11 E2 at the DSL seam with the fixture change, 40 s outage, new attempt within 1 s. Owner: yes.
- [x] Q12 E3 values for both devices; "when the networks allow a direct path" is dropped. Owner: yes.
- [x] Q13 A path switch is detected by liveness (about 25 s), not by `network_available`, because a verified attempt closes only by its own failure; stays, no backlog entry. Owner: yes.

### Seam

E1 core; E2 DSL (`Acceptance.kt` over `TestPhones`); E3 sim. Does not catch: real Android connectivity callbacks (gate).

## Rule: Recovery is a new attempt, at most one live (R2) — every recovery is a fresh `Attempt`; at most one is live; `close_attempt` comes before `create_attempt`; inputs for closed handles are dropped

### Examples

- confirmed: "Late callback from a closed attempt" — the baby loses its network for 60 s after connecting; then a DataChannel message and the peer-connection state `connected` arrive for the old handle; both are dropped: no `SendData`, no event, state unchanged. (existing: `link_pair.rs` `late_callbacks_for_a_closed_attempt_are_dropped`)
- confirmed: "Replacing a failed attempt" (failure) — the live attempt of either device fails (liveness, 25 001 ms after the last message); the next action list holds `close_attempt` for the old handle before `create_attempt` with a new, never used handle; two attempts are never live at once. (new named core test; `link_proptest.rs` keeps the invariant for random input)
- confirmed: "A failed attempt is never resumed" (failure) — after attempt 1 fails, attempt 2 has its own `aid` and its own pairing proof; signaling that arrives later with attempt 1's `aid` (offer, answer or ICE) neither restarts attempt 1 nor replaces or binds to attempt 2. (needs D9; new core test)

### Questions

- [x] Q14 E1 values (60 s outage, DataChannel message and `connected`). Owner: yes.
- [x] Q15 E2 as a new scenario with a named core test; the proptest stays as the safety net. Owner: yes.
- [x] Q16 E3 as a new scenario; the fact check found divergence D9. Owner: yes.
- [x] Q17 "new DTLS certificates per attempt" stays requirement text without a scenario (the platform makes certificates; gate territory). Owner: yes.

### Seam

Core (`link_pair.rs`, `link_proptest.rs`). Does not catch: certificate freshness on real platforms.

## Rule: A verified attempt is closed only by its own failure (R3) — only peer-connection `failed`/`closed`, DataChannel close, liveness or an authenticated stop close a verified attempt; nothing from signaling does; remote ICE is ignored once verified

Scenarios name how a frame arrives: no mailbox is open while verified (D2, D3), so a signaling frame reaches the device only during the 30-minute probe or through a platform that ignored `close_mailbox`.

### Examples

- confirmed: "Forged offer against a verified attempt" (failure) — a signaling frame reaches the verified parent: offers with a new `aid` from the baby's client id `b` and from `stranger`; `request_offer` reaches the verified baby from `stranger` and from the parent id `p`; 500 ms after each: same handle, `connected`, no `failed`. (existing: `link_pair.rs` `forged_new_aid_offer_does_not_close_a_verified_attempt`; `sim/attack-forged-offer.json` is checked in the slice: if it delivers nothing it is triggered during a probe or deleted)
- confirmed: "Parent restarts while the baby is verified" — see D2.
- confirmed: "Room membership changes" (failure) — during a verified connection a `members` list without the peer arrives, then one with a new baby id `b2`; the verified attempt stays open, `connected`, no event, no new attempt. (new core test)
- confirmed: "Unauthenticated stop" (failure) — a `stop_notice` arrives from `stranger` and from the real peer id without a valid PSK seal; no `peer_stopped`, the attempt stays, `connected`. (existing: `link_pair.rs` `a_stranger_stop_notice_never_counts`, extended)
- confirmed: "Late ICE after verification" — the real peer sends an ICE candidate with exactly the verified attempt's `aid`; no `AddIceCandidate`. (new core test next to `stranger_ice_and_answers_are_ignored`)

### Questions

- [x] Q20 Scenarios name the arrival path ("a signaling frame reaches the device while verified, for example during the probe"). Owner: yes.
- [x] Q21 E1 values; the forged-offer sim is checked in the slice. Owner: yes.
- [x] Q22 E3 values. Owner: yes.
- [x] Q23 E4 including the real peer id without a seal. Owner: yes.
- [x] Q24 E5 as a new test next to the existing ICE test. Owner: yes.
- [x] Q25 The closing triggers get no scenarios here; R10, R17 and R19 cover them. Owner: yes.

### Seam

Core (`link_pair.rs`), sim for E1 if it can deliver. Does not catch: a platform that keeps a mailbox open while verified.

## Rule: Offer direction (R4) — only the baby offers, only without a live verified attempt and only to a parent whose confirmed session last spoke from a client id that is a member right now

### Examples

- confirmed: "Parent session not confirmed yet" (failure) — parent `p` answers `here` with a challenge, but its confirming echo is lost; no `create_attempt` while the baby has not seen the confirmation; the baby repeats after 5 s, and with the echo that then arrives the attempt starts within 1 s. A member that never answers gets no attempt for 400 s, only `here` at 5 s, 15 s, 60 s, then every 5 minutes. (existing: `link_pair.rs` `a_lost_confirming_echo_is_repaired_by_repeating_the_pending_challenge`, add the no-attempt asserts; `a_member_that_never_answers_gets_presence_on_a_backoff_and_no_attempt`)
- confirmed: "Parent client left the room" (failure) — the parent's session is confirmed from client id `p`; then the members list shows only another parent `p2` without a confirmed session; the baby creates no offer; once `p2` confirms the session with `here`, the baby offers within 1 s. (new core test)
- confirmed: "Only an unverified baby offers" — over 300 random runs the parent never emits `create_offer`, and a baby with a verified attempt never emits `create_offer`. (new invariant in `link_proptest.rs`, no named example)

### Questions

- [x] Q26 E1 values; the echo test gets the missing asserts. Owner: yes.
- [x] Q27 E2 values. Owner: yes.
- [x] Q28 E3 as a proptest invariant without its own example. Owner: yes.
- [x] Q29 "Before pinning, any parent" gets no scenario here (pinning is R26, the `pairing` audit follows). Owner: yes.

### Seam

Core (`link_pair.rs`, `link_proptest.rs`).

## Rule: Offer grace period (R6) — a baby that sees a parent waits 2.5 s for its `request_offer` before it offers unasked

### Examples

- confirmed: "Clean setup builds one attempt" — baby and parent start together (a) over the project server alone, (b) over the project server and an own relay, (c) with an own relay that is down for the whole run; each core emits exactly one `create_attempt` and is `connected` within 10 s, no replaced attempt. (existing: `sim/single-attempt-setup.json`, `sim/two-relays-one-down-for-the-whole-run.json`; add a two-relay setup run if none asserts one attempt)

### Questions

- [x] Q30 E1 with variants a, b and c. Owner: yes. (The lost request is mapped in R5.)

### Seam

Sim.

## Rule: Accepted signaling senders (R7) — offers and candidates only from envelopes that authenticate, carry the peer role and the current session, and after pinning a valid pin tag; the `aid` is never a trust decision

### Examples

- confirmed: "Stranger in the room" (failure) — a client without the pairing key sends the parent an offer through any mailbox; no `create_attempt`, no state change. (existing: `link_pair.rs` `devices_with_different_keys_never_confirm_a_session_and_start_no_attempt`, stranger part of `forged_new_aid_offer_does_not_close_a_verified_attempt`)
- confirmed: "Envelope from an old session" (failure) — the baby confirmed a new session; a correctly sealed offer from the previous session is dropped. (existing envelope test `a_new_confirmation_replaces_and_retires_the_previous_session`; new link test)
- confirmed: "Reflected envelope" (failure) — the device's own offer comes back with its own role and is dropped. (existing: `envelope.rs` `a_reflected_envelope_is_rejected_by_role` and its proptest, `link_pair.rs` `reflected_proof_never_verifies_and_baby_stays_unverified`)
- confirmed: "PSK holder after pinning" (failure) — a device that knows the PSK but has no valid parent pin tag sends an offer after pinning; it is dropped. (existing: `parent_pin.rs` `a_psk_holder_cannot_confirm_a_session_or_stop_a_pinned_parent`)
- confirmed: "Known aid from a stranger" (failure) — a stranger sends ICE with exactly the `aid` of the live unverified attempt; no `AddIceCandidate`. (new link test)

### Questions

- [x] Q31 E1–E5; envelope-level tests count once they carry a `spec:` marker; only E2 and E5 get new link tests. Owner: yes.

### Seam

Core (`envelope.rs`, `link_pair.rs`, `parent_pin.rs`).

## Rule: Deterministic attempt identity (R8) — handles and `aid`s are deterministic from `start{entropy}`; crypto randomness comes from a separate 32-byte seed

### Examples

- confirmed: "Trace replay" — every committed trace replays with identical `aid` values, nonces and actions. (existing: `tests/traces.rs` `committed_traces_replay_identically`, `link_pair.rs` aid test)
- confirmed: "Missing seed" (failure) — a seed of 0, 1, 31, 33 or 64 bytes gives `InvalidSeed`; a config without the field does not parse. (existing: `link.rs` `construction_needs_a_32_byte_seed`)

### Questions

- [x] Q32 Both stay with these values; only markers are added. Owner: yes.

### Seam

Core.

## Rule: Bidirectional heartbeat (R9) — both sides send `heartbeat` every `heartbeat_interval_ms` (10 s, 5–15 s); `t` is opaque; `last_alive` is the last DataChannel message and drives all escalation timing

### Examples

- confirmed: "Baby learns whether a parent listens" (failure) — from t = 20 s the parent's heartbeats stop reaching the baby while the baby's side stays intact; the baby detects the loss at 25 001 ms after the last message, as the parent would. (existing: `sim/wifi-parent-90s.json`, add a time-window assert)
- confirmed: "Heartbeat interval bounds" (failure) — an interval of 4 999 or 15 001 ms is a configuration error; 5 000 and 15 000 are valid and give liveness 15 s and 35 s. (existing: `link.rs` `config_validation_enforces_interval_and_liveness_invariants`, `liveness_is_twice_the_interval_plus_five_seconds`)
- confirmed: "Opaque t" — a heartbeat with `t` = `"x"`, `-1` or a time 1 h in the future keeps `last_alive` alive like a normal one and changes neither state nor clock. (new core test)

### Questions

- [x] Q33 E1–E3. Owner: yes.

### Seam

Core and sim.

## Rule: Loss detection (R10) — a verified attempt is lost on `failed`/`closed`, DataChannel close, or no DataChannel message for `liveness_ms`; `disconnected` alone, room absence and closed mailboxes are not loss

### Examples

- confirmed: "Peer goes silent" (failure, D8a) — last message at T; at T + 25 000 ms still `connected`; at T + 25 001 ms `close_attempt`, `reconnecting`, level 1; on both devices. (new boundary test; existing `link_pair.rs` outage tests, `sim/drop-data-baby.json`)
- confirmed: "Disconnected alone is not loss" (failure) — the peer connection reports `disconnected` for 20 s while heartbeats keep arriving: `connected`, no `close_attempt`; `disconnected` followed by silence is lost only at 25 001 ms. (new link test; unit: `attempt.rs` `data_channel_close_and_pc_failure_finish_the_attempt`)
- confirmed: "Peer connection fails or DataChannel closes" (failure) — `failed`, `closed` or a closed DataChannel give `close_attempt` and `reconnecting` in the same input. (new link test)
- confirmed: "Signaling server restarts while connected" — see D3.

### Questions

- [x] Q34 E1–E3 as core link tests. Owner: yes.

### Seam

Core and sim.

## Rule: Configuration invariants (R11) — reject interval outside 5–15 s, `liveness_ms > alarm_after_ms − 20 s`, or `alarm_after_ms` not below 180 s

### Examples

- confirmed: "Alarm at the level-3 threshold" (failure) — `alarm_after_ms` = 180 000 is rejected, 179 999 is valid. (existing: `link.rs` `config_validation_enforces_interval_and_liveness_invariants`)
- confirmed: "Alarm too close to liveness" (failure) — interval 5 s (liveness 15 s): `alarm_after_ms` = 34 999 is rejected, 35 000 is valid. (same test)

### Questions

- [x] Q35 Both with these values; markers only. Owner: yes.

### Seam

Core.

## Rule: Attempt scheduling (R12) — delays 0, 1, 2, 4, 8, then 15 s; 30 s after 10 minutes; reset on verify, `network_available`, mailbox reopen and new peer session; an attempt not verified within 20 s is abandoned

### Examples

- confirmed: "Wi-Fi returns" — during a 15 s backoff wait the platform reports `network_available`; `create_attempt` comes in the same input, after 0 ms. (existing `link_pair.rs` `network_available_retries_immediately_and_resets_backoff`, sharpened from "within 3 s")
- confirmed: "Backoff schedule" (failure) — unanswered attempts abandoned after 20 s are followed by gaps of 0, 1, 2, 4, 8, 15, 15 s. (existing: `backoff_between_failed_attempts_follows_the_schedule`)
- confirmed: "Long outage cap" (failure) — after 10 minutes without success the gaps are 30 s; a verified attempt resets them to 0. (new core test)
- confirmed: "Unverified attempt is abandoned" (failure) — 19 999 ms after `create_attempt` the attempt is open; at 20 000 ms `close_attempt`. (new core test)
- confirmed: "Other reset triggers" — during a 15 s wait (a) a mailbox reopens or (b) the peer confirms a new session; a new attempt starts immediately in both cases. (new core test)

### Questions

- [x] Q36 E1–E5. Owner: yes. (The 15 s mismatch hold is mapped in R14.)

### Seam

Core.

## Rule: Error classification (R13) — `BABY_TAKEN`, `PARENT_CAP`, `NOT_JOINED`, `SIGNAL_TARGET_REQUIRED` are retryable; `UNSUPPORTED_PROTOCOL` is terminal only as the `hello` reply of a never-verified link that every relay refuses

### Examples

- confirmed: "Stale baby socket" (failure) — the baby gets `BABY_TAKEN`, retries and joins once the old socket is gone. (existing: `link_pair.rs` `baby_taken_is_retried_until_the_stale_socket_is_gone`, `sim/stale-baby-socket-rejoin.json`)
- confirmed: "Outdated own relay while the project server works" (failure, D10) — the own relay answers `hello` with `UNSUPPORTED_PROTOCOL`; only that mailbox closes, no `update_required` hint, the link becomes `connected` over the project server, the relay is retried every 30 s. (new two-mailbox core test)
- confirmed: "Every relay refuses at first pairing" (failure) — `failed_needs_user{update_required}`. (existing: `unsupported_protocol_as_the_reply_to_hello_is_terminal`; after loss see D4)
- confirmed: "Signal target required" — on `SIGNAL_TARGET_REQUIRED` the mailbox stays open and the message is delivered again on the next send, no state change. (new test; checked against the code in the slice, divergences go back to the owner)

### Questions

- [x] Q37 D10 option A. Owner: yes.
- [x] Q38 E1–E4. Owner: yes.

### Seam

Core and sim.

## Rule: Never give up while monitoring (R15) — keep retrying; from level 2 show a troubleshooter with cause `server_unreachable`, `peer_absent` or `media_blocked`

### Examples

- confirmed: "Peer never arrives" (failure) — the parent starts alone, its mailbox is open, no `here` arrives; level 2 with cause `peer_absent` at 60 s after start, level 3 at 180 s; up to 10 minutes `here` keeps going at 5 s, 15 s, 60 s, then every 5 minutes; never `failed_needs_user`. (existing `link_pair.rs` `peer_absent_and_server_unreachable_cause_hints`, sharpened)
- confirmed: "Project server unreachable" (failure) — the project server is the only mailbox and unreachable; cause `server_unreachable` from level 2; open attempts follow the normal backoff, at most 15 s apart. (same test, sharpened)
- confirmed: "Media blocked" (failure) — offer and answer complete, media blocked; after 3 unverified attempts and from level 2 the cause is `media_blocked`. (existing: `media_blocked_cause_after_three_failed_attempts`)

### Questions

- [x] Q39 D11 option A. Owner: yes.
- [x] Q40 E1–E3. Owner: yes.

### Seam

Core.

## Rule: Link states (R16) — exactly `connecting`, `connected`, `reconnecting`, `peer_stopped`, `failed_needs_user{key}`, `stopped`, plus `last_alive_ms`

Spec text gains: before the first verification escalation counts from the start (no `last_alive` yet).

### Examples

- confirmed: "First start" — 70 s without a peer: `connecting`, never `reconnecting`; `last_alive_ms` empty; level 2 at 60 s after start. (existing `link_pair.rs` first-start tests, sharpened)
- confirmed: "Last contact during an outage" — last message at T, then 90 s outage: `reconnecting`, `last_alive_ms` = T, unchanged for the whole outage. (existing `last_alive_ms` test)
- confirmed: "Terminal state accepts only stop" (failure, D8d) — in `failed_needs_user`, `network_available`, mailbox frames, attempt callbacks and ticks for 10 minutes produce no action and the state stays; `stop` gives `stopped`. (new link test; unit tests in `link.rs`)

### Questions

- [x] Q41 E1–E3 and the spec sentence about escalation before the first verification. Owner: yes.

### Seam

Core.

## Rule: Escalation levels (R17) — levels from `now − last_alive`: 0 from 0 s, 1 from 20 s, 2 from `alarm_after_ms` (60 s) with `link_lost`, 3 from 180 s

### Examples

- confirmed: "Short outage" (D7) — baby Wi-Fi off for 20 s: at most level 1, no `link_lost`. (existing `sim/wifi-baby-20s.json`, Android acceptance test changed from 25 s to 20 s, gate)
- confirmed: "Long outage" (failure) — off for 90 s: level 2 at the latest at `last_alive` + 62 s, one `link_lost`, `link_restored` after recovery. (existing `link_pair.rs` 90 s test, `sim/wifi-baby-90s.json`, gate)
- confirmed: "45 s outage" (D6) — level 1, no `link_lost`, `link_restored`. (existing: `level_1_between_20_and_60_seconds_and_no_link_lost`) The real-device tolerance of 30–60 s stays a sentence in the requirement.
- confirmed: "Level thresholds" — 19 999 ms level 0, 20 000 level 1, 59 999 level 1, 60 000 level 2, 179 999 level 2, 180 000 level 3. (existing: `link.rs` `escalation_levels_follow_last_alive_thresholds`)
- confirmed: "One alarm per outage" (D8b) — a 10-minute outage gives exactly one `link_lost` and exactly one `link_restored`. (new core test)

### Questions

- [x] Q42 E1–E5. Owner: yes.

### Seam

Core, sim, Android acceptance DSL, gate.

## Rule: Escalation feedback per device (R18) — colours come from `connection-status` (D5); the baby never uses sound or vibration

### Examples

- confirmed: "Baby side during a long outage" — the baby reaches level 3 and shows only the dim red pulse; the platform plays no sound and starts no vibration. (existing `KioskTests.kt`, gets a marker; vibrator and audio as fakes)

### Questions

- [x] Q43 E1; parent details (vibration every 10 s, tone, DND) go to the `parent-alerts` audit. Owner: yes.

### Seam

Android Robolectric.

## Rule: Deliberate stop is not an outage (R19) — `stop` sends a stop notice; an authenticated stop gives `peer_stopped` with one non-repeating alert and no escalation; the parent may acknowledge it to stop itself

Spec text gains the acknowledgement: `acknowledge_peer_stopped` on the parent in `peer_stopped` stops the parent; it is ignored when stale (a new attempt of the restarted baby is in progress or its new session is connected) and on the baby.

### Examples

- confirmed: "Baby is stopped on purpose" — the parent shows exactly one alert (`PeerStopped`), level 0 for 300 s, no `link_lost`, no attempt toward the stopped baby for 30 s; after the baby restarts the link is `connected` within 20 s with neither `link_lost` nor `link_restored`. (existing: `link_pair.rs` `baby_stop_is_peer_stopped_for_the_parent_not_an_outage`)
- confirmed: "Parent is stopped on purpose" — mirrored: the baby is `peer_stopped` at level 0. (existing: `parent_stop_is_peer_stopped_for_the_baby_not_an_outage`)
- confirmed: "Stop notice lost" (failure) — the baby is stopped while its network is already gone and the notice never reaches the parent; the parent treats it as an outage: `reconnecting`, level 2 at the latest at `last_alive` + 62 s, `link_lost`. (new core test; `a_crash_is_an_outage_not_a_stop` as the crash variant)
- confirmed: "Parent acknowledges a deliberate stop" — in `peer_stopped` the parent taps the notice and becomes `stopped` and stays so; while a new attempt of the restarted baby is in progress, or once its new session is connected, the tap is ignored and monitoring continues; on the baby the input has no effect. (existing: `acknowledging_a_deliberate_baby_stop_stops_the_parent`, `an_acknowledgment_while_the_restarted_babys_attempt_is_in_progress_keeps_monitoring`, `a_stale_peer_stopped_acknowledgment_keeps_monitoring`)

### Questions

- [x] Q44 E1–E3. Owner: yes.
- [x] Q45 The acknowledgement (E4) goes into R19 as text and scenario. Owner: yes.

### Seam

Core and sim (`sim/stop-baby.json`).

## Rule: Authenticated signaling stop (R20) — a mailbox stop is a sealed envelope bound to the receiver's current session; failing, misaddressed, retired-sender or repeated stops are ignored

### Examples

- confirmed: "Relay forges a stop" (failure) — ignored; level 2 at the latest at `last_alive` + 62 s. (existing: `link_pair.rs` forged-stop test, `sim/attack-forged-stop-outage.json`)
- confirmed: "Stored stop after a restart" (failure) — ignored; level 2 at the latest at `last_alive` + 62 s. (existing: `a_stored_stop_after_a_parent_restart_is_ignored`, `sim/stored-stop-after-parent-restart.json`)
- confirmed: "Stored stop from a retired sender session" (failure) — ignored; level 2 at the latest at `last_alive` + 62 s. (existing: `a_stored_baby_stop_after_the_baby_restarted_is_ignored`, `a_stored_stop_is_ignored_when_the_baby_restarted_before_it_was_delivered`, `sim/stored-baby-stop-after-baby-restart.json`)
- confirmed: "Replayed stop" (failure) — a real stop is delivered, then the same envelope id arrives again after the restart; nothing changes. (existing: `a_replayed_stop_changes_nothing`)
- confirmed: "Stop for another session" (failure) — a real stop addressed to an earlier parent session is ignored. (new test unless the stored-stop test already isolates it; checked in the slice)

### Questions

- [x] Q46 E1–E5. Owner: yes.

### Seam

Core and sim.

## Rule: Acknowledge and snooze (R21) — `acknowledge_alarm` silences levels 2 and 3 for 5 minutes, state stays red, the level holds at 2 meanwhile and jumps to 3 afterwards if still down; snooze affects noise only

Spec text gains: while acknowledged the level stays 2, even past 180 s; acknowledge is ignored below level 2 and on the baby, and cleared on recovery (D8c).

### Examples

- confirmed: "Parent is checking" — acknowledged at level 2 after 80 s of outage; level 2, silent and red until acknowledgement + 299 999 ms; level 3 at acknowledgement + 300 000 ms. (existing: `link_pair.rs` `acknowledge_mutes_for_five_minutes_then_jumps_to_level_3`)
- confirmed: "Acknowledge below level 2" (failure, D8c) — at 10 s of outage (level 0) the acknowledgement is ignored, no `AlarmAcknowledged`. (same test)
- confirmed: "Acknowledge on the baby" (D8c) — no effect. (existing: `only_the_parent_can_acknowledge`)
- confirmed: "Acknowledgement cleared on recovery" (D8c) — acknowledged, then recovered; on the next outage level 2 alarms normally at 60 s. (existing: `acknowledgement_is_cleared_on_recovery`)
- confirmed: "Snooze never mutes escalation" (failure) — noise snooze is active for 10 minutes, then the link fails; level 2 and `link_lost` still come at 60 s. (new core test)

### Questions

- [x] Q47 E1–E5 and the sentence that the level holds at 2 while acknowledged. Owner: yes.

### Seam

Core and sim (`sim/acknowledge-then-down.json`).

## Rule: Restoration (R22) — after a verified attempt following level >= 1 emit `link_restored{down_ms}` and stop alarm output; listen intent is re-sent after an outage under 60 s and reset otherwise

Fact (2026-12-02): `down_ms` is measured from `last_alive` (last DataChannel message) to the new verification, and the listen decision uses the same value (`down_ms < 60 000` resumes).

### Examples

- confirmed: "Listen mode after a short outage" — 30 s outage; listening resumes without a new tap, the baby's mic is on again, no `ListenChanged`. (existing: `link_pair.rs` `listen_intent_is_resent_after_a_short_outage_and_reset_after_a_long_one`)
- confirmed: "Listen mode after a long outage" (failure) — 90 s outage; listening is off, exactly one `ListenChanged{false}`, mic off. (same test)
- confirmed: "60-second boundary" — `down_ms` 59 999 resumes listening, 60 000 resets it. (new core test)
- confirmed: "Restored reports down time" — last DataChannel message at T, next verification at T + 97 500 ms: `link_restored{down_ms: 97 500}` and alarm output ends. (corrects the first proposal "90 s off gives 90 000–92 000", which ignored up to one heartbeat interval before the cut and the backoff after it)

### Questions

- [x] Q48 E1–E3; boundary checked in the code: inclusive at 60 000 as proposed. Owner: yes.
- [x] Q49 E4 with the corrected values. Owner: yes.

### Seam

Core.

## Rule: Missed events (R23) — after an outage the baby reports noise it heard while down; the report is complete only if samples covered the whole outage with no gap above 2 000 ms

### Examples

- confirmed: "Baby process restarted during the outage" (failure) — `complete = false`. (existing: `link_pair.rs:1552`)
- confirmed: "Noise during a fully covered outage" — outage >= 30 s with continuous samples and at least one loud event: `complete = true`, count >= 1, max level >= 0.5, no audio. (existing: `link_pair.rs:1457`)
- confirmed: "Audio gap boundary" (failure, D8f) — largest sample gap 2 000 ms: `complete = true`; 2 001 ms: `complete = false`. (new boundary test; `link_pair.rs:1522` stays)
- confirmed: "No samples at all" (failure) — `complete = false`. (existing: `link_pair.rs:1510`)

### Questions

- [x] Q50 E1–E4; the parent's display of the count is audited with `parent-alerts`. Owner: yes.

### Seam

Core.

## Rule: Signaling transport liveness (R24) — an open mailbox pings every 15 s and is closed and reopened after 35 s without any message; signaling loss never touches a verified attempt

### Examples

- confirmed: "Signaling drops, media continues" — the mailbox socket dies during the probe of a verified link; the link stays `connected`. (existing: `link_pair.rs:675`)
- confirmed: "Half-open relay socket" (failure) — link down, socket silent but not closed: still open at 34 999 ms without a message, `close_mailbox` and a new open at 35 000 ms. (new core test)
- confirmed: "Ping cadence" — an open, quiet mailbox sends exactly one `ping` every 15 000 ms. (new core test)

### Questions

- [x] Q51 E1–E3. Owner: yes.

### Seam

Core (web half-open handling in Vitest if a seam exists).

## Rule: Clock and time jumps (R25) — the core runs on a monotonic clock fed by the platform; a long tick gap is handled like elapsed time, never as a backwards step

### Examples

- confirmed: "Ten-minute Doze gap, peer alive" — next tick 600 000 ms later, the peer's next message arrives within the liveness window: stays `connected`, no `link_lost`. (existing: `link_pair.rs:1018`)
- confirmed: "Ten-minute Doze gap, peer gone" (failure) — same gap, no message: normal escalation, then recovery. (existing: `link_pair.rs:1043`)
- confirmed: "Clock runs backwards" (failure) — an input carries a smaller time than the previous one: the core treats it as the previous time, no jump in level or timers; the web clamps `Date.now()`. (existing: `link_pair.rs:1065`, `apps/web` `clock.test.ts`)

### Questions

- [x] Q52 E1–E3. Owner: yes.

### Seam

Core, sim (`time-jump-*.json`), Vitest.

## Rule: Wall clock input (R26) — the wall clock feeds only `here` and the `clock_skew` comparison; it never drives liveness, escalation or scheduling

Fact (2026-12-02): `link.rs` `CLOCK_SKEW_S = 600`, compared with `>`.

### Examples

- confirmed: "Wall clock jumps by an hour" (failure, D7) — verified link, wall clock +3 600 s and −3 600 s: liveness and level unchanged, no `open_mailbox`, no event. (new test; `link.rs:4385` stays)
- confirmed: "Clocks of the two devices disagree" — skew 601 s: `clock_skew` hint on both devices; 600 s: none; signaling and escalation unaffected. (existing: `parent_pin.rs:353`/`:366`, boundary test new)

### Questions

- [x] Q53 E1–E2; no own scenario for the platform reporting cadence. Owner: yes.

### Seam

Core.

## Rule: Process death (R27) — the parent service is sticky and resumes from the stored pairing; a baby that cannot restart posts a resume notification; the parent escalates meanwhile; onboarding names the parent phone as the single point of failure

### Examples

- confirmed: "OS kills the baby process" (failure) — baby process force-stopped: `link_lost` on the parent at most 75 s later; level 3 at 180 s, held until the baby runs again. (existing: gate AC-4; level 3 via R17)
- confirmed: "Baby cannot restart monitoring" (failure) — baby starts without a readable pairing or with a refused foreground service: exactly one `babyResume` notification, the service ends; the parent role never posts it. (new Robolectric test)
- confirmed: "Parent service is sticky" — parent service with a valid pairing returns `START_STICKY` and monitoring runs again; after `stop` it returns `START_NOT_STICKY`. (new Robolectric test)
- confirmed: "Onboarding names the single point of failure" (D12) — the parent setup screen shows one catalogue sentence that alerts arrive only on this parent device; a UI test finds it by test id on Android and web. (new)

### Questions

- [x] Q54 E1–E3. Owner: yes.
- [x] Q55 D12 option A (build the onboarding sentence). Owner: yes.

### Seam

Gate, Robolectric, Compose UI test, Playwright.

## Rule: Sans-IO interface contract (R28) — serde-JSON inputs and actions; `message_keys()`; the baby's first audio m-line is `sendonly` (the talk line belongs to `talk-back`)

### Examples

- confirmed: "Baby SDP would receive audio" (failure) — monitoring line `sendrecv`, `recvonly` or `inactive`: the attempt ends with `baby_sdp_bad_direction`, no offer leaves the device. (existing: `link_pair.rs:447`, `attempt.rs` unit tests)

### Questions

- [x] Q56 E1 and the spec wording "first audio m-line". Owner: yes.

### Seam

Core.

## Rule: Noise escalation timer (R29) — optional delay (`None` or under 1 s is off); `noise_escalated` once per event when the delay has passed since `max(event start, armed)` without acknowledgment; listen, snooze and acknowledge-noise acknowledge

### Examples

- confirmed: "Noise nobody reacts to" — delay 120 000 ms, alert at T, the event stays loud: nothing at T + 119 999, exactly one `noise_escalated` at T + 120 000, none after. (test changed 60 s -> 2 min, D7, plus boundary)
- confirmed: "Parent listens in time" — listen at T + 30 000: no escalation for this event; same for snooze and acknowledge-noise. (existing: `link_pair.rs:1209`, values per D7)
- confirmed: "Already listening" — listen on when the event starts: no escalation. (existing: `link_pair.rs:1227`)
- confirmed: "Timer off" (failure) — delay `None`, 10 minutes of continuous noise: no escalation. (existing: `link_pair.rs:1238`, 150 s -> 10 min per D7)
- confirmed: "Delay set during an event" — delay 120 s set at T + 60 000: escalation at T + 180 000, not at once. (existing: `link_pair.rs:1248`)
- confirmed: "Minimum delay" (failure, D8g) — 999 ms switches the timer off, 1 000 ms on. (unit test `link.rs:4890` plus boundary)
- confirmed: "Short noise, then quiet" (D13) — delay 120 s, one alert, then quiet: the event ends after 2 quiet minutes, no escalation. (new core test)

### Questions

- [x] Q57 E1–E6. Owner: yes.
- [x] Q58 D13 option A (spec follows code). Owner: yes.

### Seam

Core.

## Rule: Noise event lifecycle (R30) — an event is fed only by noise-gate alerts and loud heartbeats (already filtered by the hold time); it ends 120 000 ms after the last loud signal; the next alert starts a fresh event

### Examples

- confirmed: "New event after quiet" — escalated event, 2 quiet minutes, noise again: a new event, escalation only after the delay again. (existing: `link_pair.rs:1261`)
- confirmed: "Quiet boundary" — last loud signal at L: an alert at L + 119 999 belongs to the same event and does not escalate again; at L + 120 000 a new event starts. (new boundary test)
- confirmed: "Loud heartbeat extends the event" — loud baby heartbeats without a new alert keep the event open and it escalates. (existing: `link_pair.rs:1321`)
- confirmed: "Short knocks never reach the parent" — two sounds under 1 s each, 30 s apart: no noise alert, no event (refers to `audio-monitoring` "Door slams").

### Questions

- [x] Q59 E1–E3. Owner: yes.
- [x] Q60 times stay; spec wording states that a loud signal is already filtered by the hold time; the room-activity indicator (option B) becomes its own change. Owner: yes, and build B now instead of a backlog IDEA.

### Seam

Core.

## Divergences (spec vs code, owner decided 2026-11-30)

- [x] D1 R5 unasked offer: the parent builds an attempt for an offer without a matching `re` (fresh `aid`) and keeps its request open (`link.rs` offer handling). Owner: spec follows code; "adopt" only means an offer with a matching `re` gets the request id; add the failure scenario "request lost, baby offers after 2.5 s". Mapped in rule R5.
- [x] D2 R1/R3 parent restart: a verified baby holds no mailbox, so the request never arrives; the baby's liveness timeout (<= 25 s after the last message) closes the attempt, it reopens its mailboxes and offers. Owner: spec follows code; scenario "Parent restarts while the baby is verified": restart at t0, baby re-offers <= 27 s after t0, both `connected` again, max level 1 on both sides, no `link_lost` (existing: `sim/parent-restart.json`, `link_pair.rs` `request_offer_after_parent_restart`). Removed from R1.
- [x] D3 R10.S2 server restart while connected: no mailbox is open while verified, members are never seen. Owner: spec follows code; scenario: server restart while verified leaves the verified attempt and state unchanged and opens no mailbox. A restart during the 30-minute probe is not a scenario.
- [x] D4 R13 `UNSUPPORTED_PROTOCOL` while verified: no mailbox open, the error after `welcome` is ignored; after loss a rejected `hello` gives the sticky `update_required` hint, signaling retries every 30 s, never terminal once `paired_before`. Owner: spec follows code; failure scenario "relay rejects after loss": level 3 at 180 s, cause `update_required`, not terminal. "Outdated own relay while the project server works" stays and gets a new two-mailbox test.
- [x] D5 R18 colours: link-supervision says parent yellow at level 0 and a baby edge at levels 0 and 1; `connection-status` and code say parent blue at level 0, baby nothing at 0, orange at 1, dim red from 2. Owner: R18 refers to `connection-status` for colours instead of repeating them.
- [x] D6 R17.S3 grey zone cannot fail. Owner: replace with "45 s outage: level 1, no `link_lost`, `link_restored` after recovery" (existing: `link_pair.rs` 45 s test); the real-device tolerance (30–60 s) stays a sentence in the requirement.
- [x] D7 values: spec values stay, tests follow: short outage DSL test 25 s -> 20 s; noise tests 60 s / 20 s / 150 s -> 2 min / 30 s / 10 min; wall clock 1 day on an unverified link -> new test, 1 h on a verified link, no mailbox reopened.
- [x] D8 unstated behaviour. Owner: new link-supervision scenarios for (a) liveness boundary 25 000 ms alive / 25 001 ms lost, (b) `link_lost` once per outage, (c) acknowledge ignored below level 2, parent only, cleared on recovery, (d) terminal state accepts only `stop`, (e) no attempts toward a `peer_stopped` peer, (f) missed events complete only without an audio-sample gap over 2 s, (g) minimum noise escalation delay 1 s. Exact examples are mapped in the round of their requirement. No action: 30-minute probe, 6 s resend and 20 s abandon (`signaling-mailboxes`). Later audits: parent-proof wait 10 s and unknown-parent warnings (`pairing`), Android vibration every 10 s (`parent-alerts`).
- [x] D9 R2 late signaling of a failed attempt: the parent replaces an unverified attempt with a late offer that carries the `aid` of the baby's failed attempt (`link.rs` offer handling); an answer carries no `re`, so the baby binds the first answer to its live attempt, a late answer for attempt 1 binds to attempt 2, the real answer is dropped and the attempt times out after 20 s (`attempt.rs` `on_remote_description`). Never a wrong pairing (proof and fingerprint binding), but up to one lost attempt. Owner (Q18, Q19): option A, code follows spec: both sides remember the `aid`s of their last 8 closed attempts and drop signaling for them; answers carry `re` set to the offer's `aid`, and the baby drops an answer without a matching `re` (no fallback for older clients, alpha). Protocol change: Critical Reviewer mandatory for that slice. Discarded: B (write today's behaviour down, one lost attempt per late message), C (parent side only, the baby gap stays).

- [x] D10 R13 outdated own relay: the spec sets the sticky `update_required` hint when one relay refuses while the project server works; the code sets it only when every relay refuses (`link.rs` `on_unsupported_protocol`), because one relay says nothing about the app version. Owner (Q37): option A, spec follows code; a separate "own relay outdated" hint goes to the backlog as `IDEA`. Discarded: B (hint on one relay, may advise the wrong update).

- [x] D11 R15 "Try now": the spec says "Try now" resets the backoff; there is no core input, no Android or web button (`CauseCard.kt`, `CauseCard.svelte`); `signaling-relay` also names "Try again" in its `media_blocked` scenario. Owner (Q39): option A, spec follows code: remove "Try now" from link-supervision and "Try again" from the `signaling-relay` scenario; a button goes to the backlog as `IDEA`. Discarded: B (core `retry_now` plus buttons and copy on both clients; at most 30 s gained, `network_available` already resets the backoff).
- [x] D12 R27 onboarding: the spec requires a single-point-of-failure statement; no catalogue key exists. Owner: build it (option A). Mapped in R27.
- [x] D13 R29/R30 short noise with a long delay: the event ends after 2 quiet minutes before the escalation check, so a single short cry with a 2-minute delay never escalates. Owner: spec follows code (option A). Mapped in R29.
- [ ] D14 R16 "Signal target required" (found in slice 5): `Link::on_server_error` treats `signal_target_required` like a dead mailbox (`signaling_down`), the spec keeps the mailbox open and changes no state. Open: A code follows spec (recommended), B spec follows code.
- [ ] D15 R15 "Try now" (found in slice 9a): D11 assumed no button exists, but both clients render one (`CauseCard.kt` `link_alarm_try_now`, `ParentMonitorParts.kt` `parent_try_now`, `CauseCard.svelte`, `LinkAlarmScreen.svelte`); it feeds `network_available`, which resets the backoff. Open: A keep the button and write it into the spec (no new core input), B remove the button as D11 decided.

## Notes for the delta spec

- Line references above (`link.rs:…`, `link_pair.rs:…`) point at commit 4ecee423, before the core was split into `src/link/` and `tests/link_pair/`; the tasks name tests, not lines.
- A MODIFIED block cannot drop a scenario (`openspec validate` refuses it), so renames keep the old scenario titles with the confirmed content: "Platform loses the network" (Q11), "Parent process restarts while the baby is verified" (D2), "Wrong code at first pairing" names the different-PSK case (Q6), "Grey zone" holds the 45 s example (D6), "Half-open relay socket in a browser" (R24 E2), "Ten-minute Doze gap" (R25 E1). The R1 duplicate (Q3) is removed from the main spec by an editorial commit.
