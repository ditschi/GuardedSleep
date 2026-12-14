# Design

## Context

The noise gate (`crates/guardedsleep-core/src/noise/`) opens on a loud sample when the noisy **stretch** has lasted the hold and the loud samples cover half of the last hold time (`gate.rs` `has_held`). A stretch ends after `RELEASE_MS` (2 000 ms) without a loud sample; on that expiry the gate also clears its window. So a pause of 2 s or more resets everything, and the sound that follows needs the full hold again. The same 2 s ends the loud state. The parent's event lasts until 120 s without a loud report (`NOISE_EVENT_QUIET_MS`) and treats a second `noise_alert` inside it as a continuation. Measurements: `alarm-timing-verified.md` (probe tests) and the analysis `analyse-alarm-timing.md` (session notes; the numbers are restated in the example map).

`parent-adjusts-sensitivity` (active, slice 11 of 13) gives each parent link its own gate values (threshold, hold, later tail), a request message `set_noise_gate`, a `DeviceStatus` carrying them, per-link event numbers and the claim replay. This change builds on it.

## Goals / Non-Goals

**Goals:**

- Intermittent crying (2 s on, 3 s off) alerts at the default hold, in the core, once, for both platforms.
- A short cry after an alert reaches the parent as a quiet continuation.
- One new number for the user (W); no new fixed number (120 s, 10 s, 2 s exist).

**Non-Goals:**

- Release time, audio tail, parent event length, claim lifetime, room-activity line, pause breakthrough rule; presets; including W in the "relation" line; a risky chip for W.

## Decisions

### D1: The window rule is added to the existing rule (union)

Coordinator decision, 2026-12-14 (not owner-confirmed). The gate turns loud on a loud sample when the existing rule opens (`has_held`: the noisy stretch lasted the hold and the loud samples cover half of the last hold time) OR when the loud time in the last W seconds reaches the hold. `window.rs` keeps entries for W instead of the hold. The stretch stays for turning quiet and for the old rule. No pattern alerts later than today.

- Pros: no case gets slower (2 s on / 1.5 s off stays at 5.0 s); a continuous cry opens at the same time as today; intermittent crying alerts (2 s on / 3 s off at 10.9 s).
- Cons: two rules to state, test and mutate; background that is loud 25 % of the time (hold / W = 5 / 20 at the defaults) now alerts at the defaults (fan, TV), more false alarms; the scenarios "Occasional knocks", "Talking with natural pauses" and "Crying after a long noisy background" get new values or stay as guards.
- Recommendation: this one (owner decision B as amended by the coordinator). The false-alarm cost stays an owner question.

### D2: W is a third gate value, per link, like the hold

`GateParams` gains `window`, `LinkConfig` gains `window_ms`, per-parent gates and the baby default carry it, `set_noise_gate` gets an optional `window_ms`, `DeviceStatus` an optional `noise_window_ms`. "Applied" compares only the fields the request carried. The baby persists it per pairing (the Android store gets a field with default 20 000 ms; the web baby stores nothing). One validation function (`validate_gate_params`) checks it, shared by the local and the remote path.

- Pros: reuses everything the owner already decided for the hold; per parent different windows work without new code paths.
- Cons: the status and the message grow; a third value in "Reset all parents", the "Own setting" chip and Undo.
- Recommendation: this one.

### D3: Range and the constraint W at least twice the hold

Range 2 000 to 60 000 ms (the lower bound follows from W >= 2 x hold >= 2 s, so the range check is the constraint plus a maximum), default 20 000 ms (valid up to hold 10 s; a hold above 10 s raises the stored window, see the hold-only rule). Handling of a violation:

- A request that carries hold and window and breaks the rule, or a window below twice the stored hold: reject the whole message, nothing changes (like every other invalid value).
- A request or a local change that raises the hold above W / 2 and carries no window: raise the stored W to twice the hold and show it in the status. W is never lowered by the core.

Options: (a) reject everything that breaks the rule; (b) clamp silently on the gate and keep the stored W; (c) raise the stored W on a hold-only change, reject explicit pairs (this design).

