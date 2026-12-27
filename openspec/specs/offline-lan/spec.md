# offline-lan Specification

## Purpose

Monitor between devices on the same Wi-Fi or hotspot without internet, in two topologies: Android ↔ Android with a listener on the baby unit, and Android ↔ PC in local PC mode. Decided in ADR-021 §1 and ADR-012; alpha target (owner, 2026-10-23). The LAN relay is one mailbox of the pairing (`signaling-mailboxes`).

## Requirements

### Requirement: Embedded listener on the Android baby unit

The Android baby unit SHALL run a LAN signaling listener on the shared relay logic only during an active session (while its invite is shown or monitoring runs), on a fixed default port with a fallback, SHALL keep Wi-Fi and multicast locks while it runs, and SHALL stop it when the session ends or the service is killed.

#### Scenario: Monitoring stops

- **WHEN** the baby unit stops monitoring
- **THEN** the listener socket is closed and nothing is advertised any more

#### Scenario: Invite shown

- **WHEN** the baby unit shows its invite on a Wi-Fi network
- **THEN** the listener runs and the invite carries its LAN address

### Requirement: Opaque discovery

The listener SHALL be advertised by NSD under a random per-session token and SHALL NOT advertise anything derived from the PSK or the room id.

#### Scenario: Nosy guest on the Wi-Fi

- **WHEN** a guest browses NSD services on the same Wi-Fi
- **THEN** they see only a random token that changes every session

### Requirement: Local PC mode

The GuardedSleep server binary SHALL offer a local mode that serves the web UI on `http://localhost`, opens the default browser on it, binds the UI and its API only to loopback, checks `Origin` and `Host` on every request, and binds only the signaling port to the LAN. Local PC mode SHALL support both roles offline: the PC as baby unit and the PC as parent unit (the laptop as parent). Alpha means not yet proven, not fewer features (owner, 2026-12-07).

#### Scenario: Malicious website in another tab

- **WHEN** a website in another browser tab sends requests to the local binary
- **THEN** they are refused by the `Origin` and `Host` checks

#### Scenario: Starting local mode

- **WHEN** a user starts the local GuardedSleep app on a PC
- **THEN** the browser opens on the app without the user typing an address

### Requirement: Local mode hardening

In local mode the binary SHALL bind the LAN signaling port only from the first registered admission key until the last one is deleted or the page goes away, SHALL reject on the LAN port every request that carries an `Origin` header and every peer that is not a private address, SHALL use no STUN, SHALL keep no key on disk, and SHALL zeroize keys when they are deleted.

#### Scenario: No pairing registered

- **WHEN** the local app runs and the page has registered no admission key
- **THEN** nothing listens on the LAN

#### Scenario: Browser page tries the LAN port

- **WHEN** a web page opens a WebSocket to the LAN signaling port
- **THEN** the request is refused because it carries an `Origin` header

#### Scenario: Last key deleted

- **WHEN** the page deletes its last admission key or is closed
- **THEN** the LAN port closes and the keys are zeroized

### Requirement: Page lease on the loopback API

The local binary SHALL treat each registered admission key as held by a page that renews a lease over the loopback API, and SHALL drop the keys of a page whose lease has not been renewed for 30 seconds. The page SHALL renew about every 10 seconds. Dropping the last key SHALL close the LAN port.

#### Scenario: Tab killed without cleanup

- **WHEN** the page is closed or crashes without deleting its keys and nothing renews its lease for 30 seconds
- **THEN** the server drops those keys and, with the last one, closes the LAN port

#### Scenario: Page still open

- **WHEN** the page renews its lease every 10 seconds
- **THEN** its keys stay registered and the LAN port stays open

### Requirement: Per-run page token on the loopback API

