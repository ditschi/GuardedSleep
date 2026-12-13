# Design

## Context

- The gate takes RMS samples (about 10 Hz) and never sees PCM. Parameters: threshold, hold (the core accepts 1 to 15 s, `MIN_NOISE_HOLD_MS`/`MAX_NOISE_HOLD_MS`), and the constant release of 2 s (`RELEASE_MS`, `noise/mod.rs`), which ends the noisy stretch and turns the gate quiet.
- `link/audio.rs`: `GateChange::Loud` sets `noise_streaming` and `apply_mic` opens the path; `Quiet` clears it. The path is open iff (`parent_listen || noise_streaming || probing`) and the link is verified.
- The UI offers hold 3/5/10/15 s. Settings are on the baby device only; `DeviceStatus` carries the threshold, not the hold.
- One shared gate serves a hub baby (`hub/gate.rs`).

## Goals / Non-Goals

**Goals:**

- Hold choices 1 and 2 s on both baby clients.
- A user-set audio tail with a floor of 5 s and a hard cap, owned by the core.
- No missed or delayed alert; no change to the parent.

**Non-Goals:**

- A stirring pre-stage, preset, test mode, pre-roll, morning log, time profiles, shift handover: `IDEA` entries in `docs/backlog.md`.
- A hold below 1 s or a peak trigger for single short sounds.

## Decisions

### D1: The tail is a separate timer, not a longer release

Definition: the path stays open until the last loud sample plus max(tail, 2 s release). Below 2 s the gate's release already holds the path, so the tail adds time only above 2 s.

`RELEASE_MS` stays 2 s. A new field `tail_until` on the baby audio state is set to `now + tail` by every loud sample while the gate is loud or the tail runs. `apply_mic` opens the path while `now < tail_until`. The `Link`'s timer queue gets one more deadline.

- Pros: the gate, the noisy stretch, room activity (60 s window), noise events and the 120 s event lifecycle are untouched; the alert chain is byte-identical.
- Cons: one more deadline in the link's timer logic and one more clause in the "path open" predicate.
- Recommendation: this one.

### D2: The tail starts only behind a loud gate

A sample at or above the threshold restarts the tail only while the gate is loud or a tail runs. A sound that never passes the hold time opens nothing.

- Pros: a quiet night still sends no RTP (spec "Quiet night"); a cough under 1 s causes no audio; the attach/detach churn is bounded by real alerts.
- Cons: a first whimper before the gate fires is not heard (that is the pre-roll or "stirring" `IDEA`).
- Recommendation: this one (an open question in the example map).

### D3: Cap of 3 minutes behind a quiet gate

The tail may hold the path open at most 3 minutes after the gate turned quiet. A gate that turns loud again clears the count; a loud gate is never cut.

- Pros: bounds audio that no alert is behind (a forgotten, dripping tap with 60 s tail would otherwise stream all night over TURN); the parent can continue with Listen.
- Cons: a child that whimpers sparsely for 10 min is heard for 3 min after the last gate loud; but any sound that lasts the hold time raises a fresh alert.
- Recommendation: 3 min (to confirm).

### D4: Choices 2/5/10/15/30/60 s, default 15 s

15 s covers a typical pause between whimpers and costs about 0.1 MB per event on TURN; 60 s is the long option for light sleepers. The floor of 2 s is the owner's (2026-12-13, changed from 5 s) and is the gate's release: the effective end is the last loud sample plus max(setting, 2 s), because the gate keeps `noise_streaming` for 2 s anyway (`gate.rs:155-158`, `stretch.rs:222-224`, `audio.rs:69-72`). So "short" (2 s) is today's behaviour and a 1 s choice would silently behave like 2 s; it is not offered. The core accepts 2 to 60 s and rejects other values like out-of-range holds; the clients raise stored values to 2 s. Inside those ranges nothing is prohibited: risky values show a hint (hold 1 s: "more alerts"; each loud phase after a quiet gate is a full alarm, and the first second of a short sound is never streamed).

- Pros: a short list that matches the hold's style; the default is on the low side of the analysis (15 to 30 s).
- Cons: the default is a guess until field tests.
- Recommendation: as proposed (to confirm).

### D5: Not synced to the parent

Remote setting from the parent is a separate follow-up change (`parent-adjusts-sensitivity`, being drafted), so this decision holds for this change only. The tail is a baby-side setting; nothing in `DeviceStatus` or the data messages changes, so no vectors or protocol snapshots change. The hold is not synced either.

