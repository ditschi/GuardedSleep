# Example map

Source: gap report of 2026-12-02 (pairing audit, base 4ecee423): 18 requirements, 25 scenarios, no marker, no failure-labelled scenario. Seams: core = Rust tests in `crates/guardedsleep-core` (codec, fingerprint, `link_pair`), JVM = Android platform tests (`PairingStore`, `RunListener`, `PairingPayload`), web = Vitest (`pairing-keeper`).

## Scope

- [x] Q1 Requirements owned by other active changes get markers only, no delta here: "One baby unit and one parent unit" and "One stored pairing per role" (`multi-parent-pairings`), "Invite shown by the baby unit" (`alpha-connection-model`, `alpha-field-test-feedback`), "Invite payload v4" and "Invite size limit" (`alpha-connection-model`), "Signaling transport security" (`add-offline-lan`). Owner (2026-12-02): yes.
- [x] Q2 "One stored pairing per role" says one slot per role, `multi-parent-pairings` builds two per role ("Saved pairings and connection names"). That change gets a REMOVED delta for it; this change does not touch it. Owner: yes.
- [x] Q13 The audits of `parent-alerts` and `audio-monitoring` wait until `redesign-calm-ui`, `alpha-field-test-feedback` and `add-talk-back` are archived. Owner: yes.

## Rule: Fingerprint source (P1) — the proof binds the fingerprint of the real `a=fingerprint:` line; a value hidden inside another line is ignored

### Examples

- confirmed: "Fingerprint hidden in another line" — SDP with `s=a=fingerprint:sha-256 <fp1>` and a real line `a=fingerprint:sha-256 <fp2>`: the extractor returns fp2, the one DTLS authenticates. (existing: `pairing/tests/fingerprint.rs` `fingerprint_inside_another_line_is_invalid`, renamed)
- confirmed: "Only a hidden fingerprint" (failure) — the only SHA-256 value is inside `s=`: no fingerprint, the attempt fails with `fingerprint_invalid`. (new or existing extractor test plus a `link_pair` assertion on the failure reason)

### Questions

- [x] Q3 Spec follows code: the hidden value is ignored, not fatal. Owner: yes.

## Rule: Invite rejection (P2, P3, P8) — everything that is not a valid v4 invite is "not our code"

### Examples

- confirmed: "Relay given as an IP address" (failure) — `r:203.0.113.7:443` or `r:[2001:db8::1]`: rejected as not our code. (new core test; codec change: today an IPv4 literal passes as a host name)
- confirmed: "Invite over the size limit" (failure) — a syntactically valid invite of 301 bytes is rejected as not our code; the same invite padded to exactly 300 bytes parses. (new or sharpened core test)
- confirmed: "Loopback in a release build" (failure) — `l:127.0.0.1:8787` or `l:[::1]:8787` with dev loopback off (release) is rejected as not our code; with dev loopback on (debug builds) it parses. (existing codec tests if present, else new; Android `PairingPayload` passes `BuildConfig.DEBUG`)

### Questions

- [x] Q4 P2: code follows spec, IP literals in `r:` are rejected (core codec change with test). Owner: yes.
- [x] Q5 P3: the size limit joins the rejection list, 300 valid / 301 rejected. Owner: yes.
- [x] Q10 P8: failure scenario "loopback in a release build is rejected". Owner: yes.

## Rule: One invite codec in the core (P4, expiry) — the core classifies every text

### Examples

- confirmed: "Unknown field" — a valid v4 invite with an extra field `"z":1` parses to the same PSK, mailboxes and expiry. (existing parser test if present, else new)
- confirmed: "Expiry boundary" (failure) — with now = `x` the invite is rejected as expired; with now = `x - 1` it parses. (new core test)
- confirmed: "Empty paste" (failure) — `""` and whitespace only are rejected as incomplete paste. (existing or new)

### Questions

- [x] Q6 P4: unknown fields are ignored, spec follows code. Owner: yes.
- [x] Q12 Expiry: `x` = now is expired, `x` = now + 1 s is valid; empty or whitespace is an incomplete paste. Owner: yes.

## Rule: Pairing persisted only after verification (P5)

### Examples

- confirmed: "Baby unreachable during pairing" (failure) — the parent accepted a code, no attempt verifies; at 20 000 ms after the start the parent shows that the baby unit is unreachable, at 19 999 ms not yet; nothing is stored. (Android `RunListener` JVM test, web `pairing-keeper` Vitest)

### Questions

- [x] Q7 Values 19 999 / 20 000 ms, nothing stored. Owner: yes.

## Rule: Security warnings are rate limited (P6) — refused senders raise one warning per 5 minutes

### Examples

- confirmed: "Warnings are rate limited" — a pinned baby refuses an unknown parent at t = 0, 100 s and 299 999 ms: one `security_warning{unknown_parent_attempt}` at t = 0; another refusal at 300 000 ms raises the second. The parent refusing a sender of the baby role that is not the pinned baby raises `wrong_key_attempt` under the same limit. (core `link_pair` test)

### Questions

- [x] Q8 At most one warning per 300 000 ms, keys `unknown_parent_attempt` (baby) and `wrong_key_attempt` (parent). Owner: yes.

## Rule: Parent secret persistence (P7)

### Examples

- confirmed: "Secret never reached the baby" (sharpened) — after the invite window, the parent counts baby envelopes without a pin tag (and attempts without a baby proof); after the 3rd its cause is `baby_unrecognised`, after the 2nd not yet; the baby, which never pinned, shows the cause `pair_again`; the parent never sends the secret again. (core `parent_pin/window.rs`)

### Questions

- [x] Q9 Three untagged baby envelopes or proof-less attempts after the window; the baby shows that it needs a new code. Owner: yes. (Keys as built: parent `baby_unrecognised`, baby `pair_again`; the draft name `baby_needs_new_code` was a core function name, corrected 2026-12-02.)

## Rule: Encrypted storage of pairing material (P10)

### Examples

- confirmed: "Keystore busy at start" (failure) — decrypting the stored pairing fails transiently: the record is kept, monitoring does not start, the next start retries and succeeds. (Android `PairingStore` JVM test, `PairingLoad.Unreadable`)
- confirmed: "Key lost" (failure) — the Keystore key is gone (restore to a new phone, cleared credentials): the record is deleted and the user is asked to pair again. (Android `PairingStore` JVM test, `PairingLoad.Absent`)

### Questions

- [x] Q11 Two failure scenarios as above. Owner: yes.

## Markers on existing tests

Every other scenario of the main spec gets a marker on the test that proves it (task 1.1); a scenario without a test gets one in its slice.
