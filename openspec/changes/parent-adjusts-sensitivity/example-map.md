# Example map

Owner decisions on 2026-12-13 (chat): see `proposal.md`, "Why", points 1 to 6 and the "way A" decision (per-parent alert settings, six accepted recommendations). Everything else below, including every number, is the planner's proposal. Revised for way A.

**Every example below is `proposed`: pending owner confirmation.** The delta specs are drafts written from these proposals. The open questions are open on purpose; `just spec-check` fails until the owner has answered them.

Terms (to add to `openspec/glossary/audio-monitoring.md` once confirmed):

- **own gate:** the threshold, hold (and later tail) of one parent link on the baby.
- **remote gate change:** a parent's request to set its own gate's threshold, hold or both.
- **applied:** that link's `DeviceStatus` shows every requested value, compared as sent.
- **risky value:** a threshold above −25 dBFS or a hold above 10 s; it warns, never blocks.
- **default:** the baby's own setting, used by parents without their own values and by newly paired parents.

Values: threshold is linear level 0.0015 to 1.0 (the baby slider and the parent control offer −55 to −15 dBFS); hold is 1 000 to 15 000 ms (the existing core ranges).

## Rule: Each parent link has its own gate, and a parent gets alerts and audio only from its own gate.

### Examples

- proposed: A sound above A's −45 dBFS and below B's −30 dBFS: A gets alert and audio, B neither.
- proposed: A sound above both: each alert comes when its own gate opens, audio runs for its own hold and tail.
- proposed: A has hold 3 s, B 10 s, a steady sound starts: A's alert comes 3 s in, B's 10 s in (the hold is the time to open, not the audio length).
- proposed: Each parent's audio ends at its own last loud sample plus the longer of 2 s and its own tail; on a fading sound the higher gate ends first; tail and the 3 minute cap are per parent.
- proposed: A newly paired parent starts with the baby default.
- proposed: A web baby has one parent link with its own values (same behaviour).
- proposed: One microphone sample, two decisions; audio flows only to the link whose gate is loud.

### Questions

- [ ] A calm parent is not alerted by quiet crying that wakes the sensitive one. Accepted (decision 7 of the analysis)? Proposed: yes, with the on-screen statement. Reviewer recommendation: accept, but only with the persistent chips on the baby and the parent and the honest "nobody else was alerted" result (all in the design); otherwise a parent could believe the other is awake.

### Seam

Host simulation (`gs-scenario`) with two pinned parents, red first; Rust unit tests for the hub gates.

## Rule: Each parent has its own event numbers; one acknowledgement ends the others' open alert through the claim.

### Examples

- proposed: Both gates opened, A acknowledges: B's open alert ends and A is told the other parent was alerted.
- proposed: Each parent gets its own event number for each loud episode of its own gate; they are correlated only by the claim.
- proposed: A acknowledged, then B's gate opens within 180 s for the continuing sound: B's alert is followed by the claim in the same step, arrives marked acknowledged elsewhere and does not ring.
- proposed: B's gate opens more than 180 s after the claim: B rings.
- proposed: A claimed, A's gate quiet 3 s while B stays loud, A reopens: a new alert for A, not silenced.
- proposed: Every gate quiet after the claim, then a sound within 180 s: a new sound, it rings.
- proposed: Only A's gate opened and A acknowledges: A is told nobody else was alerted; B sees nothing.
- proposed: The missed-events log is per parent: a released parent is told only of events its own gate raised.

### Questions

- [ ] Should a later-opening gate after an acknowledgement ring or stay silent? Proposed: stay silent (marked acknowledged elsewhere), as today's acknowledgement. Reviewer recommendation: stay silent, but only while the claim lives (180 s) and the claimed sound goes on, replayed by the hub; a new sound after the parent's own quiet must ring.

### Seam

Hub simulation and unit tests of event allocation.

## Rule: A parent on a verified, pinned link sets its own gate's threshold, hold or both.

