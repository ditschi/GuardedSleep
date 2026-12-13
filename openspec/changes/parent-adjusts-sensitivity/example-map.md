# Example map

Owner decisions on 2026-12-13 (chat): see `proposal.md`, "Why", points 1 to 6. Everything else below, including every number, is the planner's proposal.

**Every example below is `proposed`: pending owner confirmation.** Nothing is confirmed yet, and the delta specs are drafts written from these proposals. The open questions are open on purpose; `just spec-check` fails until the owner has answered them.

Terms (to add to `openspec/glossary/audio-monitoring.md` once confirmed):

- **remote gate change:** a parent's request to set the baby unit's threshold and hold time.
- **applied:** the baby's `DeviceStatus` shows the requested threshold and hold.
- **risky value:** a value that can make the baby unit miss quiet crying or alert late; it gets a warning, never a block.

Values: threshold is linear level 0.0015 to 1.0 (about −56.5 to 0 dBFS; the baby slider offers −55 to −15 dBFS); hold is 1 000 to 15 000 ms. These are the existing core ranges of `on_set_noise_gate`.

## Rule: A parent on a verified, pinned link can set the baby unit's threshold and hold time, and the baby unit applies it through the same gate input as a local change.

### Examples

- proposed: Baby threshold −40 dBFS (0.010), hold 5 s. The parent sets −30 dBFS (0.0316) and hold 10 s. The baby applies both from the next sample, sends `DeviceStatus` with threshold 0.0316 and hold 10 000 ms in the same tick, and the parent shows "Sensitivity set" with the new values.
- proposed: The parent makes the baby more sensitive, −40 to −50 dBFS: applied the same way.
- proposed: The parent makes the baby much less sensitive, −40 to −15 dBFS (the least sensitive slider end): applied (owner: no extra limit), the parent shows a warning (rule "Risky values") and the baby shows its notice.
- proposed: A change on the web parent reaches an Android baby and the other way round with the same values.
- proposed (failure guard): The parent changes only the threshold: the hold the parent sends is the hold the baby already has, and the baby's hold stays 5 s.

### Questions

- [ ] Does the message always carry both values (the other one copied from the last status), or may a field be absent? Proposed: both are always present, so the baby never mixes an old request with a new status; optional fields (the tail) come later.

### Seam

Rust unit tests and the host simulation (`gs-scenario`) for the core and the status; Kotlin acceptance DSL over `TestPhones` for Android; Vitest for the web.

## Rule: The baby unit accepts the change only on a verified, pinned parent link, over the DataChannel, never through a mailbox.

### Examples

- proposed (attack): A parent link whose attempt is verified but whose parent secret is not yet pinned sends the message: the baby ignores it, the gate stays as it was and no status is sent for it.
- proposed (attack): A link whose proof was not passed on this attempt sends the message: ignored.
- proposed (attack): The message arrives sealed in a signaling envelope through a mailbox: dropped; mailboxes never carry it.
- proposed (attack): A talk-back setting (volume, on/off) cannot be reached by any parent message: the new message carries only the gate fields, and the baby's talk-back settings stay as the baby set them.
- proposed: After the link drops and a new attempt is verified and pin-proven, the next message is accepted again.

### Questions

- [ ] May every trusted parent change it, also one without the manager permission (`parent-manager`)? Owner decision 3 says both connected parents; proposed: yes, no manager permission needed, as the owner words it.

### Seam

Rust unit tests and the simulation (sim scenario with an unpinned and a pinned parent); a test that a mailbox envelope carrying the message is dropped.

## Rule: A value outside the local range is rejected by the baby unit and changes nothing.

### Examples

- proposed: Threshold 0.0014 (below 0.0015): rejected, the gate stays, the parent shows the change as failed after the 11 s window.
- proposed: Threshold 1.0 and 0.0015 are accepted (boundaries); 1.0001 is rejected.
- proposed: Hold 999 ms rejected, 1 000 ms and 15 000 ms accepted, 15 001 ms rejected.
- proposed: Threshold NaN or an infinite value, or a hold that is not a number: the message does not parse; dropped; the link stays up.
- proposed: Threshold valid, hold 20 000 ms: the whole message is rejected; the threshold is not applied alone.
- proposed: The parent UI offers only values in range, so a rejection happens only with a modified client.