- Pros of (c): a hold-only request never fails (the parent just changes the hold); the status tells what is true; the stored value is what the gate uses.
- Cons of (c): a hold change can move W; Undo must carry all three values.
- Pros of (a): simplest to specify. Cons: "hold 15" fails for no visible reason when W was 20.
- Pros of (b): no stored change. Cons: the shown value lies.
- Recommendation: (c). Asked in the map.

### D4: When the count restarts and how big the window can be

The window is cleared when the gate turns quiet and when a talk restarts the hold (`restart_hold`), and its loud time that led to an opening is not used for the next opening because of the clear at quiet. Samples during the loud state add nothing needed. The window is bounded by time (W) and by entries: `MAX_WINDOW_ENTRIES` is 512 (51 s at 10 Hz) and must become 640 or be derived (60 s at 100 ms plus slack), otherwise a window of 60 s silently shrinks. A change of W prunes at the next sample. A unit test covers a 60 s window with 100 ms samples.

- Pros: simple state; no leftover loud time that would open the gate at the first sample.
- Cons: counting restarts when the gate closes, so intermittent crying after an alert depends on C (1 s) rather than the hold, which is intended.
- Recommendation: this one. Asked in the map (restart at quiet).

### D5: Turning quiet, the tail and the claim span stay as they are

The stretch, `RELEASE_MS`, `is_expired` and `on_quiet_sample` keep their meaning: the gate turns quiet 2 s after the last loud sample. Only `has_held` changes. The heartbeat `loud` flag, the audio tail and the claim span therefore end at the same moments as before.

- Pros: a small diff in the alert chain; the earlier rejection of a longer release (`noise-hold-and-audio-tail` D1) stays respected.
- Cons: with 2 s on / 3 s off the gate opens and closes in every pause once alerted (the parent's event stays running; C limits the vibrations to one per 10 s).
- Recommendation: this one.

### D6: Re-report is an early, rate-limited opening with the same event number

While a link's **event window** is open (120 s since the last loud sample of that link's loud gate, reusing `NOISE_EVENT_QUIET_MS`), the gate opens when the loud time (same window, restarted at the last quiet) reaches 1 s instead of the hold. The opening is a continuation: `hub/gate.rs` reuses the link's event number (no new `seq`, no new missed-events entry) and the gate sends a `noise_alert` with a re-report marker. At most one re-report per 10 s per link (a new named constant with the value that `QUIET_RATE_MS` already has; it is not that setting). A held-back sound keeps counting and opens the gate at the first loud sample after the limit.

- Pros: reuses the continuation path and the event numbers; no timers on the platform; boundaries are testable with a fake clock.
- Cons: the audio path follows the gate (the tail opens), so a few seconds of audio leave the baby device although the parent only vibrates (the parent can tap Listen); one more state per link.
- Recommendation: this one.

Discarded: a separate "pre-alert" message type (a new wire path for the same thing); a longer window than 120 s (a fourth number); reporting every short sound (alarm fatigue).

### D7: The parent plays one short vibration for a re-report (owner decision)

`noise_alert` gets an optional `reopen: true` (name to be fixed in the spec step). The parent core, when it has the event running, emits one short vibration effect and nothing else: no audio, no tone, no new full-screen alert, no escalation step. A marker for an unknown event number is treated as a normal alert (fail safe). An older parent ignores the unknown field and treats the message as an ordinary continuation (a short vibration and audio resuming), which is acceptable.

- Pros: matches the owner's "only a short vibration"; a whimper does not play sound at night.
- Cons: a new optional wire field; old parents behave slightly differently.
- Recommendation: this one (owner decision 2026-12-14).

### D8: The claim stays calm through the event window

Today the hub's sound span ends when all gates are quiet, and the next gate opening is "a new sound and rings" for a parent silenced by the other's claim. For a re-report that would ring the calm parent every time. The hub keeps the span alive while any link's event window is open; a sound after every event window has run out is a new sound. A re-report raises no `noise_alert` effect for a link whose alert was silenced by a live claim (its state stays `NoiseAckedElsewhere`), as for a continuing sound. This **supersedes the scenario "A new sound after silence rings"** of `parent-adjusts-sensitivity` for the first 120 s after the last loud sample; that change must be archived first, and its scenario then gets the qualifier in this change's task 5.

- Pros: the owner's "claim stays calm"; the other parent is not woken by every sob.
- Cons: a genuinely new cry within 120 s after the first quiet is "the same event" for the silenced parent; it relies on the vibration of the parent that acknowledged.
- Recommendation: this one. Asked in the map.

