## MODIFIED Requirements

### Requirement: Parent secret persistence

The platform SHALL durably persist the parent secret before executing any later action that could send it, and the secret SHALL be sent only while the invite is valid. After the invite window, a parent unit whose secret the baby unit never acknowledged SHALL show the cause `baby_unrecognised` after 3 baby envelopes or attempts in a row without a pin tag or baby proof, and the baby unit, which never pinned, SHALL show `pair_again`.

#### Scenario: Acknowledgement lost before a parent restart

- **WHEN** the baby unit's acknowledgement of the parent secret is lost and the parent unit restarts
- **THEN** the parent unit still holds the persisted secret and reconnects without forgetting the pairing

#### Scenario: Secret never reached the baby

- **WHEN** the DataChannel fails right after the first verification and the parent unit restarts after the invite expired
- **THEN** the parent unit shows `baby_unrecognised` after the 3rd untagged baby envelope and not after the 2nd, the baby unit shows `pair_again`, and neither sends the secret again

### Requirement: Invite rejection

A payload with another version (including v3), a PSK of the wrong length, an invalid or unknown mailbox kind (including the removed `n:`), a relay mailbox whose host is an IP literal, a loopback LAN mailbox outside debug builds, more than six mailboxes, more than 300 bytes or a missing expiry SHALL be rejected as not a GuardedSleep code.

#### Scenario: Foreign QR code

- **WHEN** the parent scans a QR code that is not a v4 GuardedSleep invite
- **THEN** pairing is rejected as "not our code" and nothing is stored

#### Scenario: Link-local address

- **WHEN** an invite names a LAN mailbox with an `fe80::` address
- **THEN** it is rejected as not a GuardedSleep code

#### Scenario: Relay given as an IP address

- **WHEN** an invite names the relay mailbox `r:203.0.113.7:443` or `r:[2001:db8::1]`
- **THEN** it is rejected as not a GuardedSleep code

#### Scenario: Invite over the size limit

- **WHEN** an otherwise valid invite is 301 bytes long
- **THEN** it is rejected as not a GuardedSleep code, while the same invite at exactly 300 bytes is accepted

#### Scenario: Loopback in a release build

- **WHEN** a release build reads an invite with the LAN mailbox `l:127.0.0.1:8787` or `l:[::1]:8787`
- **THEN** it is rejected as not a GuardedSleep code, while a debug build accepts it

### Requirement: Fingerprint source

The fingerprint bound by the proof SHALL be parsed only from SDP lines that start with `a=fingerprint:`; a value inside any other line SHALL be ignored. Exactly one distinct, well-formed SHA-256 value SHALL be accepted. Otherwise the attempt SHALL fail with `fingerprint_invalid`.

#### Scenario: Fingerprint hidden in another line

- **WHEN** a relay puts a second SHA-256 fingerprint into another SDP line next to the real `a=fingerprint:` line
- **THEN** the hidden value is ignored and the proof binds the fingerprint of the real line

#### Scenario: Only a hidden fingerprint

- **WHEN** the only SHA-256 fingerprint of an SDP is inside a line that does not start with `a=fingerprint:`
- **THEN** the attempt fails with `fingerprint_invalid`

### Requirement: Pairing persisted only after verification

The parent unit SHALL persist a pairing only after its first verified attempt, so a wrong or foreign code never leaves a stored pairing. When no attempt has verified 20 000 ms after the parent accepted the code, it SHALL show that the baby unit is unreachable. A stored pairing SHALL record that the PSK was verified, and SHALL allow monitoring to start again with one tap, without a new QR scan.

#### Scenario: Wrong code

- **WHEN** the parent scans a valid-looking code whose baby unit never verifies
- **THEN** no pairing is stored

#### Scenario: Baby unreachable during pairing

- **WHEN** the parent accepted a code and no attempt has verified
- **THEN** it shows that the baby unit is unreachable at 20 000 ms and not at 19 999 ms, and no pairing is stored

### Requirement: Encrypted storage of pairing material

On Android the PSK, the derived room id, the mailbox set and the parent secret SHALL be stored encrypted with an AES-GCM key held in the Android Keystore (StrongBox when available). A transient decryption failure SHALL keep the record; a lost key SHALL delete it. Pairing material SHALL NOT appear in logs, Intents, Bundles, URLs or saved UI state, and app backup SHALL be disabled.

#### Scenario: Pasted code in the UI

- **WHEN** the parent pastes an invite into the text field and the activity is recreated
- **THEN** the pasted text is not restored from saved instance state

#### Scenario: Mailbox update stored

- **WHEN** the parent receives a mailbox update from the baby device
- **THEN** the new set is stored in the same encrypted record and never in plain preferences

#### Scenario: Keystore busy at start

- **WHEN** decrypting the stored pairing fails transiently at start
- **THEN** the record is kept, monitoring does not start, and the next start reads it and starts monitoring

#### Scenario: Key lost

- **WHEN** the Keystore key of the stored pairing is gone
- **THEN** the record is deleted and the user is asked to pair again

### Requirement: One invite codec in the core

The core SHALL build and parse the invite (the current payload version of "Invite payload"), with the PSK bytes and the current epoch seconds supplied by the platform, and SHALL classify a rejected text as not our code, incomplete paste or expired. Unknown fields SHALL be ignored. Every client SHALL use this codec through its binding, conformance vectors SHALL cover it through every binding, and no platform SHALL parse invite text itself.

#### Scenario: Cut-off paste

- **WHEN** a client passes an invite text that starts with `{` but is not complete JSON
- **THEN** the core rejects it as an incomplete paste, on Android and in the browser alike

#### Scenario: Unknown field

- **WHEN** a valid v4 invite carries an extra field `"z":1`
- **THEN** it parses to the same PSK, mailboxes and expiry as without the field

#### Scenario: Expiry boundary

- **WHEN** an invite with expiry `x` is parsed at `x` and at `x - 1` epoch seconds
- **THEN** it is rejected as expired at `x` and accepted at `x - 1`

#### Scenario: Empty paste

- **WHEN** a client passes an empty text or whitespace only
- **THEN** the core rejects it as an incomplete paste

## ADDED Requirements

### Requirement: Security warnings are rate limited

A sender refused by the pin SHALL raise a security warning, `unknown_parent_attempt` on the baby unit and `wrong_key_attempt` on the parent unit, at most once per 300 000 ms per device, whatever the key.

#### Scenario: Warnings are rate limited

- **WHEN** a pinned baby unit refuses an unknown parent at 0 ms, 100 000 ms, 299 999 ms and 300 000 ms
- **THEN** it raises `security_warning` with `unknown_parent_attempt` at 0 ms and at 300 000 ms only
