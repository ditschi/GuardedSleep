# Example map

Owner decisions on 2026-12-13 (chat): see `proposal.md`, "Why", points 1 to 6. Everything else below, including every number, is the planner's proposal. Revised after the Critical and Security reviews (answers in `design.md`, "Review responses").

**Every example below is `proposed`: pending owner confirmation.** Nothing is confirmed yet, and the delta specs are drafts written from these proposals. The open questions are open on purpose; `just spec-check` fails until the owner has answered them.

Terms (to add to `openspec/glossary/audio-monitoring.md` once confirmed):

- **remote gate change:** a parent's request to set the baby unit's threshold, hold time or both.
- **applied:** the baby's `DeviceStatus` shows every requested value, compared as the numbers travelled.
- **risky value:** a threshold above −25 dBFS or a hold above 10 s; it gets a warning, never a block.

Values: threshold is linear level 0.0015 to 1.0 (about −56.5 to 0 dBFS; the baby slider offers −55 to −15 dBFS and the parent control uses the same range); hold is 1 000 to 15 000 ms. These are the existing core ranges of `on_set_noise_gate`.

## Rule: A parent on a verified, pinned link can set the baby unit's threshold, hold time or both, and the baby unit applies it through the same gate input as a local change.

### Examples

- proposed: Baby −40 dBFS and 5 s. The parent sets −30 dBFS and 10 s. The baby applies both and its status shows 0.0316 and 10 000 ms in the same tick.
- proposed: The parent makes the baby more sensitive, −40 to −50 dBFS: applied the same way.
- proposed: The parent sets −15 dBFS, the least sensitive slider end: applied (owner: no extra limit) with a warning.
- proposed: The parent sends only the threshold while the other parent just set the hold to 10 s: the hold stays 10 s (optional fields).
- proposed: A message with neither field is dropped.
- proposed: A web parent changes an Android baby and a web baby; the web baby applies it to its running gate.
- proposed: A web parent paired in its pin window gets the same control (a web parent holds a pin in memory, see `design.md` D2); one that is not pinned sees a disabled button with a reason.

### Questions

- [ ] Do you accept that the message carries optional fields (absent means unchanged, at least one present)? Proposed: yes, it avoids a lost update between two parents and lets the audio tail join later.

### Seam

Rust unit tests and the host simulation (`gs-scenario`); Kotlin acceptance DSL over `TestPhones`; Vitest for the web.

## Rule: The baby unit accepts the change only on a live, verified, pinned parent link, over the DataChannel, never through a mailbox.

### Examples

- proposed (attack): A link whose attempt is verified but whose parent secret is not pinned sends the message: ignored, no status.
- proposed (attack): A link whose proof was not passed on this attempt: ignored.
- proposed (attack): The message arrives sealed in a signaling envelope, also from a PSK holder without a pin: the decoder rejects its type structurally in core, `ffi` and `wasm`.
- proposed (attack): The baby forgot the parent while its channel is open: ignored.
- proposed (attack): A message from a superseded attempt: dropped.
- proposed (attack): In a hub, one trusted and one untrusted link; the untrusted one is ignored.
- proposed (attack): Extra fields for quiet mode, talk-back volume or a permission: only threshold and hold are used, everything else is unchanged, talk budget, lease and chime included.
- proposed: After a drop and a new pin-proven attempt the next message is accepted.

### Questions

- [ ] May every trusted parent change it, also one without the manager permission (`parent-manager`)? Proposed: yes, as owner decision 3 says.

### Seam

Rust unit tests and the simulation (pinned and unpinned parents, an envelope carrying the message); binding tests through `ffi` and `wasm`.

## Rule: A value outside the local range, or one that is not a finite number, changes nothing.

### Examples

- proposed: Threshold 0.0015 and 1.0 accepted; 0.0014 and 1.0001 rejected.
- proposed: Hold 1 000 and 15 000 ms accepted; 999 and 15 001 rejected.
- proposed: A valid threshold with hold 20 000 ms: the whole message is rejected.
- proposed: NaN, infinity, a string, null: the message does not parse, silently dropped, the link stays up.
- proposed: A subnormal number, −0.0 or 1e400: rejected through the parse path.
- proposed: An oversized frame is dropped before parsing.
- proposed: A parent slider at −55 dBFS converts to a threshold not below 0.0015 (failure guard for the existing "every threshold the slider can set" rule).

### Seam

Rust unit tests with golden and negative vectors through core, `ffi` and `wasm`.

## Rule: Rate limit: 1 000 ms on the parent, 750 ms per link on the baby.

### Examples

