## MODIFIED Requirements

### Requirement: Relay admission

A relay in Required mode (the LAN relays) SHALL challenge each connection with a single-use nonce and seat it only after a valid `admit`. The joiner SHALL name no room: the relay checks the answer against every registered admission key (at most 4, constant time) and the matching key decides the room; no frame carries a room id. A new parent replaces the old parent socket. The public server runs in Open mode.

#### Scenario: Challenge and admit

- **WHEN** a client connects to a relay in Required mode
- **THEN** the relay sends `{"type":"challenge","nonce":<22 base64url characters>}`, and the client joins with `{"type":"admit","role","protocolVersion","mac"}`, where `mac` is 64 lowercase hex characters and the frame has no room id

#### Scenario: Exact MAC input

- **WHEN** a client computes `mac`
- **THEN** it is the lowercase hex of `HMAC-SHA256(key, "gs-relay-admit/2|" + nonce + "|" + role)`, where `key` is `HKDF-SHA256(PSK, empty salt, info "guardedsleep relay admission v1")` (32 bytes) and `role` is the joining role, `baby` or `parent`, which is the direction; the room id is not an input, and `gs-relay-admit/1` is not accepted

#### Scenario: No room id on the LAN

- **WHEN** a client is admitted on a relay in Required mode and the room fills
- **THEN** the raw text of its `welcome`, `members` and `peer` frames contains no `roomId`, and a `signal` needs none

#### Scenario: Wrong answer

- **WHEN** an `admit` fails verification against every registered key, or the relay holds no key
- **THEN** the relay answers `ADMISSION_FAILED` and closes the socket, and the nonce is spent, so each connection has one attempt

#### Scenario: Four pairings

- **WHEN** four admission keys are registered and each holder joins
- **THEN** each is seated in its own pairing's room, and registering a fifth key is refused (the local server answers `507`) until one is removed

#### Scenario: Newest parent replaces the old socket

- **WHEN** a parent is admitted while another parent socket of the same pairing is still open on a Required relay
- **THEN** the old parent socket is closed (going away, `replaced`) and the new parent takes its place; on an Open relay a second parent is still refused

#### Scenario: Replayed first message

- **WHEN** an attacker on the LAN replays a captured admission answer
- **THEN** it fails against the new nonce and the parent slot stays free

#### Scenario: Unauthenticated socket

- **WHEN** a connection has not been admitted 5 seconds after connecting
- **THEN** the relay closes it

#### Scenario: Open mode on the public server

- **WHEN** a client joins the public signaling server
- **THEN** it is admitted with `hello` and no challenge, `admit` is refused with `INVALID_MESSAGE`, and trust rests on the end-to-end pairing proof, the DTLS fingerprint binding and the unguessable derived room ids