The local binary SHALL draw a random token of at least 128 bits at every start and hand it out once, as a `SameSite=Strict; HttpOnly` cookie, to the first local HTML GET of the UI (a local process that wins that race denies the UI, it exposes no data). The admission API, `/lan`, `/lan/candidates` and `/lan-bridge` SHALL answer 403 without it (constant-time compare). The token SHALL NOT be logged, put in a URL or required on the LAN port (owner decision 2026-12-07).

#### Scenario: Local process without the cookie

- **WHEN** another process on the PC, or another OS user, calls `PUT` or `DELETE /admission/<handle>`, `GET /lan`, `GET /lan/candidates` or opens `/lan-bridge` without the cookie, or with a wrong one
- **THEN** the request is refused with 403 and no key is registered, removed or held

#### Scenario: Browser opens the app

- **WHEN** the browser the binary opened requests the UI for the first time after the start
- **THEN** the response sets the cookie, a later request without it gets none, and the page's own requests carry it

### Requirement: PC as baby unit

The local binary SHALL report one private address over a loopback endpoint (the default-route interface; no Docker, VPN or link-local address) and the web client SHALL feed it to the core as the baby's own listener address, so it appears in the invite and in the mailbox update. The baby SHALL never open a socket to its own address.

#### Scenario: Laptop as baby unit

- **WHEN** a PC in local mode shows its invite without internet
- **THEN** the invite carries the PC's private LAN address and a phone can pair with it

### Requirement: Browser parent through a loopback bridge

A browser parent in local mode SHALL reach LAN listeners through a bridge socket on the loopback origin, behind the same `Host` and `Origin` checks. The bridge SHALL take its target from the first frame, accept only RFC 1918 or ULA IP literals (no names, link-local, loopback or IPv4-mapped forms) on the configured LAN port or the listener fallback port 8789, and hold no key, because admission runs end to end in the WASM core.

#### Scenario: Bridge target outside the private ranges

- **WHEN** the page asks the bridge to connect to a public address, a host name or a link-local address
- **THEN** the bridge refuses and closes

### Requirement: Bridge connection limits

The bridge SHALL close its socket unless the target immediately sends a valid relay `challenge`, SHALL serve one target per socket and at most four sockets at once within the relay's frame limit, SHALL refuse binary frames from the page, SHALL close a page socket that answers nothing for three relay ping periods, and SHALL log no address.

#### Scenario: Target that is not a GuardedSleep listener

- **WHEN** the target does not send a valid `challenge` immediately
- **THEN** the bridge closes the socket

#### Scenario: Page gone without a close

- **WHEN** a page socket answers none of the bridge's pings for three relay ping periods
- **THEN** the bridge closes it and its slot is free again

### Requirement: Alarm safety on a laptop parent

A laptop parent unit SHALL play a test tone and ask for confirmation before monitoring starts, SHALL hold a Screen Wake Lock, SHALL tell the user in plain copy to keep the laptop on power with the lid open, and SHALL run a reachability self-test before it says monitoring has started, adding a plain hint (power, app open, same Wi-Fi) when the baby device has not answered after about 20 s.

#### Scenario: Laptop as parent unit

- **WHEN** a user starts monitoring on a laptop in local mode
- **THEN** the app plays a test tone, asks the user to confirm hearing it, and starts only after the reachability self-test passed

### Requirement: Admission on LAN relays

Every LAN relay, the phone listener and the PC relay alike, SHALL use the relay admission challenge without any room id in LAN frames, SHALL close unauthenticated sockets within 5 seconds, and SHALL carry only sealed envelopes after admission; end-to-end security SHALL come from the pairing proof, the DTLS fingerprint binding and the envelope.

#### Scenario: Unpaired device connects to the listener

- **WHEN** a device without the pairing key opens a socket to the baby unit's listener
- **THEN** it is closed within 5 seconds without getting a role slot

#### Scenario: Passive observer on the Wi-Fi

- **WHEN** someone captures all LAN traffic of a pairing and monitoring session
- **THEN** they find no room id, PSK, SDP or ICE candidate

#### Scenario: Silent advertiser on a LAN address

