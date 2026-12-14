# Design

## Context

- The gate takes RMS samples (about 10 Hz). Threshold (linear 0.0015 to 1.0) and hold (1 000 to 15 000 ms) change live only through the local core input `LinkInput::SetNoiseGate`, checked by `on_set_noise_gate`. In a hub, `HubGate` wraps one `NoiseGate`; `hub/mod.rs` feeds it the one mic sample and `apply_gate(link, outcome)` mirrors loud, rms and event id to every link (`link/hub_gate.rs`). `follow_gate_settings` copies the first active link's params into that one gate.
- **The hold is the time to open:** `has_held` in `noise/gate.rs` needs loud samples to persist for the hold before the gate opens; closing is the constant `RELEASE_MS` (2 s). The audio tail of `noise-hold-and-audio-tail` (PR #339: 2 to 60 s, cap 3 minutes after the gate turned quiet, a loud gate never cut, path open until the last loud sample plus max(tail, 2 s)) is a separate timer on the `Link`.
- The params are already per link (`Link.audio.gate.params()`, `merged_status` reports the link's own threshold), and per-link mic control exists (`HubAction::SetMic{link}`, `mic_wanted`). Event ids and `NoiseAckedElsewhere` are shared (hub/mod.rs, link/claim.rs).
- No wire message carries gate values. `on_message_for_baby` (`link/peer_messages.rs`) drops unknown types. `DeviceStatus` (`protocol/device_status.rs`) carries the threshold, not the hold.
- Precedents: `QuietRequest` (rate limit, answered by status, pending/failed within 11 s) and talk-back (trusted, pinned link only, no mailbox; talk-back settings stay baby-only).
- Owner decision 2026-12-13 ("way A"): **per-parent alert settings.** Analysis: `scratchpad/pro-eltern-einstellungen.md`.

## Goals / Non-Goals

**Goals:**

- Each parent chooses its own threshold and hold (and later the audio tail), on Android and web, with feedback, a warning for risky values and a one-step undo.
- One validation path in the core, shared with the local setting.
- A message that can grow (the audio tail) without a new message type.

**Non-Goals:**

- Any other remote setting, a lock switch, confirmation on the baby, a new or tighter range, presets (an `IDEA`), parent-side gates, changes through a mailbox.

## Decisions

### D1: `set_noise_gate` means "my link", optional fields, answered by `DeviceStatus`

Parent → baby DataChannel message with optional `threshold` and `hold_ms`, at least one present, absent = unchanged (the audio tail joins as another optional field `tail_ms`, range 2 to 60 s as in the sibling; a tail is not risky for alarms, so `is_risky_gate` ignores it). Present fields are finite JSON numbers, unknown fields are ignored, oversized frames are dropped before parsing. The baby validates present fields all-or-nothing in one place (`validate_gate_params`) and applies them to the sending link's gate only. `on_set_noise_gate` gets a `source` parameter, `Local` (the default, fanned by the hub to links without own values) or `OwnLink` (this link's own values, which marks the link as having its own setting); the local path keeps fanning to all links until slice 8. `DeviceStatus` gains `noise_hold_ms` for that link. "Applied" means every present field equals the status as the JSON number travelled; an absent status hold means unknown.

- Pros: no shared value, so no lost update; extensible; the status is the confirmation.
- Cons: an old baby never confirms (failed, no retry loop).
- Recommendation: this one.

### D2: Trust is a neutral predicate, evaluated per message

A core predicate (not `talk_trusted`) checks per message and per link against live state: current attempt, verified, alive, the parent secret in the current pin set (a forgotten parent is refused at once) and its proof passed on this attempt. It runs behind `proof_due`, the message is not a proof message, and the signaling envelope decoder rejects the type structurally in core, `ffi` and `wasm`. An ignored message changes nothing and sends no status. A replay carries the same values and is idempotent. Web parents hold a pin like Android parents (`ParentPin`); a legacy unpinned parent gets a core "remote gate allowed" flag, so the button is disabled with a reason.

- Pros: one reviewed rule; revocation works; per link it is simple.
- Cons: a parent never pinned must reconnect once.
- Recommendation: this one.

### D3: Same ranges, warning instead of prohibition

The remote range is the local range (owner decision 2). The core exposes `is_risky_gate(threshold, hold_ms)` with lines at −30 dBFS and 10 s; the parent shows a chip in safety colours (`SafetyColors`, `--safety-*`). Apply is never disabled by it. The chip is shown on the parent's own screen **whenever this link's status is risky**, also after a restart, because the risky value persists per pairing (D9) and would otherwise be invisible; it also sits on the baby's per-parent chip.

- Pros: the owner's trust model; one classification for both clients.
- Cons: a parent can make its own alerts deaf to quiet crying (only its own, see D8).
- Recommendation: this one.

### D4: The new rule next to the talk-back rule

The talk-back sentence stays. The new rule, stated in `link-supervision`: **the parent message may set only the listed gate fields (threshold, hold, later the tail) of its own link and nothing else.** A test asserts that every other baby setting (talk budget, lease, chime) is unchanged and a talk in progress is not extended or shortened.

- Pros: a closed list an auditor can check in one place.
- Cons: every future remote setting needs its own change.
- Recommendation: this one.

### D5: Rate limit 1 000 ms on the parent, 750 ms per link on the baby

The parent core refuses a request less than 1 000 ms after its last (nothing is sent). The baby applies at most one message per parent link every 750 ms; a dropped message starts no timer (like `QUIET_RATE_MS`); the margin absorbs jitter. The client sends on release. The Android store write is debounced (about 2 s after the last change, flushed on stop). **This change supersedes D5 of `noise-hold-and-audio-tail`:** that change keeps one baby hold and tail; this one splits hold and tail per link (the baby's value becomes the default).

- Pros: bounds a rogue parent; legal requests survive jitter.
- Cons: a fast second tap shows "too soon".
- Recommendation: this one.

### D6: Pending, failed and the no-op flush

A parent input `RequestNoiseGate` sets a pending state and the core's 11 s window; a status carrying every present value clears it; otherwise failed. Never resent or queued; a newer request replaces a pending one. An accepted request whose values already hold is answered by the existing `answers_request` mechanism: clear `last_sent_status`, then flush (`flush_status` skips an equal status). The 750 ms limit already bounds the rate, so no second "once per clock value" rule exists. The early return in `on_set_noise_gate` no longer means silence; a unit test covers the no-op.

- Pros: same pattern as `QuietRequest`; a no-op never shows failed.
- Cons: a lost status shows failed; the next status corrects it.
- Recommendation: this one.

### D7: One gate per link, event numbers per link, the claim as the only correlation

The hub keeps one `NoiseGate` per link on the shared sample source, each with its own params (taken from that link's configuration at build, not from the first link) and its own tail. A link's loud state drives only its own `noise_alert`, its own `SetMic{link}` and its own audio. **Audio ends at the last loud sample of that link's own gate plus max(2 s release, the link's tail)**, the 3 minute cap counts per link after its gate turned quiet and a loud gate is never cut (I7). The hold sets only when the alert comes. The tail follows the link's own gate loudness; the one sample (about 100 ms) lag of the mirrored `is_loud` is accepted. Gates of released or offline links keep running (hub-owned), so their log entries exist; a forgotten or closed link drops its gate. `HubGate::restart(nonce)` resets every gate and the allocator; a talk restarts every gate explicitly (the per-link `take_gate_restart` is no longer OR-ed to one gate). The CPU cost of N gates is negligible (`NoiseGate::sample` is O(1) over a small window at 10 Hz for at most 2 connected plus 5 stored parents); the real cost is TURN and radio per enabled sender, which is per link and wanted.

**Events (fixes C2, C3):** each link's gate allocates a new event number (nonce + seq) for every loud episode of that link, so a link that went quiet and reopens always gets a fresh alert, as with one parent today. There is no hub-wide "while any gate is loud" event number. The links are correlated **only through the claim relation**, which the hub stores:

- on an acknowledgement the hub sends `NoiseAckedElsewhere` to the other links whose alert is open (as today) and stores the claim (claimer link, time, the hub sound span);
- the hub sound span runs from the first gate opening until every gate has turned quiet; it is a marker for the claim only, never an event number;
- while the claim lives (180 s, `CLAIM_TTL_MS`) and the span it covers has not ended, a link whose gate opens raises **no `noise_alert`, no mic alert and no missed-event log entry**: the event is handled and that parent sees nothing (suppressed under a live claim; the link's audio path still follows its own gate). A link alerted before the claim keeps `NoiseAckedElsewhere`. After the TTL, or after every gate was quiet, a new sound rings;
- the claim never applies to the claimer's own later episodes (`claim_is_over` finds the newer event of that link);
- `delivered` in the acknowledgement result is true only if some other link has the event open; otherwise a distinct "nobody else was alerted" result is returned and the claim is still stored (fixes I1);
- the missed-events log (`hub/log.rs`) records entries per (event, link) with that gate's own time and level and a link mask; `since(link)` returns only events that link's gate raised (fixes I2).

The first core slices are the red two-parent sim scenario, per-link gates and per-link mic (1), then the allocator and alert correlation (2a), then claim replay, `delivered` and the per-link log (2b). The probe composes already through `mic_wanted` per link (`hub/mod.rs`), and `hub/grace.rs`, `hub/probe.rs` and `hub/places.rs` hold no gate reference; no change is planned there (I9: the earlier claim that they touch the gate is dropped).

- Pros: matches the use case; removes last-write-wins; one parent's behaviour is byte-identical; the calm parent keeps its data and sleep.
- Cons: the biggest hub change; an acknowledgement may find only one alerted parent.
- Recommendation: this one (owner decision, round 2 review answered below).

### D8: Residual risk: the calm parent is protected only by its own setting

No parent can make another deaf. A parent who is calm gets no alert for quiet crying that wakes a sensitive one. Mitigations: the parent screen states "This device alerts at its own setting; the other parent may hear sounds you do not" with the Sensitivity control; each parent sees the other's relation read-only ("Dad: less sensitive", core-derived from the existing `other_parent` status, no values or names); the risky chip on the parent's own screen; the link-loss alarm is unchanged. Three things make the claim honest (round 2): the acknowledgement result says "nobody else was alerted" when only this parent's gate opened (D7), the baby keeps a persistent "Own setting" chip per deviating parent (D9) and the parent keeps its risky chip persistently (D3). The threat model records this (task 12.1).

- Pros: honest and bounded; no parent can blind another.
- Cons: a parent can still choose a bad setting for itself.
- Recommendation: this one.

### D9: Baby default, reset, per-parent line and persistence

The baby's own slider and hold choices are the default for parents without their own setting and for newly paired parents; "Reset all parents" clears every parent's own values. The core emits `NoiseGateChanged` with a link id and `source` (`local`|`parent`, no names or indexes beyond the link id, never logged with an identity). The baby shows one line per parent, "Changed from the parent device: old → new" (and the risky chip), without sound or dialog, until the user touches its controls; a persistent chip "Own setting" (and the risky chip) per deviating parent stays until "Reset all parents" or the parent returns to the default, and the baby slider is labelled "Default for new and unchanged parents" (copy tagged `critical`, fixes I3). The store write is debounced on the baby side (about 2 s, flushed on stop); every accepted request causes one `NoiseGateChanged`, one status and at most one write, about 1.3 per second per parent at most. The values of a forgotten parent are deleted with the pairing (fixes I8). Android persists values and previous values per pairing in the existing non-secret store, debounced and idempotent from the next event; the restart reads the store. The web baby has one parent link, keeps memory only and stores nothing, also not in the remembered-browser record.

- Pros: a persisted desensitisation of a parent stays visible; one store write path.
- Cons: the event and store gain fields.
- Recommendation: this one.

### D10: A change is not an alert; undo is a core input

The change never emits `noise_alert`, never acknowledges one and never clears the counted history; a property test compares gate changes and noise events for a local and a remote change. Undo keeps this parent's previous values in the parent core (memory only), is offered while the status equals what this parent set (at most 10 minutes) and ends on a differing status, "Reset all parents", the link or the screen; it is an ordinary request. There is no other-parent race left.

- Pros: logic once; same state on both clients.
- Cons: Undo ends on a baby reset.
- Recommendation: this one.

## Safety argument

- **Risk added:** a parent can set its own alerts insensitive; the calm parent is protected only by its own setting (D8). Mitigations: the statement on the parent screen, the relation line, the risky chip, the baby's per-parent line, the existing test alert.
- **Risk removed relative to a shared gate:** no parent can desensitise another, so the silent-desensitisation threat of the shared design is gone.
- **Attack surface:** a trusted, pinned, verified DataChannel; the message is size-bounded, validated, rate limited, per link and cannot carry another setting. A compromised trusted parent can only blind its own link. The log-canary test is unaffected (no key material in the message).
- **Tail and cap:** per link; a link never has audio without its own gate, Listen or a probe behind it, so a sensitive parent cannot stream the night to the calm one.
- **Failure behaviour:** rejected messages change nothing; both fields apply together or not at all; a link drop never leaves a half-applied change.

## Discarded alternatives

### One shared gate, last write wins (the earlier draft of this change)

- Pros: smaller hub change; one gate and one status truth.
- Cons: two parents overwrite each other; a sensitive parent forces the calm one's audio; a compromised or mistaken parent desensitises the other silently, which needed a banner, a change counter, a risky-chip fan-out and persisted source lines; the hub path was wrong (`follow_gate_settings` cannot carry a link-originated change) and the wire meaning would change later when going per parent.
- Verdict: discarded by the owner in favour of per-parent gates (way A). Its review answers (all superseded or removed):
  - C1 hub path: superseded, D7 gives each link its own gate and a red two-parent scenario.
  - Security I1 (silent desensitising of the other parent) and I2 (persisted silently): removed at the root; I2 shrinks to the parent's own values plus the baby line (D9).
  - Security I3 (lost update): gone, no shared value, and fields stay optional.
  - Critical I7 (other-parent trigger): gone with the banner.

### One hub event number while any gate is loud (the first way A draft)

- Pros: a single number for one sound; the acknowledgement needs no claim replay.
- Cons: a link whose gate went quiet and reopens while another gate stayed loud would get the same number: its own new alert would be born acknowledged, and a real second sound after a pause would be silenced for the claim lifetime (round 2 finding C2).
- Verdict: discarded; events are per link per loud episode and only the claim correlates (D7).

### The parent evaluates its own gate from the level stream (B)

- Pros: no hub change.
- Cons: the heartbeat carries one value per 5 to 15 s, so a 1 s hold is impossible; a new 10 Hz level message or a permanent stream breaks "no media unless the gate or Listen"; safety logic would leave the core (AGENTS.md §5.1).
- Verdict: discarded.

### Baby uses the most sensitive parent's setting, parents filter locally (C)

- Pros: smaller hub change.
- Cons: not equivalent to a gate (one sample per alert, 5 s granularity); more sensitive than either parent set; everyone gets audio; a second place hides alerts.
- Verdict: discarded.

### Baby-only (keep the `IDEA`)

- Pros: no new surface.
- Cons: the owner wants to tune from the other room.
- Verdict: discarded by the owner.

### A generic remote settings framework

- Pros: future-proof.
- Cons: breaks the talk-back rule, large audit surface, no second user (KISS).
- Verdict: discarded; each remote setting needs its own change (D4).

### Confirmation on the baby device

- Pros: strongest safety.
- Cons: defeats the purpose; nobody is in the room.
- Verdict: discarded.

### Only the sensitive direction remotely, or tighter remote clamps

- Pros: a parent can never make its own alerts deaf.
- Cons: does not solve "too many alerts from a fan"; two ranges to explain.
- Verdict: discarded by the owner (decision 2); a warning replaces the clamp.

### A lock switch on the baby, or a floor (no parent calmer than the baby)

- Pros: the baby's owner decides.
- Cons: one more setting and a state in which the parent control does nothing.
- Verdict: discarded by the owner (decision 4 and way A item 2).

### A request id echoed by the baby

- Pros: exact confirmation under races.
- Cons: more state; equality of the status is enough (D1).
- Verdict: discarded for now.

### Presets (Sensitive / Normal / Calm)

- Pros: simplest UI.
- Cons: a second concept next to free values.
- Verdict: stays an `IDEA` (owner, way A item 6).

## Role perspectives

Applied: Product Owner (owner chat), Technical Architect (D1 to D10), UX (button beside the meter, one line per parent, plain copy), Security Architect and Critical Reviewer (round 1 on the shared-gate draft; their findings are answered above and in "Review responses"). **The way A rework changes the hub and the threat model; the second Critical Review round is answered in "Review responses" (round 2).** A third round is needed only if the owner changes the claim rules or the calm-parent decision. No Android, web or core code was read beyond the analysis; the implementer confirms symbols named here.

## Risks / Trade-offs

- Hub complexity: per-link gates, claim replay, restart and talk-end for N gates. Mitigated by the red two-parent scenario first and the one-parent behaviour kept identical (a single link is the old behaviour).
- A baby on an older version ignores the message and never reports the hold; the parent shows failed with no retry loop; an older parent never sees the new status fields.
- Ordering and stacking: this change stacks on the branches of `noise-hold-and-audio-tail` (`docs/noise-hold-and-audio-tail`, PR #339, and `feat/noise-hold-and-audio-tail`), because both touch `link/config.rs` (its slice 1 sets the default hold to 5 000 ms and re-blesses traces) and `hub/mod.rs` (initial params from the first link). The sibling keeps one baby hold and tail and its scenario "Several parents share one tail"; this change replaces that with per-link tails (MODIFIED "Audio tail" once the sibling is in the main spec). Our MODIFIED "Sensitivity settings" includes the sibling's hold choices 1, 2, 3, 5, 10 and 15 s and must be rebased onto its text.
- `api.txt` snapshots, golden and negative vectors and sim traces change; they are blessed and reviewed by hand.
- Copy is new in `locales/*.json`; the failed state, the warnings and the own-setting statement are tagged `critical`.
- Threat model: `docs/concept/threat-model.md` is updated in the same PR (task 12.1).

## Review responses

Round 1 (shared-gate draft). Critical review prefixed C-, Security review S-. Lines marked "superseded" are covered by way A and kept for the record.

- C1 hub path wrong: superseded, D7 per-link gates; the red two-parent scenario stays the first slice.
- C-I1 no-op never confirms: fixed, D6.
- C-I2 rate-limit race: fixed, D5 (1 000 ms / 750 ms, jitter example).
- C-I3 status path and absent hold: fixed, `protocol/device_status.rs`; absent hold is unknown (D1).
- C-I4 trust predicate: fixed, D2 (neutral, web parents hold a pin, legacy flag).
- C-I5 spec contradiction: fixed, MODIFIED "Sensitivity settings" and "Settings in Basic and Advanced"; D5 of the sibling superseded; AGENTS.md §7/§9 in task 12.2.
- C-I6 persistence and apply order: fixed, D9 debounced idempotent per-pairing write.
- C-I7 other-parent trigger: superseded, no banner needed.
- S-I1 silent desensitising of the other parent: superseded, removed at the root (D8); the relation line and own-setting statement remain.
- S-I2 persisted without a trace: fixed in reduced form, D9 per-parent line until a local touch.
- S-I3 lost update: superseded, no shared value; optional fields kept.
- S-I4 trust per message and revocation: fixed, D2.
- S-I5 threat model: fixed and extended with the calm-parent residual risk, task 12.1.
- C-M1, S-M1 to S-M6: applied (D1, D5, D9, specs, tasks). C-M2 `just spec-check`: fixed. C-M3 slider range: fixed. C-M4 invisible baby line at night: rejected, parents see their own and the other's relation on their screens. C-M5 slices and duplicated UI logic: fixed, slices split and undo in the core (D10).

Round 2 (way A, Critical Review, commit 6709346a0). All CRITICAL and IMPORTANT findings are fixed unless stated.

- C1 hold is the time to open, not the audio length: fixed. D7 and the spec "Audio of a link follows its own gate": hold sets when the alert comes; audio ends at the last loud sample plus max(2 s release, own tail); scenarios "Different hold times" (alerts at 3 s and 10 s), "Audio end does not depend on the hold time" and "Fading sound ends the higher gate first". Tail rules composed per link with the sibling (range 2 to 60 s, cap 3 minutes after quiet, a loud gate never cut): I7.
- C2 "one event while any gate is loud" glues sounds together: fixed. A new event number per link per loud episode; no hub-wide number; the red scenario "A reopens after its own quiet" is a slice 2a test.
- C3 claim for a gate that opens later: fixed. The hub stores the claim and replays it, in the same step after the alert, to a gate that opens while the claim lives (180 s) and the span goes on; scenarios for the TTL, ordering and "A new sound after silence rings".
- I1 `delivered` lies: fixed. True only if another link has the event open; else "nobody else was alerted"; the claim is stored.
- I2 missed-events log: fixed. Entries per (event, link) with a link mask; `since(link)` filters; gates of released links keep running; task names `hub/log.rs`.
- I3 baby loses sight of a deafened parent: fixed. Persistent "Own setting" and risky chips and the slider label "Default for new and unchanged parents".
- I4 risky chip persistent: fixed (D3, scenario "The chip stays while the value is risky", test after a restart).
- I5 one function for two meanings: fixed. `source` parameter `Local | OwnLink`, one `validate_gate_params`, `ResetAllParents` in slice 8, slice 1 keeps the local fan-out to all links.
- I6 flush is not what `flush_status` does: fixed (D6): clear `last_sent_status` as `answers_request` does, drop the "once per clock value" rule.
- I7 composition with the tail change: fixed. Per link tail, cap and "loud gate never cut"; one-sample lag accepted; tail range 2 to 60 s in the message later, not risky; shared files named; stacked on its branches; its property test restated per link (tasks).
- I8 lifecycle: fixed. Forget deletes the stored values; `restart` resets every gate and the allocator; scenario "Forgetting a parent deletes its values".
- I9 speculative grace, probe and places claim: fixed by deleting it (D7).
- M1 rate limit across attempts: fixed (spec scenario; slice 6). M2 debounced store write on the baby: fixed (D9). M3 CPU assumption: stated in D7. M4 talk restarts every gate: fixed (scenario "A talk pauses every gate"). M5 slicing and initial params per link: fixed (tasks 1.1, 2a, 2b). M6 unproven link must not consume the limit: fixed (scenario). M7 relation computed in the hub from the two links' params and pushed through `on_set_other_parent`, refreshed on every change of either gate: fixed (task 8.2).
- Calm-parent question (D8): the review accepts it only with I1, I3 and I4 fixed; all three are fixed above.