### D9: No risky chip and no relation for W

A larger window or a smaller hold only adds alerts; the chip exists to protect against deafness (`is_risky_gate`). The hold-1-s hint ("more alerts") stays. The relation line (more, same, less sensitive) stays threshold and hold; W is shown in the details. A small W is impossible (W >= 2 x hold).

- Pros: no new warning vocabulary; fewer locale keys.
- Cons: the relation line does not say that the other parent has W 10 s and you have 60 s.
- Recommendation: this one. Asked in the map.

### D10: Where the setting lives

Advanced on the baby ("Window", choices 10, 20 (default), 30, 45, 60 s, limited to the values at least twice the hold, exact value kept), and under "More" in the parent's Sensitivity control; web the same with the same testTags (`gate_window_*`). Copy only in `locales/*.json`; no warning keys and one hint line ("Sound adds up within this time"); none of the keys is tagged `critical`.

- Pros: advanced only; the default works for most.
- Cons: users who never open Advanced get the 20 s default; that is the intended default (owner: smaller than 30 s).
- Recommendation: this one. Asked in the map (the list of choices).

### D11: Sequencing and the WIP limit

`docs/backlog.md` "In progress" is full (three changes plus the owner exception for `parent-adjusts-sensitivity`). This change is recorded there as **next, not started**; it begins when `parent-adjusts-sensitivity` is archived (so the protocol message gets `window_ms` once), without a new exception. The documents can be reviewed now and the example map confirmed in parallel.

- Pros: no second protocol revision; no conflicts in `link/config.rs`, `hub/gate.rs`, `protocol/device_status.rs`.
- Cons: the gap stays open for as long as `parent-adjusts-sensitivity` takes.
- Recommendation: this one.

## Risks / Trade-offs

- **False alarms** (D1): a source that is loud 25 % of the time alerts at the defaults (hold 5 s, W 20 s). Levers: hold up, W down to twice the hold, threshold. Accepted by the owner's decision B; recorded in `docs/concept/threat-model.md` (task 8.1). The alert chain's other guards (pause breakthrough, room activity) are unchanged.
- **Buzzing** (D6): the 10 s limit and the 120 s window bound it; a child who cries all night still gets a vibration about every 10 s of loud-quiet cycles. If this is too much, raise the limit in a later change.
- **Existing traces and vectors change** (bless, review by hand), and `Talking with natural pauses`, `Occasional knocks`, `Crying after a long noisy background` need new values (this change's modified requirement).
- **Mutation testing:** the new boundaries (W at twice the hold, 119.9 s and 120.0 s, 10.0 s, 1.0 s) are listed in the tasks so `just mutants` has tests that kill them.
- **Old devices:** an old baby ignores the window and keeps the old rule; an old parent ignores the re-report marker (D7).

## Discarded alternatives

- **Release equal to hold** (a longer close delay): rejected before in `noise-hold-and-audio-tail` D1 and in the analysis; two knocks within 5 s would add up to an alarm, Quiet would come later and the heartbeat, the claim span and the audio length would change for every user.
- **A leaky bucket instead of a window** (a counter that fills while loud and drains while quiet): needs no buffer, but there is no hard W to explain and the duty-cycle figure (25 % at the defaults) becomes a rate pair; rejected for explainability.
- **The window replaces the half-coverage rule** (one rule, simpler to explain and test): rejected by the coordinator because it delays 2 s on / 1.5 s off from 5.0 s to 8.0 s.
- **A fixed W (no setting):** simplest, but one value cannot fit a fan and a quiet child; the owner asked for an adjustable value.
- **Default W 30 s** (first draft): a source that is loud 17 % of the time (5 s in 30 s) would alert. Rejected by the owner on 2026-12-14 for a smaller default, because of fewer false alarms from a fan or a TV; 20 s (25 %) is the coordinator's pick, not an exact owner number. Intermittent crying still alerts: 2 s on / 3 s off opens at 10.9 s at W 20 s as at 30 s.
- **W below twice the hold:** a window shorter than twice the hold asks for more than 50 % loud time, which is stricter than today's rule and would make alerts rarer, against the goal; the constraint costs nothing.
