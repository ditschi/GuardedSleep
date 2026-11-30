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

## Divergences (spec vs code, owner decides each)

- [ ] D1 R5 unasked offer
- [ ] D2 R1/R3 parent restart mechanism
- [ ] D3 R10 server restart while connected
- [ ] D4 R13 `UNSUPPORTED_PROTOCOL` while verified
- [ ] D5 R18 colours at level 0
- [ ] D6 R17 grey zone cannot fail
- [ ] D7 values in scenarios vs tests
- [ ] D8 built behaviour no link-supervision scenario states
