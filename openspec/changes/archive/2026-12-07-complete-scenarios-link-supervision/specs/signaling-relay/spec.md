## MODIFIED Requirements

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