### D5a: Per-link settings later (`parent-adjusts-sensitivity`)

The owner decided per-parent alert settings (follow-up `parent-adjusts-sensitivity`, way A: one gate and tail per parent link on the baby). The baby's own hold and tail setting then becomes the default for newly paired parents. This change keeps one baby-side setting; the follow-up splits it per link. So the tail state (`tail_until`, the cap start, the configured tail) is kept as one small struct next to the gate state, not scattered over the link, so it can move into a per-link record later. Nothing per link is built now.

### D6: The 800 ms default of `LinkConfig`

`noise_hold_ms: 800` in `link/config.rs` is below `MIN_NOISE_HOLD_MS` (1000 ms). Finding: it is **not effective in a product**. `LinkConfigFactory.kt` (Android) always sets `noiseHoldMs` from the user's `holdSeconds` (or a debug knob), and `apps/web/src/lib/platform/link-config.ts` sets `noise_hold_ms: gate.hold_ms`, so both clients overwrite it. `build.rs` passes the config hold to the initial gate without a range check (`validate()` checks only the threshold), so the value is live wherever a caller keeps the default: only tests, the simulation (the recorded traces carry 800) and harnesses. Only a later `SetNoiseGate` is range-checked. Recommendation: in slice 1 set the default to 5 000 ms (the product default) and bless the sim traces again, reviewing the diff by hand. A range check in `validate()` is not added: many tests and vectors set 300 ms on purpose and the clients already send valid values.

## Safety argument

- **No missed alert.** The alert comes from `GateChange::Loud`, which the tail never touches. The tail only adds open-path time after a loud gate; every input that opens the path today still opens it. The new hold choices 1 and 2 s only make the gate turn loud earlier or on shorter sounds, never later. The default hold stays 5 s.
- **Property to test:** for any sample sequence, the gate changes and `noise_alert` messages are identical for every tail setting, and the path is open exactly until the last loud sample plus max(tail, 2 s); the path is open iff gate loud or tail running or listen or probe, with the link verified.
- **Failure behaviour:** a stuck tail cannot outlive the cap; a mic failure still shows `mic_silent` as today because the gate path is unchanged.
- **Alarm fatigue.** Hold 1 s raises more alerts (each alert is the full chain). The default stays 5 s; the setting list is the user's choice. No new alert type.

## Effect on server and TURN

- Signaling server: none. Noise events and the tail are DataChannel and media concerns; no new signaling.
- TURN (only when no direct ICE pair exists): Opus mono 24 kbit/s is about 0.45 MB per minute through the relay in plus out. A 15 s tail costs about 0.11 MB per event; 60 s about 0.45 MB; the cap bounds tail audio to 3 min, about 1.4 MB per episode. On the same Wi-Fi the server sees nothing.
- Battery on the baby: the radio stays awake for the tail time; capture and RMS run constantly already.

## Discarded alternatives

### A fixed tail (not a setting)

- Pros: simplest; nothing to translate or store; the analysis recommended it.
- Cons: the owner wants to change it while awake, like threshold and hold; a fixed value is wrong for both a light sleeper and a data-metered relay.
- Verdict: discarded by the owner decision of 2026-12-13.

### A tail derived from the hold window

- Pros: no extra setting.
- Cons: a short hold would give a short tail, the opposite of what a user wanting early sounds needs; it couples two unrelated ideas.
- Verdict: discarded.

### Longer gate release instead of a tail

- Pros: no new timer.
- Cons: `RELEASE_MS` also ends the noisy stretch, activity and the loud state; a 15 s release would delay "quiet", change event timing and the hold coverage counting, and touch the alert chain.
- Verdict: discarded; gate release and audio tail stay separate.

### Tail behind every loud sample, also without a loud gate

- Pros: hears whimpers before the gate fires.
- Cons: breaks "Quiet night" (RTP on any sound), more churn; this is the early-sounds stage and belongs to a later change.
- Verdict: discarded for now (backlog `IDEA`).

## Risks / Trade-offs

- A default tail of 15 s adds audio and radio time per alert; bounded by D3.
- Hold 1 s raises false alarms in noisy homes; field data decides any change of default.
- Changing the `LinkConfig` default (D6) changes recorded traces; they are blessed and reviewed by hand.
- The settings storage on Android (Keystore/DataStore) needs a migration-free new key with a default; old installs read 15 s.
