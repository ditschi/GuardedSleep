# Proposal

## Why

Two Android phones on one Wi-Fi without internet never connect. The baby device runs a LAN signaling listener and the parent device joins it, but the baby device is not a member of its own room there. The core refuses the listener's own address because "a socket to it would only reach itself". That premise is wrong: the socket reaches the relay, where the parent waits. Found on hardware on 2026-12-26 and reproduced in the simulation.

## What Changes

- The Android baby unit joins the relay of its own listener, in the process and without a socket, so both units meet in the room.
- It does so while it monitors and while it shows an invite, so pairing by QR code works without internet too.
- The listener input of the core gets a flag that says whether the platform offers this path. The PC baby unit leaves it off: it already waits on the same relay over loopback.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `offline-lan`: new requirement, the Android baby unit waits for its parents on its own listener.

## Impact

- Core `link` (mailbox set, listener input), both binding façades and their API snapshots.
- Android `platform`: `lan/`, `link/LanSession`, `link/PairingFlow`, signaling factory.
- No change to the wire protocol, admission, pairing proof, envelopes, dependencies or permissions.
