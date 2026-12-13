# Example map

Owner decisions on 2026-12-13 (chat): see `proposal.md`, "Why", points 1 to 6 and the "way A" decision (per-parent alert settings, six accepted recommendations). Everything else below, including every number, is the planner's proposal. Revised for way A.

**Every example below is `confirmed (owner 2026-12-13)`** and all seven questions are decided. The delta specs are written from these examples.

Terms (to add to `openspec/glossary/audio-monitoring.md` once confirmed):

- **own gate:** the threshold, hold (and later tail) of one parent link on the baby.
- **remote gate change:** a parent's request to set its own gate's threshold, hold or both.
- **applied:** that link's `DeviceStatus` shows every requested value, compared as sent.
- **risky value:** a threshold above −30 dBFS or a hold above 10 s; it warns, never blocks.
- **default:** the baby's own setting, used by parents without their own values and by newly paired parents.

Values: threshold is linear level 0.0015 to 1.0 (the baby slider and the parent control offer −55 to −15 dBFS); hold is 1 000 to 15 000 ms (the existing core ranges).

## Rule: Each parent link has its own gate, and a parent gets alerts and audio only from its own gate.

### Examples

- confirmed (owner 2026-12-13): A sound above A's −45 dBFS and below B's −30 dBFS: A gets alert and audio, B neither.
- confirmed (owner 2026-12-13): A sound above both: each alert comes when its own gate opens, audio runs for its own hold and tail.
- confirmed (owner 2026-12-13): A has hold 3 s, B 10 s, a steady sound starts: A's alert comes 3 s in, B's 10 s in (the hold is the time to open, not the audio length).
- confirmed (owner 2026-12-13): Each parent's audio ends at its own last loud sample plus the longer of 2 s and its own tail; on a fading sound the higher gate ends first; tail and the 3 minute cap are per parent.
- confirmed (owner 2026-12-13): A newly paired parent starts with the baby default.
- confirmed (owner 2026-12-13): A web baby has one parent link with its own values (same behaviour).
- confirmed (owner 2026-12-13): One microphone sample, two decisions; audio flows only to the link whose gate is loud.

### Questions

- [x] A calm parent is not alerted by quiet crying that wakes the sensitive one. Accepted (decision 7 of the analysis)? Decided (owner 2026-12-13): accepted. It depends on the persistent chips on the baby and the parent, the relation line and the honest "nobody else was alerted" result.

### Seam

Host simulation (`gs-scenario`) with two pinned parents, red first; Rust unit tests for the hub gates.

## Rule: Each parent has its own event numbers; one acknowledgement ends the others' open alert through the claim.

### Examples

- confirmed (owner 2026-12-13): Both gates opened, A acknowledges: B's open alert ends and A is told the other parent was alerted.
- confirmed (owner 2026-12-13): Each parent gets its own event number for each loud episode of its own gate; they are correlated only by the claim.
- confirmed (owner 2026-12-13): A acknowledged, then B's gate opens within 180 s for the continuing sound: B's alert is followed by the claim in the same step, arrives marked acknowledged elsewhere and does not ring.
- confirmed (owner 2026-12-13): B's gate opens more than 180 s after the claim: B rings.
- confirmed (owner 2026-12-13): A claimed, A's gate quiet 3 s while B stays loud, A reopens: a new alert for A, not silenced.
- confirmed (owner 2026-12-13): Every gate quiet after the claim, then a sound within 180 s: a new sound, it rings.
- confirmed (owner 2026-12-13): Only A's gate opened and A acknowledges: A is told nobody else was alerted; B sees nothing.
- confirmed (owner 2026-12-13): The missed-events log is per parent: a released parent is told only of events its own gate raised.

### Questions

- [x] Should a later-opening gate after an acknowledgement ring or stay silent? Decided (owner 2026-12-13): it stays silent, shown as "wird schon versorgt" (already being taken care of), only while the claim lives (180 s) and only for the same sound.

### Seam

Hub simulation and unit tests of event allocation.

## Rule: A parent on a verified, pinned link sets its own gate's threshold, hold or both.

### Examples

- confirmed (owner 2026-12-13): Own gate −40/5 s; the parent sets −30/10 s: applied to that link, status shows 0.0316 and 10 000 ms.
- confirmed (owner 2026-12-13): More sensitive, −40 to −50: applied.
- confirmed (owner 2026-12-13): −15 dBFS applies with a warning.
- confirmed (owner 2026-12-13): Only the threshold sent: the hold stays.
- confirmed (owner 2026-12-13): Parent A changes: parent B's gate, status and screen values stay.
- confirmed (owner 2026-12-13): A message with neither field is dropped.
- confirmed (owner 2026-12-13): A web parent changes an Android baby and a web baby; a pinned web parent has the control, an unpinned one sees a disabled button with a reason.

