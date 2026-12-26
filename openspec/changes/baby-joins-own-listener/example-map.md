# Example map

The owner decided on 2026-12-26 that the LAN fault is to be fixed. The examples below are the agent's proposal; **the owner has not confirmed them yet** and does so before the merge.

## Rule: The Android baby unit can be reached over its own listener whenever the listener is open.

### Examples

- proposed: The router has no internet; the baby device monitors at 192.168.1.20 and the parent device knows that address. Both are connected within 30 s and the parent hears the child.
- proposed: The baby device shows an invite on a Wi-Fi without internet; the parent device scans it and the pairing succeeds.
- proposed: The baby device gets the new address 192.168.1.77 while no internet is available; the parent finds it and both are connected again without pairing again.
- proposed (failure): Monitoring stops; the baby device leaves its own listener and nothing stays open.
- proposed (failure): Neither the internet server nor the parent device can be reached; the baby device still reports the unreachable server, not a healthy path, although it reaches its own listener.
- proposed: A laptop as baby unit behaves as before and opens no connection to its own LAN address.

### Questions

- [x] A socket to the own address or a connection inside the process? Decided by the agent: inside the process (design D1).

### Seam

Simulation scenario on the core and the real relay; JVM test over `LanListener` with a real client socket as the parent.