### Examples

- proposed: Own gate −40/5 s; the parent sets −30/10 s: applied to that link, status shows 0.0316 and 10 000 ms.
- proposed: More sensitive, −40 to −50: applied.
- proposed: −15 dBFS applies with a warning.
- proposed: Only the threshold sent: the hold stays.
- proposed: Parent A changes: parent B's gate, status and screen values stay.
- proposed: A message with neither field is dropped.
- proposed: A web parent changes an Android baby and a web baby; a pinned web parent has the control, an unpinned one sees a disabled button with a reason.

### Questions

- [ ] May a parent without the manager permission (`parent-manager`) change its own gate? Proposed: yes, it is only its own alerts. Reviewer recommendation: yes; document it as a deliberate exception to `parent-manager` (task 12.2).

### Seam

Rust unit tests and the simulation; Kotlin DSL over `TestPhones`; Vitest.

## Rule: The baby accepts the message only on a live, verified, pinned link, never through a mailbox.

### Examples

- proposed (attack): Verified but unpinned parent: ignored, no status.
- proposed (attack): Proof not passed on this attempt: ignored.
- proposed (attack): Sealed envelope, also from a PSK holder without a pin: the decoder rejects the type structurally in core, `ffi` and `wasm`.
- proposed (attack): The baby forgot the parent while its channel is open: ignored.
- proposed (attack): A message from a superseded attempt: dropped.
- proposed (attack): In a hub, an untrusted link is ignored although another is trusted.
- proposed (attack): Extra fields for quiet mode, talk-back or a permission: only own threshold and hold used; talk budget, lease and chime unchanged.
- proposed: After a drop and a new pin-proven attempt the next message is accepted.

### Seam

Rust unit tests and simulation; binding tests through `ffi` and `wasm`.

## Rule: A value outside the local range, or not a finite number, changes nothing.

### Examples

- proposed: Threshold 0.0015 and 1.0 accepted; 0.0014 and 1.0001 rejected.
- proposed: Hold 1 000 and 15 000 ms accepted; 999 and 15 001 rejected.
- proposed: Valid threshold with hold 20 000 ms: whole message rejected.
- proposed: NaN, infinity, string, null: silently dropped, link stays up.
- proposed: Subnormal, −0.0, 1e400 and an oversized frame: rejected.
- proposed: Parent slider at −55 dBFS converts to a threshold not below 0.0015.

### Seam

Rust unit tests with golden and negative vectors through the three bindings.

## Rule: Rate limit 1 000 ms on the parent, 750 ms per link on the baby.

### Examples

- proposed: The baby applies t0 and t0 + 750 ms, not t0 + 749 ms; a dropped message starts no timer.
- proposed: Sends 1 000 ms apart arriving 800 ms apart: the second applies.
- proposed: The parent core refuses a request 500 ms after the last, shows "too soon", the first stays pending.
- proposed: Each parent link has its own limit.
- proposed: A parent whose link dropped and reconnected sends 400 ms after its last applied message: dropped, the limit survives the new attempt.
- proposed: A link still owing its proof cannot use up the limit of a proven link.

### Questions

- [ ] Are 1 000 ms and 750 ms right? Proposed: yes. Reviewer recommendation: yes, kept per link and across attempts (a reconnecting link must not bypass it).

### Seam

Rust unit tests with a fake clock.

## Rule: The parent shows pending, applied or failed; the baby answers every accepted request with the link's status, also a no-op.

### Examples

- proposed: Matching status after 300 ms: "Sensitivity set".
- proposed: The same values already held: status answers, "Sensitivity set".
- proposed: No match within 11 000 ms: "Could not change the sensitivity. Try again.", no resend.
- proposed: Link drops after 2 s: usual alerts, failed after 11 s, no resend after recovery.
- proposed: Status lost, next one matches: applied.
- proposed: A newer request replaces a pending one.
- proposed: Old baby without a hold: failed, no retry loop.
- proposed: A slider value round trips exactly.

