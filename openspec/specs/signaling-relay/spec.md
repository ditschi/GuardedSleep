# signaling-relay Specification

## Purpose

Bring one baby unit and one parent unit into the same signaling room and forward their WebRTC connection setup, while seeing only connection metadata and treating every client as untrusted. Migrated from ADR-003 §2, ADR-004 §4 and ADR-017 §10, as implemented by the current relay.

## Requirements

### Requirement: Joining a room

A client SHALL join a room within 30 seconds of connecting, with `hello` (role, room id, protocol version), and receive `welcome` with a server-assigned client id. On a relay that requires admission it SHALL instead answer the relay's `challenge` with `admit`. Any other message before joining SHALL be answered with `NOT_JOINED`, a second join message with `INVALID_MESSAGE`. A protocol v3 room id SHALL have the shape of a derived room id; other room ids SHALL be refused.

#### Scenario: Slow client

- **WHEN** a client connects and sends no `hello` for 30 seconds
- **THEN** the relay closes the socket

#### Scenario: Join on a relay without admission

- **WHEN** a client sends `hello` to a relay that runs in Open mode, such as the public server
- **THEN** it receives `welcome`, with no `challenge` before it

#### Scenario: Hello on a relay that requires admission

- **WHEN** a client sends `hello` to a relay that requires admission
- **THEN** the relay answers `ADMISSION_REQUIRED` and closes the socket

### Requirement: Roles and room capacity

A room SHALL hold at most one baby unit and at most `SIGNALING_MAX_PARENTS` parent units (default 1). A second baby unit SHALL be refused with `BABY_TAKEN` and SHALL NOT take over the room. A parent beyond the cap SHALL be refused with `PARENT_CAP`.

#### Scenario: Reconnecting baby while the old socket is still alive

- **WHEN** a baby unit joins a room whose previous baby socket has not been removed yet
- **THEN** the relay answers `BABY_TAKEN` and the new socket is closed, until liveness removes the old one

### Requirement: Protocol version pinning

A room SHALL be pinned to the protocol version of its first member. A client with an unsupported version, or with a version different from the room's, SHALL be refused with `UNSUPPORTED_PROTOCOL` in reply to `hello`.

#### Scenario: v2 client joins a v3 room

- **WHEN** a v2 client sends `hello` for a room whose first member uses v3
- **THEN** it is refused with `UNSUPPORTED_PROTOCOL`

### Requirement: Membership updates

After every join and leave the relay SHALL send `members` (client ids and roles) to everyone left in the room, and SHALL tell existing members about a newcomer with `peer`. An empty room SHALL be deleted.

#### Scenario: Parent leaves

- **WHEN** the parent's socket closes
- **THEN** the baby unit receives a `members` list without the parent

### Requirement: Signal forwarding

The relay SHALL forward a `signal` payload only within the sender's room, to the member named in `to`, with `from` set by the relay to the sender's client id. Without `to` it SHALL forward to the only other member, and SHALL answer `SIGNAL_TARGET_REQUIRED` when more than two members are present. A `to` naming an unknown member or the sender itself, or a `signal` for another room, SHALL be answered with `INVALID_MESSAGE` and not forwarded. The payload SHALL be opaque to the relay.

#### Scenario: Spoofed sender

- **WHEN** a client sends a `signal` and claims another `from`
- **THEN** the forwarded message carries the sender's real client id

### Requirement: Socket liveness

The relay SHALL send a WebSocket ping to every socket every 10 seconds and terminate a socket that did not answer the previous ping, running the normal leave path (cleanup and `members`). It SHALL answer an application `ping` with `pong`.

#### Scenario: Half-open TCP connection

- **WHEN** a baby unit's Wi-Fi drops without closing its socket
- **THEN** the relay removes it within 20 seconds and the parent receives updated `members`

### Requirement: Resource and rate limits

The relay SHALL reject messages larger than 64 KiB and answer unparsable messages with `BAD_JSON`. Per client IP it SHALL limit join attempts (default 20 per minute), new rooms (10 per minute) and open sockets (16); per socket it SHALL limit frames (120 per minute before joining, 600 after). Exceeding a limit SHALL close the socket. It SHALL take the client IP from `X-Forwarded-For` only for a configured number of trusted proxy hops.

#### Scenario: Room stuffing

- **WHEN** one client IP tries to create an eleventh room within a minute
- **THEN** the relay answers `RATE_LIMITED` and closes the socket

