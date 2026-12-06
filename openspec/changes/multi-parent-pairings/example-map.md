# Example map

Re-based on `main` (owner 2026-12-06). Confirmed examples come from the owner decisions of 2026-11-11 and 2026-11-12 and the 2026-12-06 scope reduction. Items marked "needs owner confirmation" are new.

## Rule: One baby unit pairs with each parent device through its own pairing

### Examples

- confirmed: A baby unit with parent A's pairing shows a new invite for parent B; A keeps its PSK, room and pin; the relay still refuses a second parent in A's room with `PARENT_CAP`.
- confirmed: Forgetting B's pairing on the baby unit stops monitoring as today and deletes only that pairing; A's pairing stays saved (live forget comes with `baby-hub-five-parents`).
- confirmed: A pin mismatch on B's pairing reports `needs_pair_again` on the baby, not an outage, and B is not counted as connected.
- proposed: A third parent invite is refused before monitoring; the hub constructor never fails the start (needs owner confirmation; five-parents raises the cap to 5).

### Questions

- [x] Who owns the saved count, names and the add and forget UI? `manage-saved-connections` and `baby-hub-five-parents` (owner 2026-12-06).

### Seam

Core unit tests and the host simulation (`guardedsleep-sim`).

## Rule: The baby hub runs at most 2 connected parent links and owns every rule between them

### Examples

- confirmed: Parent A trusted at 30 s, B never connects: B's link is released at 2 min 30 s after the start.
- confirmed: Nobody trusted within 2 min: both links keep waiting until a parent is trusted.
- confirmed: B and A connected, B's phone offline for 6 min: B released after 5 min, A stays, B escalates on its own phone.
- confirmed: B back after 3 min: both connected again.
- confirmed: A is the only parent and drops: the baby keeps retrying A and B's link reopens.
- confirmed: Release sends no stop notice; a deliberate stop of B while A is trusted releases B at once.
- confirmed: After process death a parent trusted before starts in grace; A back within 20 s and B in backoff: B keeps its 5 minutes.
- confirmed: `reopen_join` opens released links for 2 min, only while no rejoin window is open, nothing without a released link.
- proposed: A drops, B drops 2 min later: nobody is released at A's 5-minute mark (needs owner confirmation).
- proposed: B was released, the baby restarts: B's probe is due at once; a never-trusted link stays closed (needs owner confirmation).
- proposed: A link never trusted this session stays closed until a rejoin (needs owner confirmation; `baby-hub-five-parents` rule).

### Questions

- [x] Which cap? At most 2 connected parent links; no saved number here (owner 2026-12-06).
- [x] Which TURN cap? None stated; `baby-hub-five-parents` derives 16.

### Seam

Core unit tests and the host simulation (join window, grace, rejoin, resume).

## Rule: Both parents hear the same noise events, with one microphone and one track per link

### Examples

- confirmed: Both receive a noise alert with the same event id; B rejoining gets missed events in its list, without ringing (proposed detail, needs owner confirmation).
- proposed: An ack created before a baby restart is ignored (needs owner confirmation).
- confirmed: A listens in a quiet room: audio only on A's link; an unverified attempt on B gets no audio.
- confirmed: A's test alert during noise: B's link sends no audio until the probe tone ended (300 ms tail), but B still gets the `noise_alert` message.
- confirmed: A new attempt starts with its track off.

### Questions

- [x] One engine per link? Rejected; one `AudioSource`, one track per `PeerConnection`.

### Seam

Core unit tests, the host simulation and the Kotlin media engine tests.

## Rule: One parent's reaction can stop the other parent's ringing, never its alarms

### Examples

- confirmed: A acknowledges, B's tone and vibration stop (screen alert and escalation continue, tone returns at the next step) and B shows "Acknowledged on the other parent device"; noise continuing past B's escalation alerts B again.
- confirmed: A stale event id is ignored; Pause is not shared; a connection alarm on B stays when A acknowledges.
- proposed: Listen is the acknowledging action (needs owner confirmation; main has no stop-sound action).

### Questions

- [x] Which action? Open in design.md "Open questions", proposal above.

### Seam

Core unit tests and the host simulation (two parents).

## Rule: Each parent sees whether the other is connected, and the baby unit counts parents

### Examples

- confirmed: The other parent leaves: the line says not connected and the bar stays green; own link down hides the line.
- confirmed: Touch-wake with one of two connected says "1 of 2 parent devices connected".
- confirmed: The web client shows the line and the shared acknowledgment as parent.

### Questions

- [x] Web baby unit with two parents? Out of scope (stays one pairing).

### Seam

Compose and Svelte screen tests on contract models, Playwright for the web parent.

## Rule: The three-device journey works end to end

### Examples

- confirmed: One baby, two parents on the emulator gate: both connect, one acknowledges, the other leaves and returns, canary scan passes with two PSKs.

### Questions

- [x] LAN admission? One key per held pairing, carried by `add-offline-lan`.

### Seam

Emulator gate (Maestro) with the log-canary scan.