### Questions

- [ ] Does the baby answer a rejected request with an explicit refusal? Proposed: no, it only drops it (like other invalid messages), and the parent's failed state comes from the missing status.

### Seam

Rust unit tests with golden and negative vectors through the core, `ffi` and `wasm` bindings; proptest: for any message the baby gate equals the local `SetNoiseGate` result for the same values.

## Rule: The baby unit takes at most one remote change per second per parent link, and the parent core applies the same limit.

### Examples

- proposed: The parent sends at t0, t0 + 999 ms and t0 + 1 000 ms: the baby applies the first and the third and drops the second without moving its timer.
- proposed: The parent core refuses a second input 500 ms after the first and shows "too soon" without sending; the pending state of the first stays.
- proposed: Parent A sends at t0 and parent B at t0 + 100 ms: the limit is per link, so both apply and the last in tick order wins.
- proposed (failure guard): A rejected or dropped request does not start the baby's timer.

### Questions

- [ ] Is 1 s the right limit? `QuietRequest` uses 10 s because it only ever makes the baby quieter; tuning a slider needs faster steps. Proposed: 1 s, and the parent sends once on release, not while dragging.

### Seam

Rust unit tests (boundaries 999 and 1 000 ms) and the simulation.

## Rule: The parent shows a change as pending until the baby's status confirms it, and as failed after the core's 11 second window.

### Examples

- proposed: The parent sends at t0; the baby's status with the new values arrives at t0 + 300 ms: the parent shows "Sensitivity set" and no pending state is left.
- proposed: No matching status by t0 + 11 000 ms: the parent shows "Could not change the sensitivity. Try again." and the values the baby last reported; the request is not resent.
- proposed (link drop): The link drops 2 s after the request. The parent shows the connection alert chain as today and, after 11 s, the failed state; after recovery the status shows the baby's real values. A request is never queued or resent, so a stale change cannot apply minutes later.
- proposed: The baby applied the request but the status was lost on the way: the next status (at most one heartbeat later) matches and the parent shows it as applied, even though the failed state showed in between.
- proposed: Two pending requests do not exist: a new request replaces the pending one on the parent.

### Questions

- [ ] Is "applied = the status equals the request" enough, or must the baby echo a request id? Proposed: equality, no id (two parents may set identical values, which is harmless).

### Seam

Rust unit tests and the simulation with a link drop (parent core pending window, like `QuietRequest`); Kotlin DSL and Vitest for what the models show.

## Rule: Both connected parents may change it; the last write wins and every parent sees the baby's values through `DeviceStatus`.

### Examples

- proposed: Mom sets −35 dBFS and Dad sets −25 dBFS in the same baby tick (Mom first in tick order): the baby ends at −25 dBFS and sends one status to both; Mom's screen shows −25 dBFS and "Changed on another parent device", Dad's shows "Sensitivity set".
- proposed: The hub's shared gate takes the value once; a hub with two parents does not run two gates and the noise gate of both links agrees at the next sample.
- proposed: Mom changes while Dad's screen is open: Dad's sound strip shows the new threshold line within one status (about one heartbeat, 5 s at most) without Dad doing anything.
- proposed: A local change on the baby at the same time as a remote one: the later in tick order wins, both parents see it in the status.
- proposed (web baby): A web baby has one parent; the same message works; nothing about two parents applies.

### Questions

- [ ] Does the other parent get a notice (a short line) or only the changed meter line? Proposed: only the new values in the status plus one line "Changed on another parent device" on the screen where a pending request was replaced; no notification, no sound.

### Seam

Rust hub unit tests and the simulation with two parents (tick order is deterministic); Kotlin DSL for the lines.

## Rule: The parent offers a one-step undo, only while the baby still shows the values this parent set.

### Examples