#### Scenario: Socket hoarding

- **WHEN** one client IP opens a seventeenth socket while sixteen are open
- **THEN** the relay closes the new socket as `server full`, and sockets from other client IPs are unaffected

#### Scenario: Frame flood

- **WHEN** a socket sends frames faster than its budget allows (a burst of 120 that refills at 120 per minute before joining; 600 once joined)
- **THEN** the relay answers `RATE_LIMITED` and closes the socket

#### Scenario: Behind a reverse proxy

- **WHEN** the server runs behind one trusted proxy with the trust setting on
- **THEN** the limits count the address the proxy appended as the last `X-Forwarded-For` hop, and never log it

### Requirement: Origin allowlist

In production the relay SHALL refuse to start without an allowlist of browser origins, and SHALL refuse WebSocket upgrades from browser origins not on it. Clients without an `Origin` header (native apps) SHALL be accepted.

#### Scenario: Foreign website

- **WHEN** a page on another origin opens a WebSocket to the production relay
- **THEN** the upgrade is refused

### Requirement: Metadata only, no IP logging

The relay SHALL carry only connection metadata (room membership, opaque setup messages and the ICE servers it issues), never media. It SHALL NOT log client IP addresses, room ids, TURN user names or TURN credentials. Reverse proxies in front of it SHALL allow at least 35 seconds of idle time. The project's public deployment SHALL log no client IP address in the signaling server, the reverse proxy or the TURN server.

#### Scenario: Normal session

- **WHEN** a baby unit and a parent unit pair and monitor through the relay
- **THEN** the relay's logs contain neither their IP addresses nor their room id

#### Scenario: Relayed call on the public deployment

