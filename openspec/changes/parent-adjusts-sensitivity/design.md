# Design

## Context

- The gate takes RMS samples (about 10 Hz). Threshold (linear 0.0015 to 1.0) and hold (1 000 to 15 000 ms) change live only through the local core input `LinkInput::SetNoiseGate`, checked by `on_set_noise_gate`; in a hub `follow_gate_settings` makes the change the shared hub gate (`hub/gate.rs`).
- No wire message carries it. `on_message_for_baby` (`link/peer_messages.rs`) handles Listen, ProbeTest, QuietRequest, TalkRequest/End, NoiseAck, ReopenJoin and ParentPin and drops the rest.
- `DeviceStatus` carries the threshold, not the hold. The parent already shows the last minute of sound against the threshold line.
- Precedents: `QuietRequest` (verified attempt, rate limit, answered by status, pending/failed within 11 s) and talk-back (trusted, pinned link only, no mailbox). Talk-back settings are "changeable only on the baby unit; no message from a parent SHALL change them" (`talk-back`).

## Goals / Non-Goals

**Goals:**

- A parent on a trusted link changes threshold and hold, on Android and web, with feedback, a warning for risky values and a one-step undo.
- One validation path in the core, shared with the local setting.
- A message that can grow (the audio tail) without a new message type.

**Non-Goals:**

- Any other remote setting, a lock switch, confirmation on the baby, a new or tighter range, the audio tail itself, changes through a mailbox.

## Decisions

### D1: One new message `set_noise_gate`, answered by `DeviceStatus`

Parent → baby DataChannel message with `threshold` and `hold_ms`, both always present. Parsing ignores unknown future fields only where the protocol already does; the tail will be an optional field added by its own change. The baby handler calls the same function as the local input (`on_set_noise_gate`), so ranges, the `NoiseGateChanged` event, the status flush and the hub follow are shared code. `DeviceStatus` gains `noise_hold_ms` (later `audio_tail_ms`); "applied" is the status equal to the request.

- Pros: smallest surface; one validation path; no request id to keep; the status the parent already receives is the confirmation.
- Cons: two parents setting identical values cannot be told apart (harmless); an old baby unit without the status field never confirms (the parent shows failed; the version gap is stated in Risks).
- Recommendation: this one.

### D2: Trust is the talk-back rule

Accepted only after the `proof_due` gate in `on_peer_message` and a check that the parent secret is pinned and its proof passed on this attempt, the same predicate that grants a talk. Sealed signaling envelopes never reach the handler. An ignored message changes nothing and sends no status.

- Pros: reuses a reviewed predicate; no new trust state.
- Cons: a parent that was never pinned (older pairing) cannot tune until it reconnects once with a pin.
- Recommendation: this one.

### D3: Same ranges, warning instead of prohibition

The remote range is the local range (owner decision 2). The core exposes a classification `is_risky_gate(threshold, hold_ms)` with proposed lines at −25 dBFS and 10 s; both clients show a chip in safety colours (`SafetyColors`, `--safety-*`, never the colour scheme). The apply button is never disabled by it.

- Pros: the owner's trust model; one classification for Android and web.
- Cons: a parent can make the baby unit deaf to quiet crying; safety rests on the warning and the visible baby line.
- Recommendation: this one (owner decision).

### D4: The new rule next to the talk-back rule

The sentence in `talk-back` stays as it is. The new rule, stated in `link-supervision`: **a parent message may set the noise threshold and the hold time (and later the audio tail), and nothing else.** The message cannot carry talk-back, alert, quiet-mode, pairing, permission or any other setting, and a test asserts that every other baby setting is unchanged after the message.

- Pros: a closed list; an auditor can check it in one place.
- Cons: every future remote setting needs its own change.
- Recommendation: this one.

### D5: Rate limit 1 s per link, on both ends

Baby: at most one applied message per parent link per second; a dropped message does not start the timer (like `QUIET_RATE_MS`). Parent core: the same limit as an input guard. The client sends on release, not while dragging.

- Pros: bounds a rogue or looping parent; tuning stays usable.
- Cons: a fast second tap is refused with "too soon".
- Recommendation: this one (proposed number).

### D6: Pending and failed like `QuietRequest`

A new parent input `RequestNoiseGate{threshold,hold_ms}` sets a pending state and the core's 11 s window; a matching status clears it; no match shows failed. The request is never resent or queued, so a stale change cannot apply later. A newer request replaces a pending one.

