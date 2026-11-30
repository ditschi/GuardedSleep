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

## Divergences (spec vs code, owner decided 2026-11-30)

- [x] D1 R5 unasked offer: the parent builds an attempt for an offer without a matching `re` (fresh `aid`) and keeps its request open (`link.rs` offer handling). Owner: spec follows code; "adopt" only means an offer with a matching `re` gets the request id; add the failure scenario "request lost, baby offers after 2.5 s". Mapped in rule R5.
- [x] D2 R1/R3 parent restart: a verified baby holds no mailbox, so the request never arrives; the baby's liveness timeout (<= 25 s after the last message) closes the attempt, it reopens its mailboxes and offers. Owner: spec follows code; scenario "Parent restarts while the baby is verified": restart at t0, baby re-offers <= 27 s after t0, both `connected` again, max level 1 on both sides, no `link_lost` (existing: `sim/parent-restart.json`, `link_pair.rs` `request_offer_after_parent_restart`). Removed from R1.
- [x] D3 R10.S2 server restart while connected: no mailbox is open while verified, members are never seen. Owner: spec follows code; scenario: server restart while verified leaves the verified attempt and state unchanged and opens no mailbox. A restart during the 30-minute probe is not a scenario.
- [x] D4 R13 `UNSUPPORTED_PROTOCOL` while verified: no mailbox open, the error after `welcome` is ignored; after loss a rejected `hello` gives the sticky `update_required` hint, signaling retries every 30 s, never terminal once `paired_before`. Owner: spec follows code; failure scenario "relay rejects after loss": level 3 at 180 s, cause `update_required`, not terminal. "Outdated own relay while the project server works" stays and gets a new two-mailbox test.
- [x] D5 R18 colours: link-supervision says parent yellow at level 0 and a baby edge at levels 0 and 1; `connection-status` and code say parent blue at level 0, baby nothing at 0, orange at 1, dim red from 2. Owner: R18 refers to `connection-status` for colours instead of repeating them.
- [x] D6 R17.S3 grey zone cannot fail. Owner: replace with "45 s outage: level 1, no `link_lost`, `link_restored` after recovery" (existing: `link_pair.rs` 45 s test); the real-device tolerance (30–60 s) stays a sentence in the requirement.
- [x] D7 values: spec values stay, tests follow: short outage DSL test 25 s -> 20 s; noise tests 60 s / 20 s / 150 s -> 2 min / 30 s / 10 min; wall clock 1 day on an unverified link -> new test, 1 h on a verified link, no mailbox reopened.
- [x] D8 unstated behaviour. Owner: new link-supervision scenarios for (a) liveness boundary 25 000 ms alive / 25 001 ms lost, (b) `link_lost` once per outage, (c) acknowledge ignored below level 2, parent only, cleared on recovery, (d) terminal state accepts only `stop`, (e) no attempts toward a `peer_stopped` peer, (f) missed events complete only without an audio-sample gap over 2 s, (g) minimum noise escalation delay 1 s. Exact examples are mapped in the round of their requirement. No action: 30-minute probe, 6 s resend and 20 s abandon (`signaling-mailboxes`). Later audits: parent-proof wait 10 s and unknown-parent warnings (`pairing`), Android vibration every 10 s (`parent-alerts`).
