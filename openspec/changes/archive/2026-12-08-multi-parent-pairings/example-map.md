# Example map

Re-based on `main` (owner 2026-12-06). Confirmed examples come from the owner decisions of 2026-11-11 and 2026-11-12 and the 2026-12-06 scope reduction.

## Rule: One baby unit pairs with each parent device through its own pairing

### Examples

- confirmed: A baby unit with parent A's pairing shows a new invite for parent B; A keeps its PSK, room and pin; the relay still refuses a second parent in A's room with `PARENT_CAP`.
- confirmed: Forgetting B's pairing on the baby unit stops monitoring as today and deletes only that pairing; A's pairing stays saved (live forget comes with `baby-hub-five-parents`).
- confirmed: A pin mismatch on B's pairing reports `needs_pair_again` on the baby, not an outage, and B is not counted as connected.
- confirmed (owner 2026-12-06): A third parent invite is refused before monitoring; the hub constructor never fails the start (five-parents raises the cap to 5).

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
- confirmed (owner 2026-12-06): A drops, B drops 2 min later: with no parent connected both places are free at once; nobody is released at A's 5-minute mark, every saved link is tried, and whichever parent connects first is served ("the main thing is a new connection").
- confirmed (owner 2026-12-06): B was released after being trusted, the baby restarts: B's probe is due at once.
- confirmed by owner 2026-12-06: Only links with `trusted_in_session` are probed after release; a never-trusted link stays closed until a rejoin (`baby-hub-five-parents` rule, reverses the 2026-11-11 I1 rule).
- confirmed by owner 2026-12-06: Rejoin control as in `baby-hub-five-parents`: "Let another parent device join" on the baby unit after kiosk unlock, or in a trusted parent's menu; not built here.

### Questions

- [x] Which cap? At most 2 connected parent links; no saved number here (owner 2026-12-06).
- [x] Which TURN cap? None stated; `baby-hub-five-parents` derives 16.

### Seam

Core unit tests and the host simulation (join window, grace, rejoin, resume).

## Rule: Both parents hear the same noise events, with one microphone and one track per link

### Examples

- confirmed: Both receive a noise alert with the same event id; B rejoining gets missed events in its list, without ringing (owner 2026-12-06).
- confirmed: A listens in a quiet room: audio only on A's link; an unverified attempt on B gets no audio.
- confirmed: A's test alert during noise: B's link sends no audio until the probe tone ended (300 ms tail), but B still gets the `noise_alert` message.
- confirmed: A new attempt starts with its track off.

### Questions

- [x] One engine per link? Rejected; one `AudioSource`, one track per `PeerConnection`.

### Seam

Core unit tests, the host simulation and the Kotlin media engine tests.

## Rule: A parent who goes to the baby can silence the other phone's ringing, never its alarms

### Examples

- confirmed by owner 2026-12-06: Both parents ring and A taps "I'm going to the baby" (alert screen or notification, also from the lock screen): A's alarm stops and B's tone and vibration stop; B shows "<pairing name or 'The other parent device'> is going to the baby · hh:mm" and Listen stays one tap away.
- confirmed by owner 2026-12-06: The claim is 3 minutes old and the noise still runs: B alerts again as its next escalation step. A new noise event after the claim alerts normally.
- confirmed by owner 2026-12-06: A claimed and A's link drops: the claim lapses at once and B's alert resumes.
- confirmed by owner 2026-12-06: Only one parent device is connected: no claim button on the alert screen or notification.
- confirmed by owner 2026-12-06: A pauses noise alerts: B keeps alerting (Pause is private); Listen is never a claim.
- confirmed by owner 2026-12-06: B's link is down and A claims: B's connection alarm keeps escalating.
- confirmed by owner 2026-12-06: The claim does not reach the other phone: A sees "not delivered" (otherwise "delivered"). Nothing is shown on the baby unit.
- confirmed (owner 2026-12-06, follows from "the claim lapses with the link"): A stale event id is ignored; a claim made before a baby restart never matches.

### Questions

- [x] Which action acknowledges? An explicit claim, not Listen (owner 2026-12-06).

### Seam

Core unit tests and the host simulation (two parents); contract and screen tests for the button, notification action and delivered line.