- **WHEN** a test client pairs and monitors through the project server with media relayed through its TURN server
- **THEN** no log on the host (the stack's containers, the reverse proxy, the system journal) contains the test client's IP address

### Requirement: Client ICE configuration

Clients SHALL take STUN and TURN servers only from the relays of the pairing (the ICE servers a relay supplied, or otherwise the relay's built-in STUN on port 3478) and from a user-entered TURN server. With "Only same Wi-Fi or my own server" on and no own relay, they SHALL use no STUN or TURN server at all. Clients SHALL NOT contact Google or any other STUN host outside the pairing's relays and `data/stun-servers.json`. A VPN SHALL get no special handling: media MAY use VPN candidates.

#### Scenario: Default install

- **WHEN** a device whose pairing uses only the project server sets up an attempt after the project server supplied ICE servers
- **THEN** STUN and TURN requests go only to the project server's host

#### Scenario: Public STUN not chosen

- **WHEN** "Only same Wi-Fi or my own server" is on and no own relay is configured
- **THEN** no request goes to any STUN or TURN server

#### Scenario: Google STUN in the code

- **WHEN** a change adds a Google or other unlisted public STUN or TURN host to client source or configuration
- **THEN** `just lint` fails

#### Scenario: No direct path between the networks

- **WHEN** attempts fail because no candidate pair connects, not even through TURN
- **THEN** the level-2 troubleshooter shows the `media_blocked` cause in plain words with "Try now" and the advice to use the same Wi-Fi on both, the TURN setting only under Advanced, and the alarm is not replaced

### Requirement: Default signaling configuration

Android release builds and the official web deployment SHALL work without any configured signaling URL: the baby unit SHALL fill the invite with the project signaling server (`signaling-mailboxes` "Project signaling server"), unless "Only same Wi-Fi or my own server" is on. Other web deployments SHALL default to their own origin's `/signaling`.

#### Scenario: Fresh release install

- **WHEN** a release build with no configured signaling URL starts pairing on the baby unit with internet (in CI: against the local server of the test stack)
- **THEN** pairing completes through the project server without any manual input

#### Scenario: Self-hosted web deployment

- **WHEN** a web build without the official-deployment flag starts pairing on the baby unit
- **THEN** the invite names its own origin's `/signaling` and never the project server

#### Scenario: Own server only, nothing configured

- **WHEN** "Only same Wi-Fi or my own server" is on and no own relay is configured
- **THEN** the baby unit explains that pairing needs the same Wi-Fi or an own server, and no internet service is contacted

### Requirement: Built-in STUN

The signaling server SHALL answer STUN Binding requests only, on UDP port 3478, enabled by default; an operator MAY disable it or move its port. A response SHALL be at most 44 bytes and at most 2.2 times the size of its request, and each source address SHALL be limited by a per-IP rate limit (default 60 per minute) and a global cap bounds the total answer rate, so the server is useless as a traffic amplifier while bare 20-byte Binding requests from browsers and libwebrtc are answered.

#### Scenario: Browser Binding request

- **WHEN** a browser sends a 20-byte Binding request without attributes
- **THEN** the server answers with its XOR-MAPPED-ADDRESS

#### Scenario: Amplification attempt

- **WHEN** a client sends many small STUN requests with a spoofed source address
- **THEN** each response is at most 2.2 times its request and at most 44 bytes, and once the address's budget (default 60 per minute) is spent, no further answers are sent

#### Scenario: Other STUN traffic

- **WHEN** the server receives anything other than a well-formed Binding request
- **THEN** it sends no reply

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

### Requirement: ICE servers from the relay

A relay configured with STUN URLs SHALL include them in `welcome`. A relay configured with TURN SHALL send each member of a room holding at least one baby unit and one parent unit an `ice_servers` message with the URLs and a credential of its own, before the membership update that completes the room, and a fresh one at half the credential lifetime while both stay joined. It SHALL NOT send TURN credentials into a room with one role only, and SHALL NOT accept a client request for them.

#### Scenario: Second member joins

- **WHEN** a parent unit joins a room in which the baby unit waits, on a relay with TURN configured
- **THEN** each of them receives an `ice_servers` message with its own credential before it learns that the other is present

#### Scenario: Lone socket

- **WHEN** a client joins a new room and stays alone in it
- **THEN** it receives at most the STUN URLs in `welcome` and never a TURN credential

### Requirement: TURN credential caps

A relay SHALL keep one current TURN credential per member, a renewal superseding the previous one, and at most a configured number of current credentials per client address (an IPv4 address or an IPv6 /64).

#### Scenario: Many credentials from one address

- **WHEN** one client address already holds the configured number of live credentials and joins another complete room
- **THEN** the relay issues it no further credential until one expires, and the room still works without TURN

### Requirement: Host-bound ICE servers in the client

Clients SHALL accept ICE URLs from a relay only when every URL uses `stun:`, `turn:` or `turns:` and its host equals that relay's host, and SHALL drop the whole message otherwise. A new attempt SHALL get the union of the sets still valid for at least another 30 seconds, the relay's built-in STUN for each relay without a set, and nothing when the pairing has no relay mailbox.

#### Scenario: Relay names a foreign TURN host

- **WHEN** a relay sends an `ice_servers` message with a URL whose host differs from the relay's own host
- **THEN** the client drops the whole message and uses none of its URLs

#### Scenario: Credential near its expiry

- **WHEN** a new attempt starts 590 seconds after a 600-second credential arrived and no newer one exists
- **THEN** the attempt is configured without that TURN credential

### Requirement: Short-lived TURN credentials

TURN credentials SHALL follow the coturn REST scheme: the user name is the expiry time in Unix seconds, a colon and 16 random bytes in base64url, never the room id or a value derived from the PSK; the password is the base64 HMAC-SHA1 of the user name under the TURN secret shared with the TURN server. The lifetime SHALL be at most 600 seconds.

#### Scenario: Credential checked by coturn

- **WHEN** a client uses an issued credential at a coturn configured with `--use-auth-secret` and the same secret before it expires
- **THEN** coturn accepts the allocation

#### Scenario: Expired credential

- **WHEN** a client starts a new allocation with a credential whose expiry has passed
- **THEN** coturn refuses it

#### Scenario: Relayed night

- **WHEN** a relayed call runs for 15 minutes on an allocation made with a 60-second credential
- **THEN** the allocation keeps relaying, so a relayed night does not drop when its credential expires

### Requirement: TURN secret and credential handling

The TURN secret SHALL come only from the deployment environment, never from source, an image or a client, and the relay SHALL never log it. Clients SHALL never log, persist, put into an invite or a mailbox update, or forward a TURN credential.

#### Scenario: Paired web client reloads

- **WHEN** a web client that received a TURN credential is reloaded
- **THEN** no TURN credential is found in browser storage, and the log canary finds none in any log

### Requirement: Own relay URLs in the invite

A user MAY add own relay URLs in Advanced; they SHALL be added to the invite as own-relay mailboxes.

#### Scenario: Own relay added in Advanced

- **WHEN** a user adds an own relay URL in Advanced and starts pairing on the baby unit
- **THEN** the invite contains that relay as an own-relay mailbox

### Requirement: Opaque signal payloads

The relay SHALL treat every `signal` payload as an opaque sealed envelope.

#### Scenario: Relay forwards a signal payload

- **WHEN** the relay receives a `signal` payload
- **THEN** it treats it as an opaque sealed envelope without interpreting its content

### Requirement: Source offer

The signaling server SHALL answer `GET /source`, under any path prefix, with a redirect to the source repository of the running version, and the web client and the Android app SHALL show a "Source code" link to it in Settings under About (AGPL-3.0 §13). The request SHALL NOT be logged with the client address.

#### Scenario: A user asks the server for its source

- **WHEN** a browser requests `/source` on the signaling server
- **THEN** the server answers 303 with the repository URL in `Location`

#### Scenario: Source link in Settings

- **WHEN** a user opens Settings and About in the web client or the Android app
- **THEN** a link with the id `settings_source_link` leads to the source repository

### Requirement: Daily count of active pairings

When counting is on, the relay SHALL count each pairing at most once per UTC day, at the moment a join leaves the pairing's own room with a baby device and a parent device in it at the same time. A baby device with two parent devices has two pairings and therefore two rooms. It SHALL NOT count a room with only one role. The count SHALL use only what the relay sees for signaling; devices SHALL send nothing for it.

#### Scenario: Same pairing connects five times

- **WHEN** the same pairing connects 5 times on one UTC day
- **THEN** it is counted as 1

#### Scenario: Baby with two parent devices

- **WHEN** a baby device and its 2 parent devices connect on one UTC day
- **THEN** 2 active pairings are counted

#### Scenario: Baby waits alone

- **WHEN** a baby device waits in its room and no parent device joins
- **THEN** 0 active pairings are counted

#### Scenario: Session over midnight

- **WHEN** a pairing connects at 22:00 UTC and stays connected until 06:00 UTC without a reconnect
- **THEN** it is counted as 1 on the day it started and as 0 on the next day

### Requirement: Only the daily total leaves memory

At its first tick after the UTC day changes, the server SHALL write one log line with the date and the number of active pairings and SHALL then delete every id held for the count. It SHALL NOT write room ids, IP addresses or any other identifier for the count to a log, a disk or another host, and SHALL NOT save the count across a restart.

#### Scenario: Line at midnight

- **WHEN** 37 pairings were active on 10 January 2027 and the clock reaches 00:00 UTC
- **THEN** the log contains the line `2027-01-10 active_pairings=37` and the relay holds no id of that day for the count

#### Scenario: No identifier in the logs (failure)

- **WHEN** a test client with a known room id and a known IP address is counted and the day changes
- **THEN** all server logs contain 0 hits for the room id and 0 hits for the IP address

### Requirement: Incomplete days are marked

The count line of a day that was not counted in full SHALL carry the marker `incomplete`. A day is not counted in full when counting started after the day began, when the server's clock did not move from the previous day directly into it, or when a pairing was left out because the limit of the count was reached.

#### Scenario: Restart in the afternoon (failure)

- **WHEN** 20 pairings were counted, the server restarts at 15:00 UTC and 12 pairings connect after it
- **THEN** the line of that day reads `active_pairings=12 incomplete` after the date

### Requirement: The count is limited per day

The relay SHALL hold at most 100,000 ids for the count of one UTC day. Once it holds that many, it SHALL leave further pairings of that day out of the count and SHALL mark the day as incomplete. Reaching the limit SHALL NOT change how the relay admits devices or forwards messages.

#### Scenario: Made-up rooms reach the limit (attack)

- **WHEN** someone opens more than 100,000 made-up rooms, each with both roles, on one UTC day that was counted from its start
- **THEN** the relay holds 100,000 ids for the count, the line of that day reads `active_pairings=100000 incomplete` after the date, and pairing and monitoring go on as before

### Requirement: Counting is off by default

The server SHALL count active pairings only when its operator switched the count on. Without the switch it SHALL hold no id for a count and SHALL write no count line.

#### Scenario: Own server without the setting

- **WHEN** an own server runs without the setting and pairings connect over a change of the UTC day
- **THEN** nothing is counted and the log contains no count line

#### Scenario: Project server with the switch

- **WHEN** the project server runs with the switch on over a change of the UTC day
- **THEN** the log contains exactly one count line for the ended day