### Seam

Rust unit tests and sim scenarios (link drop, lost status).

## Rule: Parents see each other's setting read-only and are told they alert by their own setting.

### Examples

- proposed: Dad is calmer than Mum: Mum sees "Dad: less sensitive", Dad sees "Mum: more sensitive".
- proposed: The Sensitivity control says this device alerts at its own setting and the other parent may not hear the same sounds.
- proposed: One parent connected: no relation line.
- proposed: An older parent app ignores the new status fields.

### Questions

- [ ] Show only the relation (more/same/less), or the other parent's values? Proposed: the relation only. Reviewer recommendation: relation only, no values.

### Seam

Core unit tests of the relation; Kotlin DSL and Vitest for the text.

## Rule: The baby keeps each pairing's values, has a default and "Reset all parents", and shows each parent's change.

### Examples

- proposed: Parent 1 sets −30/10 s over −40/5 s: the baby shows the line for parent 1; its own slider is unchanged.
- proposed: An Android restart keeps the values and the line.
- proposed: Touching the baby slider ends the lines.
- proposed: Moving the baby slider changes the gate of parents without their own values, not the others; the slider is labelled "Default for new and unchanged parents".
- proposed: After the user touches the baby slider the "Changed from" lines go, but each deviating parent keeps an "Own setting" chip (and the risky chip) until "Reset all parents" or the parent returns to the default.
- proposed: Forgetting a parent deletes its stored values.
- proposed: "Reset all parents" returns every link to the default.
- proposed: The app dies between apply and write: next start reads the stored values.
- proposed: A web baby stores nothing, also not in the remembered browser record.
- proposed: A hold value without a choice shows the nearest choice and keeps the exact value.

### Seam

Kotlin DSL over `TestPhones`; Vitest and the web storage tests.

## Rule: Risky values warn on the parent's own screen, never block.

### Examples

- proposed: A hold above 10 s shows "Alerts will come late"; apply stays enabled.
- proposed: A threshold above −25 dBFS shows "The baby device may not hear quiet crying".
- proposed: −55 dBFS shows no warning.
- proposed: The chip stays on the parent's monitoring screen while its status is risky, also after the parent app restarts.
- proposed: Night mode does not change the chip's safety colours.

### Questions

- [ ] Are −25 dBFS and 10 s the right warning lines? Proposed: yes, constants in the core. Reviewer recommendation: keep them as core constants, but they are uncalibrated against the reference phone: check them against the default threshold and a cry at 3 m before apply, and lean to −30 dBFS if the default sits near −40; 10 s is fine.

### Seam

Rust unit tests at the boundaries; Compose and Svelte screenshots.

## Rule: A remote change is not an alert, and talk-back is untouched.

### Examples

- proposed (failure guard): Lowering the threshold in a quiet room fires no alert.
- proposed: Raising it during this parent's open alert acknowledges nothing.
- proposed: A longer hold while the gate is loud leaves it loud until its normal release.
- proposed: A change during Listen keeps the audio; during a talk the pause is unchanged.
- proposed: A property test compares gate changes and noise messages for a local and a remote change.

### Seam

Rust property test and sim scenarios.

## Rule: Undo is a plain re-request whose precondition the core checks.

### Examples

- proposed: Change −40/5 s to −30/10 s, "Undo" sends −40/5 s and disappears.
- proposed: After the baby's "Reset all parents" the Undo disappears.
- proposed: A to B to C: Undo returns to B.
- proposed: Ten minutes later: Undo is gone.
- proposed: Leaving the screen or a link drop ends it; nothing is stored.

### Questions

- [ ] Is 10 minutes the right Undo window? Proposed: yes. Reviewer recommendation: yes; it ends on a differing status, which also covers a baby reset.

### Seam

Rust unit tests for the precondition; thin Kotlin and Vitest tests.