- proposed: The baby applies messages at t0 and t0 + 750 ms, not at t0 + 749 ms; a dropped message starts no timer.
- proposed: Two sends 1 000 ms apart arrive 800 ms apart (jitter): the baby applies the second.
- proposed: The parent core refuses a request 500 ms after the last: nothing is sent, it shows "too soon", the first stays pending.
- proposed: Each parent link has its own limit; both apply, the later in tick order wins.

### Questions

- [ ] Are 1 000 ms (parent) and 750 ms (baby) right? Proposed: yes, the margin absorbs jitter.

### Seam

Rust unit tests with a fake clock.

## Rule: The parent shows pending, applied or failed; the baby answers every accepted request with its status, also a no-op.

### Examples

- proposed: The matching status arrives after 300 ms: "Sensitivity set".
- proposed: The parent sends the values the baby already has: the baby answers with its status and the parent shows "Sensitivity set" (no-op flush).
- proposed: No matching status within 11 000 ms: "Could not change the sensitivity. Try again." with the baby's last values, no resend.
- proposed: The link drops 2 s after the request: connection alerts as usual, failed after 11 s, no resend after recovery.
- proposed: The status was lost but the next one matches: applied.
- proposed: A newer request replaces a pending one.
- proposed: An older baby whose status has no hold: the request with a hold shows failed, no retry loop.
- proposed: A slider value round trips exactly (same JSON number both ways).

### Seam

Rust unit tests and sim scenarios (link drop, lost status).

## Rule: With two parents, the writing link's values win and every parent sees the result.

### Examples

- proposed: A sets −35 dBFS, B −25 dBFS in the same tick, A first: the gate ends at −25 and both get one status.
- proposed: The second link of a hub writes while the first is active: the shared gate takes the second link's values (the red test of the first core slice).
- proposed: A local change and a parent change in one tick: the later in tick order wins.
- proposed: The other parent sees a counter move it did not cause: banner without sound, plus a notification only for a risky result.
- proposed: The parent that caused the change sees "Sensitivity set" and no banner.
- proposed: B overwrites A before A's confirmation: A shows the banner and B's values.
- proposed: A parent joining while the values are risky shows the risky chip, no banner.
- proposed: An older parent app ignores the new status fields.

### Questions

- [ ] Banner text and one ordinary notification only on a risky result: right amount of noise? Proposed: yes.

### Seam

Hub sim scenario with a fixed tick order; Kotlin DSL and Vitest for the banner.

## Rule: Undo is a plain re-request whose precondition the core checks.

### Examples

- proposed: Change −40/5 s to −30/10 s, "Undo" sends −40/5 s and then disappears.
- proposed: Parent B changed afterwards: A's "Undo" disappears.
- proposed: Changing A to B to C: Undo returns to B.
- proposed: Ten minutes after the change: Undo is gone.
- proposed: Leaving the screen or a link drop ends it; nothing is stored.

### Questions

- [ ] Is 10 minutes the right Undo window? Proposed: yes.

### Seam

Rust unit tests for the precondition; thin Kotlin and Vitest tests for display.

## Rule: The baby shows and keeps the remote change until someone touches its controls.

### Examples

- proposed: After −40/5 s to −30/10 s the baby shows "Changed from the parent device: −40 dBFS, 5 s → −30 dBFS, 10 s".
- proposed: An Android restart keeps the values and the line.
- proposed: Touching the slider ends the line and the source becomes local.
- proposed: A local change shows no such line.
- proposed: The app dies between apply and store write: the next start reads the stored values, the next change writes again.
- proposed: A web baby stores nothing, also not in the remembered browser record.
- proposed: A hold value without a choice shows the nearest choice and keeps the exact value.

### Seam

Kotlin DSL over `TestPhones`; Vitest and the web storage tests.

## Rule: Risky values warn, never block.

### Examples

- proposed: A hold above 10 s shows "Alerts will come late"; apply stays enabled.
- proposed: A threshold above −25 dBFS shows "The baby device may not hear quiet crying".
- proposed: −55 dBFS shows no warning.
- proposed: Night mode does not change the chip's safety colours.
- proposed: While the baby's values are risky, every connected parent and the baby show the chip.

### Questions

- [ ] Are −25 dBFS and 10 s the right warning lines? Proposed: yes, constants in the core.

### Seam

Rust unit tests at the boundaries; Compose and Svelte screenshots with safety colours.

## Rule: A remote change is not an alert, and talk-back is untouched.

### Examples

- proposed (failure guard): Lowering the threshold in a quiet room fires no alert.
- proposed: Raising it during an active alert acknowledges nothing and adds no alert.
- proposed: A longer hold while the gate is loud leaves it loud until its normal release and does not clear the counted history.
- proposed: A change during Listen keeps the audio flowing; during a talk the pause is unchanged.
- proposed: A property test compares gate changes and noise messages for a local and a remote change with the same values.

### Seam

Rust property test and sim scenarios.