- proposed: Mom changes −40 dBFS / 5 s to −30 dBFS / 10 s. "Undo" is shown for the change; tapping it sends −40 dBFS / 5 s; the baby applies; Undo disappears.
- proposed: Mom changes, then Dad changes to −25 dBFS. Mom's status no longer equals what Mom set, so Mom's Undo disappears; Mom never overwrites Dad's later change by an undo.
- proposed: Mom changes twice in a row (A to B to C): Undo returns to B only, not to A (one step).
- proposed: The Undo does not survive leaving the monitoring screen or a link drop; it is not stored.
- proposed: Undo is a normal request: it is rate limited, pending, and can fail.

### Questions

- [ ] How long does Undo stay? Proposed: until the next status that differs from the set values, the end of the screen or 10 minutes, whichever comes first.

### Seam

Kotlin acceptance DSL (Android) and Vitest (web); the previous values live in the platform's parent model, the decision to send is a normal core input.

## Rule: The baby screen shows one line for a remote change, and a remote change persists like a local one.

### Examples

- proposed: After the parent sets −30 dBFS / 10 s over −40 dBFS / 5 s, the baby kiosk shows "Changed from the parent device: −40 dBFS, 5 s → −30 dBFS, 10 s"; its slider and hold choice show the new values.
- proposed: The line stays until the next change or the end of monitoring; no sound, no blocking dialog.
- proposed: After the baby app restarts, the Android baby starts with −30 dBFS / 10 s (stored like a local change) and the line is gone.
- proposed: A change made on the baby itself shows no "from the parent" line.
- proposed (web baby): The web baby shows the same line, applies the values to its running gate and, as with local settings, keeps nothing after the page closes (memory-only).
- proposed: A hold value not on the baby's choice list (for example 4 s) shows as the nearest choice and keeps the exact value.

### Questions

- [ ] A hold the baby's UI has no choice for: offer the same choices (1/2/3/5/10/15 s after `noise-hold-and-audio-tail`) on the parent so no such value exists? Proposed: yes; the parent offers exactly the baby's choices, and the core still accepts any value in range.
- [ ] Does the line name the parent (as the quiet-mode line does)? Proposed: no, "the parent device".

### Seam

Kotlin DSL over `TestPhones` for line and persistence (restart); Vitest for the web baby.

## Rule: Risky values get a warning in safety colours and are never prohibited.

### Examples

- proposed: Threshold less sensitive than −25 dBFS (the proposed risk line): the parent shows "The baby device may not hear quiet crying" in a safety chip with `SafetyColors` (Android) and `--safety-*` (web); Apply stays enabled.
- proposed: Hold longer than 10 s: "Alerts will come late"; the same chip.
- proposed: Values at −55 dBFS (the most sensitive end) show no warning.
- proposed: The warning does not stop the change: the owner's decision that no extra limit applies.
- proposed: The warning colours do not change with night mode or the colour scheme.

### Questions

- [ ] Where are the risk lines? Proposed: threshold above −25 dBFS and hold above 10 s, constants in the core (`RISKY_*`), exposed through the bindings so both clients show the same warning (safety logic once in the core).

### Seam

Rust unit test for the classification; Kotlin DSL and Vitest for the chip and its colours.

## Rule: A remote change fires no alert and does not end or start one by itself.

### Examples

- proposed: The room is quiet; the parent lowers the threshold from −40 to −55 dBFS: no alert fires from the change alone.
- proposed (active alert): A noisy stretch is running with an alert on the parent; the parent raises the threshold above the current level: the change applies from the next sample, the gate turns quiet by its normal release (2 s) and the alert follows its normal lifecycle (the parent acknowledges, or the event ends by the 2-minute quiet rule); the change itself acknowledges nothing and no extra alert fires.
- proposed (active alert): The hold changes from 5 s to 15 s during a loud gate: the gate stays loud until its normal release; the counted history is not cleared by the change.
- proposed: A change during a Listen: audio keeps flowing; Listen is not affected.
- proposed: A change during talk-back: the noise gate pause of talk-back is unchanged; the new values apply when it resumes.

### Questions

- [ ] During an active alert, is the control available? Proposed: yes; the owner decided no extra limit, and a parent in the middle of an alert may want to calm a noisy room.

### Seam

Rust unit tests and the simulation (gate changes and `noise_alert` messages with a remote change equal those with the same local change); property: the same for any sample sequence.
