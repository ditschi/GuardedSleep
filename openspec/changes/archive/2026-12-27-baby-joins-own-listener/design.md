# Design

## Context

`may_open` in the core refuses the mailbox whose URL is the baby's own listener, and `on_lan_listener` closes it if it was open. The listener's relay (`LanListener`, sans-IO `LanRelay`) is fed from accepted sockets only. So the parent joins an empty room. The simulation did not show it because its LAN scenarios never sent `lan_listener` for the address both units use. The first-invite run gets no listener input at all.

## Goals / Non-Goals

**Goals:** both units meet on the listener, for monitoring and for the invite, for every pairing the baby unit serves.

**Non-Goals:** no change to discovery, admission, the wire protocol, the web client or PC-to-PC offline.

## Decisions

### D1: The baby joins inside the process

The Android signaling factory recognises the listener's own address and returns a transport that feeds the listener's relay directly.

- **Pros:** no socket, thread or cleartext hop; the caps on network connections stay as they are: the relay holds the network's eight plus one own seat per admission key, so the listener enforces the eight for sockets itself, and the key limit is every saved parent pairing (ten) plus one open invite; the existing rule "never open a socket to its own address" stays true.
- **Cons:** the relay session handles two kinds of connection.
- **Recommendation:** this one.

### D2: The core owns the mailbox, the platform opts in

`LanListener` gets `join: bool` (absent in JSON means false). With `join` the core keeps one mailbox of its own for the listener's address and opens it by the normal backoff. It is not part of the configured set, is not stored and is no candidate. The outage cause, the recovery path check and "update required" ignore it.

- **Pros:** one place decides when mailboxes open; the web client is unchanged.
- **Cons:** the binding surface changes.
- **Recommendation:** this one.

### Discarded alternatives

- **A real WebSocket to the own address.** Pros: no new transport. Cons: with several saved pairings it hits the listener's caps (4 per source, 8 in all) and could crowd out the real parent; needs an exemption there and reverses a rule. Rejected.
- **The core infers the opt-in from a loopback mailbox in the set.** Pros: no new field. Cons: a hidden rule that breaks when a platform changes its set. Rejected.
- **The baby lists its own address among its configured mailboxes.** Pros: small. Cons: the address changes at run time and would be stored. Rejected.

## Risks / Trade-offs

- [A core that never leaves its own mailbox looks healthy] → status and recovery check ignore it; a scenario pins this.
- [An address change races with an open] → the transport matches the address last given to the core; a mismatch reports "closed" and never falls through to a socket.
- [Security] → the relay stays untrusted: admission, pairing proof and DTLS binding are unchanged, no key leaves the core or the listener, and the listener still binds only while a session is active.

## Testing seams

- Core and simulation: a scenario with the real relay where the baby reports the shared address as its listener.
- Android: `LanListener` on a loopback port with the baby inside the process and a real client as the parent; `LanControllerTest` for the inputs.
- Hardware: two phones on a Wi-Fi without internet, before the archive.