- **WHEN** a `lan` mailbox connects to a host that sends no challenge
- **THEN** the client sends nothing at all: no `hello`, no `admit` and no room id

#### Scenario: Own relay over TLS keeps hello

- **WHEN** a typed own relay or a test server is reached over `wss://`
- **THEN** it is an `r:` mailbox and joins with `hello` and the room id, never through the LAN admission path

### Requirement: LAN address in the invite

The invite SHALL carry the LAN signaling address reported by the listener or the server as a LAN mailbox with an RFC 1918 or RFC 4193 address, next to the pairing's internet mailboxes, so the parent needs no manual input. The page SHALL never choose the address: the local binary reports one private address over its loopback API and the page passes it to the core unchanged.

#### Scenario: Pairing with a PC on the LAN

- **WHEN** a phone scans the invite shown by a PC in local mode
- **THEN** it connects to the PC's LAN signaling address without manual input

### Requirement: Recovery after a LAN address change

The baby unit SHALL send its current LAN address as the `l:` entry of the mailbox update over the verified DataChannel, after each verification and whenever the address changes while verified. While no mailbox works, the parent unit SHALL browse local discovery and try admission against each GuardedSleep listener it finds, at most four per minute, with the timing owned by the core; a listener that admits it and then proves itself as the paired peer's replaces the stored LAN entry.

#### Scenario: Address change while verified

- **WHEN** the baby unit gets a new LAN address while it is verified with the parent
- **THEN** it sends a mailbox update with the new `l:` entry over the DataChannel, and the parent stores it

#### Scenario: Router restart offline

- **WHEN** the router restarts without internet and the baby unit gets a new address
- **THEN** the parent unit finds the listener through discovery and monitoring recovers without re-pairing

#### Scenario: Unanswered resolve

- **WHEN** the system never answers the resolve of a discovered listener
- **THEN** it delays the others only for a bounded time, none is passed over for ever, and the parent unit still picks it up when it answers later or on a bounded number of further tries

### Requirement: A discovered listener is proven by the peer

The parent unit SHALL store a discovered listener's address only after the paired peer has sent an authenticated sealed message on it, because admission proves the client to the listener and never the listener to the client. A discovered listener that stays joined without such a message for about ten seconds SHALL be closed, and it SHALL NOT keep other candidates from being tried. The baby unit SHALL never open a socket to its own listener address.

#### Scenario: Rogue responder welcomes without checking the proof

- **WHEN** a rogue device on the Wi-Fi answers the parent's admission with a bare `welcome`
- **THEN** its address is not stored, it is closed after about ten seconds, and the parent still reaches the real listener

### Requirement: Discovery limits and residual exposure

The core SHALL try discovered listeners fairly: the pairing's stored port first, then the others in rotation, so a fake responder cannot use up the four slots and the per-minute budget. Discovery SHALL be documented as revealing to anyone on the same network the service type, port and host of a GuardedSleep unit and when it is active; nothing derived from the PSK SHALL be advertised. The local binary SHALL serve at most four candidate streams at once and answer a further one with 503.

#### Scenario: Too many candidate streams

- **WHEN** four candidate streams are open and a fifth is requested
- **THEN** the fifth is refused with 503, and it is served again once one of the four has gone

#### Scenario: Fake responder floods discovery

- **WHEN** a rogue device advertises many GuardedSleep services
- **THEN** the pairing's stored port is tried first and the remaining tries rotate across candidates, so the real listener is reached within a few minutes

#### Scenario: Nosy guest sees that a unit exists

- **WHEN** a guest browses NSD on the same network
- **THEN** they can tell that a GuardedSleep unit exists and when it is active, and learn nothing derived from the PSK

### Requirement: Honest offline copy

The app SHALL say plainly that a laptop without internet needs the local GuardedSleep app running, and SHALL never imply that an ordinary browser tab works offline.

#### Scenario: Recovery is impossible

