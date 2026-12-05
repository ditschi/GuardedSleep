# Example map

<!-- Draft of 2026-12-05. Confirmed by the owner: the tile shows the status and starts Pause.
All examples confirmed by the owner on 2026-12-05 ("the tile is fine"). -->

## Rule: The tile shows the parent's connection state and a running pause.

### Examples

- confirmed: parent monitoring, link up → tile active, subtitle "Connected".
- confirmed: link at level 1 → subtitle "Connecting"; level 2 or higher → "No connection" (the plain words of `connection-status`).
- confirmed: pause until 21:40 → subtitle "Paused until 21:40".
- confirmed: no parent session (only baby role or app idle) → tile unavailable, subtitle "Not monitoring".

### Seam

Kotlin JVM test of the tile's state mapping from contract models.

## Rule: A tap starts the same 10-minute Pause as the alert screen.

### Examples

- confirmed: tap at 21:30 while monitoring → Pause until 21:40 with Undo (8 s, 30 s with a screen reader); quiet end, breakthrough and link-loss rules apply unchanged.
- confirmed: tap during a pause → the app opens at the pause banner (change or end there).
- confirmed (failure): tap on the lock screen → Android asks to unlock; no pause starts before unlock.
- confirmed (failure): tap with no parent session → nothing starts; the app opens at Home.

### Questions

- [x] Unlock before a pause from the lock screen: yes, unlock required (owner, 2026-12-05).

### Seam

Kotlin DSL over `TestPhones` (tile tap sends the Pause input; pause rules are covered by `rework-noise-alerting`).