### Questions

- [x] May a parent without the manager permission (`parent-manager`) change its own gate? Decided (owner 2026-12-13): yes. A deliberate exception to `parent-manager`, recorded in task 12.2.

### Seam

Rust unit tests and the simulation; Kotlin DSL over `TestPhones`; Vitest.

## Rule: The baby accepts the message only on a live, verified, pinned link, never through a mailbox.

### Examples

- confirmed (owner 2026-12-13) (attack): Verified but unpinned parent: ignored, no status.
- confirmed (owner 2026-12-13) (attack): Proof not passed on this attempt: ignored.
- confirmed (owner 2026-12-13) (attack): Sealed envelope, also from a PSK holder without a pin: the decoder rejects the type structurally in core, `ffi` and `wasm`.
- confirmed (owner 2026-12-13) (attack): The baby forgot the parent while its channel is open: ignored.
- confirmed (owner 2026-12-13) (attack): A message from a superseded attempt: dropped.
- confirmed (owner 2026-12-13) (attack): In a hub, an untrusted link is ignored although another is trusted.
- confirmed (owner 2026-12-13) (attack): Extra fields for quiet mode, talk-back or a permission: only own threshold and hold used; talk budget, lease and chime unchanged.
- confirmed (owner 2026-12-13): After a drop and a new pin-proven attempt the next message is accepted.

### Seam

Rust unit tests and simulation; binding tests through `ffi` and `wasm`.

## Rule: A value outside the local range, or not a finite number, changes nothing.

### Examples

- confirmed (owner 2026-12-13): Threshold 0.0015 and 1.0 accepted; 0.0014 and 1.0001 rejected.
- confirmed (owner 2026-12-13): Hold 1 000 and 15 000 ms accepted; 999 and 15 001 rejected.
- confirmed (owner 2026-12-13): Valid threshold with hold 20 000 ms: whole message rejected.
- confirmed (owner 2026-12-13): NaN, infinity, string, null: silently dropped, link stays up.
- confirmed (owner 2026-12-13): Subnormal, −0.0, 1e400 and an oversized frame: rejected.
- confirmed (owner 2026-12-13): Parent slider at −55 dBFS converts to a threshold not below 0.0015.

### Seam

Rust unit tests with golden and negative vectors through the three bindings.

## Rule: Rate limit 1 000 ms on the parent, 750 ms per link on the baby.

### Examples

- confirmed (owner 2026-12-13): The baby applies t0 and t0 + 750 ms, not t0 + 749 ms; a dropped message starts no timer.
- confirmed (owner 2026-12-13): Sends 1 000 ms apart arriving 800 ms apart: the second applies.
- confirmed (owner 2026-12-13): The parent core refuses a request 500 ms after the last, shows "too soon", the first stays pending.
- confirmed (owner 2026-12-13): Each parent link has its own limit.
- confirmed (owner 2026-12-13): A parent whose link dropped and reconnected sends 400 ms after its last applied message: dropped, the limit survives the new attempt.
- confirmed (owner 2026-12-13): A link still owing its proof cannot use up the limit of a proven link.

### Questions

- [x] Are 1 000 ms and 750 ms right? Decided (owner 2026-12-13): 1 000 ms on the parent, 750 ms per link on the baby, applying across attempts.

### Seam

Rust unit tests with a fake clock.

## Rule: The parent shows pending, applied or failed; the baby answers every accepted request with the link's status, also a no-op.

### Examples

- confirmed (owner 2026-12-13): Matching status after 300 ms: "Sensitivity set".
- confirmed (owner 2026-12-13): The same values already held: status answers, "Sensitivity set".
- confirmed (owner 2026-12-13): No match within 11 000 ms: "Could not change the sensitivity. Try again.", no resend.
- confirmed (owner 2026-12-13): Link drops after 2 s: usual alerts, failed after 11 s, no resend after recovery.
- confirmed (owner 2026-12-13): Status lost, next one matches: applied.
- confirmed (owner 2026-12-13): A newer request replaces a pending one.
- confirmed (owner 2026-12-13): Old baby without a hold: failed, no retry loop.
- confirmed (owner 2026-12-13): A slider value round trips exactly.

### Seam