- **WHEN** local discovery is blocked and the baby unit's address changed while offline, or the network isolates clients
- **THEN** the app says so plainly, suggests a DHCP reservation for the baby unit or pairing again, and says that client isolation makes a local connection impossible

#### Scenario: Laptop without internet

- **WHEN** a user opens the hosted web app on a laptop without internet
- **THEN** the app explains that offline use needs the local GuardedSleep app

### Requirement: LAN and internet together

When the devices share a network and the internet is also reachable, the LAN mailbox and the internet mailboxes SHALL be used at the same time. Losing the internet SHALL NOT interrupt a session that runs on the LAN.

#### Scenario: Router loses its internet uplink

- **WHEN** the home internet uplink fails while baby and parent unit monitor on the same Wi-Fi
- **THEN** monitoring continues over the LAN without an alarm, and the diagnostics view shows a direct LAN connection

#### Scenario: Browser parent offline in local PC mode

- **WHEN** a browser parent in local PC mode pairs with an Android baby unit without internet
- **THEN** the attempt verifies over the LAN even though the browser hides its host addresses behind mDNS names

### Requirement: The Android baby unit waits on its own listener

While its LAN listener is open, during monitoring and while it shows an invite, the Android baby unit SHALL be a member of its pairing's room on that listener unless a connection to that parent unit is verified. It SHALL leave with every other mailbox then, and join again when the connection is lost. Its membership SHALL end when the listener stops and move with the listener's address.

#### Scenario: Both units meet on the baby's listener

- **WHEN** no internet server can be reached and the parent unit knows the baby unit's LAN address
- **THEN** both units connect over the baby unit's listener

#### Scenario: Pairing by QR code without internet

- **WHEN** the Android baby unit shows an invite and no internet server can be reached
- **THEN** it waits in the invite's room on its own listener, and a parent unit that scans the code there completes the pairing

#### Scenario: Own listener moves to a new address

- **WHEN** the listener's address changes while the units are not connected
- **THEN** the baby unit waits at the new address and no longer at the old one

#### Scenario: Own listener stops

- **WHEN** the listener stops
- **THEN** the baby unit leaves its own room and does not join again until the listener is open

### Requirement: The baby unit joins its listener like any member

The Android baby unit SHALL join its listener inside the process, without a socket, and SHALL answer the same admission challenge as any other member. The listener's limits on connections SHALL count only connections from the network. The baby unit's own membership SHALL NOT count as proof that signaling or the recovery path works, because it is always reachable.

#### Scenario: Own listener hides no server outage

- **WHEN** the baby unit reaches only its own listener and no internet server
- **THEN** the cause it reports and its recovery path check are the same as without the listener

### Requirement: A baby unit without this path keeps off its own address

A baby unit whose platform does not offer the path inside the process (the PC in local mode, which waits on the same relay over loopback) SHALL NOT open its own listener address.

#### Scenario: PC baby unit keeps off its own address

- **WHEN** a PC in local mode reports its LAN address as the listener's
- **THEN** the core opens no mailbox at that address, its recovery path check does not ask it either, and with no other mailbox configured no check runs

### Requirement: The listener opens once the phone has an address

A baby unit without a private address when monitoring or an invite starts SHALL open the listener once the network has one. With monitoring it SHALL then admit every saved parent unit and a showing invite; an invite without monitoring admits only that invite. Once monitoring has stopped or the invite has ended, a change of the network SHALL open nothing.

#### Scenario: Address appears after the start

- **WHEN** monitoring starts while the phone has no private address, and the network brings one later
- **THEN** the listener opens, admits every saved parent unit and an invite that is showing, and the baby unit waits there
- **AND** for an invite shown without monitoring, it admits only that invite

#### Scenario: Address arrives after the network

- **WHEN** the network is reported before its private address, which follows without a new network
- **THEN** the listener opens when the address is there

#### Scenario: Address appears after the session ended

- **WHEN** monitoring has stopped or the invite has been cancelled, and the network brings a private address
- **THEN** no listener opens
