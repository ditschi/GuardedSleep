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

### D1: One new message `set_noise_gate` with optional fields, answered by `DeviceStatus`

Parent → baby DataChannel message with optional `threshold` and `hold_ms`, at least one present, absent = unchanged (the audio tail joins as another optional field). Present fields are finite JSON numbers (no strings, no null), unknown fields are ignored, frames above a size bound are dropped before parsing. The baby validates present fields all-or-nothing with the same function as the local input (`on_set_noise_gate`), so ranges and the `NoiseGateChanged` event are shared code. `DeviceStatus` (`protocol/device_status.rs`, read by `opt_number_in`) gains `noise_hold_ms`, a wrapping change counter and `gate_changed_by` (`local`|`parent`, no names). "Applied" means every present field equals the status as the JSON number travelled (exact round trip); an absent status hold means unknown, so a request carrying a hold is never applied by it.

- Pros: no lost update between two parents; extensible; the status is the confirmation.
- Cons: an old baby never confirms (shown as failed, no retry loop).
- Recommendation: this one.

### D2: Trust is a neutral predicate, evaluated per message

A new core predicate (not `talk_trusted`, which is talk-named) checks, per message and per link, against live state: the attempt is the current one, verified and alive, the parent secret is in the current pin set (so a parent forgotten by `manage-saved-connections` is refused at once), and its proof passed on this attempt. It runs behind `proof_due` in `on_peer_message`, the message is not a proof message, and the signaling envelope decoder rejects the type structurally in core, `ffi` and `wasm`, so a PSK holder without a pin gets nothing through a mailbox. An ignored message changes nothing and sends no status. DTLS anti-replay covers the channel; a replay within a session carries the same values and is idempotent. Web parents hold a pin like Android parents (`ParentPin`, memory only or the remember-this-browser store); a test and an example prove it, and a legacy unpinned parent gets a core "remote gate allowed" flag so the button is disabled with a reason instead of failing.

- Pros: one reviewed rule; revocation works; no new trust state.
- Cons: a parent never pinned must reconnect once.
- Recommendation: this one.

### D3: Same ranges, warning instead of prohibition

The remote range is the local range (owner decision 2). The core exposes a classification `is_risky_gate(threshold, hold_ms)` with proposed lines at −25 dBFS and 10 s; both clients show a chip in safety colours (`SafetyColors`, `--safety-*`, never the colour scheme). The apply button is never disabled by it.

- Pros: the owner's trust model; one classification for Android and web.
- Cons: a parent can make the baby unit deaf to quiet crying; safety rests on the warning and the visible baby line.
- Recommendation: this one (owner decision).

### D4: The new rule next to the talk-back rule

The sentence in `talk-back` stays as it is. The new rule, stated in `link-supervision`: **the parent message may set only the listed gate fields (threshold, hold, later the tail) and nothing else.** A future field needs its own change. The message cannot carry talk-back, alert, quiet-mode, pairing, permission or any other setting, and a test asserts that every other baby setting (talk budget, lease and chime included) is unchanged and a talk in progress is not extended or shortened.

- Pros: a closed list; an auditor can check it in one place.
- Cons: every future remote setting needs its own change.
- Recommendation: this one.

### D5: Rate limit 1 000 ms on the parent, 750 ms per link on the baby

The parent core refuses a request less than 1 000 ms after its last one (nothing is sent). The baby applies at most one message per parent link every 750 ms, and a dropped message starts no timer (like `QUIET_RATE_MS`); the margin absorbs jitter. The client sends on release. This supersedes D5 of `noise-hold-and-audio-tail` for the hold when this change lands. The Android store write is debounced (about 2 s after the last change, flushed on stop), so a rogue parent cannot cause steady flash writes; a hub with two links is bounded by two links times the limit.

- Pros: bounds a rogue parent; legal requests survive jitter.
- Cons: a fast second tap shows "too soon".
- Recommendation: this one.

### D6: Pending, failed and the no-op flush

A parent input `RequestNoiseGate` sets a pending state and the core's 11 s window; a status carrying every present value clears it; otherwise it shows failed. It is never resent or queued. A newer request replaces a pending one. An accepted request whose values already hold is answered with a status flush at most once per clock value (the early return in `on_set_noise_gate` no longer means silence), as `QuietRequest` does.

- Pros: same pattern as `QuietRequest`; a no-op never shows failed.
- Cons: a lost status shows failed; the next status corrects it.
- Recommendation: this one.

### D7: Link, then hub, then all links; the writing link wins

A message handled inside one Link never reaches `follow_gate_settings`, which acts only on `HubInput::Shared`. So the accepting link emits a hub action; the hub sets its shared gate (`hub/gate.rs`) with the writing link's parameters, gives them to every link and flushes each trusted parent's status in the same tick. Last write in tick order wins; no merge, no per-parent value. The first core slice is a red two-parent test that fails if the hub keeps the first link's gate.

- Pros: one gate, one truth; the broken path is tested first.
- Cons: two parents can overwrite each other; D11 makes it visible.
- Recommendation: this one (owner decision 3).

### D8: Undo is a core input with a precondition