Rust unit tests and sim scenarios (link drop, lost status).

## Rule: Parents see each other's setting read-only and are told they alert by their own setting.

### Examples

- confirmed (owner 2026-12-13): Dad is calmer than Mum: Mum sees "Dad: less sensitive", Dad sees "Mum: more sensitive".
- confirmed (owner 2026-12-13): The Sensitivity control says this device alerts at its own setting and the other parent may not hear the same sounds.
- confirmed (owner 2026-12-13): One parent connected: no relation line.
- confirmed (owner 2026-12-13): An older parent app ignores the new status fields.

### Questions

- [x] Show only the relation (more/same/less), or the other parent's values? Decided (owner 2026-12-13): the relation only, no values.

### Seam

Core unit tests of the relation; Kotlin DSL and Vitest for the text.

## Rule: The baby keeps each pairing's values, has a default and "Reset all parents", and shows each parent's change.

### Examples

- confirmed (owner 2026-12-13): Parent 1 sets −30/10 s over −40/5 s: the baby shows the line for parent 1; its own slider is unchanged.
- confirmed (owner 2026-12-13): An Android restart keeps the values and the line.
- confirmed (owner 2026-12-13): Touching the baby slider ends the lines.
- confirmed (owner 2026-12-13): Moving the baby slider changes the gate of parents without their own values, not the others; the slider is labelled "Default for new and unchanged parents".
- confirmed (owner 2026-12-13): After the user touches the baby slider the "Changed from" lines go, but each deviating parent keeps an "Own setting" chip (and the risky chip) until "Reset all parents" or the parent returns to the default.
- confirmed (owner 2026-12-13): Forgetting a parent deletes its stored values.
- confirmed (owner 2026-12-13): "Reset all parents" returns every link to the default.
- confirmed (owner 2026-12-13): The app dies between apply and write: next start reads the stored values.
- confirmed (owner 2026-12-13): A web baby stores nothing, also not in the remembered browser record.
- confirmed (owner 2026-12-13): A hold value without a choice shows the nearest choice and keeps the exact value.

### Seam

Kotlin DSL over `TestPhones`; Vitest and the web storage tests.

## Rule: Risky values warn on the parent's own screen, never block.

### Examples

- confirmed (owner 2026-12-13): A hold above 10 s shows "Alerts will come late"; apply stays enabled.
- confirmed (owner 2026-12-13): A threshold above −30 dBFS shows "The baby device may not hear quiet crying".
- confirmed (owner 2026-12-13): −55 dBFS shows no warning.
- confirmed (owner 2026-12-13): The chip stays on the parent's monitoring screen while its status is risky, also after the parent app restarts.
- confirmed (owner 2026-12-13): Night mode does not change the chip's safety colours.

### Questions

- [x] Are −30 dBFS and 10 s the right warning lines? Decided (owner 2026-12-13): the warning lines are −30 dBFS (changed from −25) and 10 s, constants in the core; task 0.3 checks −30 dBFS against the reference phone default and a cry at 3 m before apply.

### Seam

Rust unit tests at the boundaries; Compose and Svelte screenshots.

## Rule: A remote change is not an alert, and talk-back is untouched.

### Examples

- confirmed (owner 2026-12-13) (failure guard): Lowering the threshold in a quiet room fires no alert.
- confirmed (owner 2026-12-13): Raising it during this parent's open alert acknowledges nothing.
- confirmed (owner 2026-12-13): A longer hold while the gate is loud leaves it loud until its normal release.
- confirmed (owner 2026-12-13): A change during Listen keeps the audio; during a talk the pause is unchanged.
- confirmed (owner 2026-12-13): A property test compares gate changes and noise messages for a local and a remote change.

### Seam

Rust property test and sim scenarios.

## Rule: Undo is a plain re-request whose precondition the core checks.

### Examples

- confirmed (owner 2026-12-13): Change −40/5 s to −30/10 s, "Undo" sends −40/5 s and disappears.
- confirmed (owner 2026-12-13): After the baby's "Reset all parents" the Undo disappears.
- confirmed (owner 2026-12-13): A to B to C: Undo returns to B.
- confirmed (owner 2026-12-13): Ten minutes later: Undo is gone.
- confirmed (owner 2026-12-13): Leaving the screen or a link drop ends it; nothing is stored.

### Questions

- [x] Is 10 minutes the right Undo window? Decided (owner 2026-12-13): 10 minutes.

### Seam

Rust unit tests for the precondition; thin Kotlin and Vitest tests.