- Pros: same pattern and tests as `QuietRequest`; no stale writes.
- Cons: a lost status shows failed although the baby applied it; the next status corrects the screen.
- Recommendation: this one.

### D7: The hub gate is shared; last write wins

A remote change enters the hub through the same `follow_gate_settings` path as a local one, ordered by core tick order. No merge, no per-parent value. Every trusted parent receives the new values by `DeviceStatus`.

- Pros: one gate, one truth; no new hub state.
- Cons: two parents can overwrite each other; the status and the screen line make it visible.
- Recommendation: this one (owner decision 3).

### D8: Undo lives on the parent, as an ordinary request

The parent platform model keeps the values before its last change (one step, memory only). Undo sends them as a normal request and exists only while the status equals what this parent set, so it never overwrites another parent's later change.

- Pros: no baby state, no protocol addition; safe against races.
- Cons: Undo disappears when the other parent changes; it does not survive a link drop.
- Recommendation: this one.

### D9: The baby line is an event, persistence is the local path

The core emits the existing `NoiseGateChanged` with a new field `source` (`local` or `parent`) and the old values; the baby platform shows "Changed from the parent device: old → new" from it and stores the values through the settings store it already uses for local changes. No new storage. The web baby keeps its memory-only behaviour.

- Pros: persistence and the live gate cannot drift; the line comes from the core's truth.
- Cons: the event gains a field (bindings and snapshots change).
- Recommendation: this one.

### D10: A change is not an alert

The change never emits `noise_alert`, never acknowledges one and never clears the counted history; the existing requirement "Hold time restart and setting changes" holds for the remote path too, and a property test compares gate changes and noise events for the same sample sequence with a local and with a remote change.

## Safety argument

- **Risk added:** a parent can set the baby unit insensitive. The owner accepts it (decision 2). Mitigations that stay: the baby line, the status on every connected parent, the warning chip, one-step undo and the existing test alert. No silent change: every remote change shows on the baby and on the other parent.
- **Attack surface:** only a trusted, pinned, verified DataChannel; the message is size-bounded, validated, rate limited and cannot carry another setting. The log-canary test is unaffected (no key material in the message).
- **Failure behaviour:** rejected messages change nothing; a link drop never leaves a half-applied change (both fields apply together or not at all).

## Discarded alternatives

### Baby-only (keep the `IDEA`)

- Pros: no new surface.
- Cons: the owner wants to tune from the other room.
- Verdict: discarded by the owner.

### A generic remote settings framework

- Pros: future-proof; one path for every setting.
- Cons: breaks the talk-back rule, large audit surface, no second user today (KISS).
- Verdict: discarded; each remote setting needs its own change (D4).

### Confirmation on the baby device

- Pros: strongest safety.
- Cons: defeats the purpose; nobody is in the room.
- Verdict: discarded.

### Only the sensitive direction remotely (like quiet mode)

- Pros: a parent can never make the baby deaf.
- Cons: does not solve "too many alerts from a fan".
- Verdict: discarded by the owner (decision 2).

### Tighter remote clamps than the local range

- Pros: limits the damage of a mistake.
- Cons: two ranges to explain and test; the owner rejected extra limits, whoever reaches the settings is trusted.
- Verdict: discarded by the owner; a warning replaces the clamp.

### A lock switch on the baby

- Pros: the baby's owner decides.
- Cons: one more setting and a state in which the parent control does nothing.
- Verdict: discarded by the owner (decision 4).

### A request id echoed by the baby

- Pros: exact confirmation under races.
- Cons: more state; equality of the status is enough (D1).
- Verdict: discarded for now.

## Role perspectives

Applied: Product Owner (scope from the owner chat), Technical Architect (D1 to D10), UX (button beside the meter, one line on the baby, plain copy). **Still required before apply:** Security Architect and Critical Reviewer (this change alters the security model); the originator answers every `CRITICAL` and `IMPORTANT` finding. No Android, web or core code was read beyond the analysis; the implementer confirms symbols named here.

## Risks / Trade-offs

- A baby unit on an older version ignores the message and never reports the hold; the parent shows failed. Parent and baby ship together in alpha; the version gap is shown as failed, not as an error.
- Ordering: this change needs the hold choices of `noise-hold-and-audio-tail`; built first it would only offer 3/5/10/15 s.
- `api.txt` snapshots, golden and negative vectors and sim traces change; they are blessed and reviewed by hand.
- Copy is new in `locales/*.json`; the failed state and the warning are tagged `critical`.