The parent core keeps the values before this parent's last change (one step, memory only) and offers Undo only while the status equals what this parent set, for at most 10 minutes. Undo is an ordinary `RequestNoiseGate` carrying the old values, so it never overwrites another parent's later change and both clients show the same state from a core model field.

- Pros: logic once; no baby state.
- Cons: Undo ends with the link, the screen or any differing status.
- Recommendation: this one.

### D9: The baby line and its persistence

The core emits `NoiseGateChanged` with `source` (a two-value enum `local`|`parent`, no parent index or name) and the old values. The Android baby persists the values with the source and previous values in the same non-secret store write, debounced and idempotent from the next event, and shows "Changed from the parent device: old → new" (and the risky chip for a risky value) after a restart until the user touches the controls on the baby. A crash between apply and write drifts at most until the next change; the status always shows the values in use. The web baby keeps memory only, not in the remembered-browser record. Values are not logged with a link or parent identifier.

- Pros: a persisted desensitisation cannot stay silent.
- Cons: the event and store gain fields.
- Recommendation: this one.

### D10: A change is not an alert

The change never emits `noise_alert`, never acknowledges one and never clears the counted history; the existing requirement "Hold time restart and setting changes" holds for the remote path too, and a property test compares gate changes and noise events for the same sample sequence with a local and with a remote change.

### D11: Visibility is the control

Because there is no lock and no confirmation, the other parent must notice. A parent that sees the change counter move without its own pending request being confirmed by that status shows one persistent banner without sound ("Sensitivity was changed from another parent device"), until dismissed; this is the single trigger rule (a parent that caused the change sees "Sensitivity set", a parent whose pending request was overwritten sees the banner). A risky result raises one ordinary non-alert notification on the other parent, and every connected parent shows the risky chip from status (`is_risky_gate`, lines −25 dBFS and 10 s, constants in the core). An older parent app ignores the new fields.

- Pros: a silent desensitisation cannot persist unseen.
- Cons: a second notification path to build and test.
- Recommendation: this one.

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

Applied: Product Owner (scope from the owner chat), Technical Architect (D1 to D11), UX (button beside the meter, one line on the baby, plain copy). Security Architect and Critical Reviewer reviews are done (round 1); the answers are below. A second round only if a `CRITICAL` stays open. No Android, web or core code was read beyond the analysis; the implementer confirms symbols named here.

## Risks / Trade-offs

- A baby unit on an older version ignores the message and never reports the hold; the parent shows failed with no retry loop, and an older parent never sees the new status fields. Parent and baby ship together in alpha; the version gap is shown as failed, not as an error.
- Ordering: this change needs the hold choices of `noise-hold-and-audio-tail`; built first it would only offer 3/5/10/15 s.
- `api.txt` snapshots, golden and negative vectors and sim traces change; they are blessed and reviewed by hand.
- Copy is new in `locales/*.json`; the failed state and the warning are tagged `critical`.
- Threat model: `docs/concept/threat-model.md` is updated in the same PR (task 12.1): a paired or stolen parent phone can now desensitise, not only listen.

## Review responses

Critical review (C1, I1 to I7, M1 to M5, prefixed C-) and Security review (I1 to I5, M1 to M6, prefixed S-); every line says fixed or rejected.

- C1 hub path wrong: fixed, D7 (link emits a hub action, writer's parameters win) and a red two-parent test as slice 1.
- C-I1 no-op never confirms: fixed, D6 flush at most once per clock value.
- C-I2 rate-limit race: fixed, D5 parent 1 000 ms, baby 750 ms, jitter example.
- C-I3 status path and absent hold: fixed, `protocol/device_status.rs`; an absent hold is unknown and never applied (D1).
- C-I4 trust predicate: fixed, neutral predicate (D2); web parents hold a pin (verified: `ParentPin`), with an example and a disabled button for legacy parents.
- C-I5 spec contradiction: fixed, MODIFIED "Sensitivity settings" and "Settings in Basic and Advanced"; D5 of the sibling superseded for the hold; AGENTS.md §7/§9 in task 12.2.
- C-I6 persistence and apply order: fixed, D9 idempotent debounced write, restart reads the store.
- C-I7 other-parent trigger: fixed, one rule in D11.
- S-I1 silent desensitising: fixed, D11 banner, one notification on a risky result, chip from status.
- S-I2 no trace after restart: fixed, D9 persists source and previous values until a local touch.
- S-I3 lost update: fixed, optional fields (D1).
- S-I4 trust per message and revocation: fixed, D2 (live pin set, attempt id, structural envelope reject, replay idempotent).
- S-I5 threat model: fixed, task 12.1.
- C-M1 symbols, S-M1 flash writes, S-M2 parsing, S-M3 logs and canary, S-M4 web storage, S-M5 talk-back, S-M6 version gap: applied (D1, D5, D9, specs, tasks).
- C-M2 `just spec-check --all`: fixed, plain `just spec-check`.
- C-M3 slider range: fixed, the parent control uses the baby slider's range.
- C-M4 invisible baby line at night: rejected, the other parent sees it by status and the persisted line stays until touched.
- C-M5 slices too wide, duplicated UI logic: fixed, slices split and undo state in the core (D8).
