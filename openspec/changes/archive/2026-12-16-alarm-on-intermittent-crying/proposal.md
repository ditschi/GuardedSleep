# Proposal

## Why

Measured in the real core (`crates/guardedsleep-core/src/noise/`, probe tests on branch `test/intermittent-cry-probe`): a pause of 2 s or more ends the noisy stretch and clears the counted history (`RELEASE_MS` 2 000). A child who cries 2 s on and 3 s off never alerts at the default hold of 5 s, nor at 3 s or 2 s; only hold 1 s would. After an alert, a short new cry that comes after a pause of more than 2 s reports nothing at all: no gate opening, no stream, no `noise_alert`, although the parent's event rule (120 s) would treat it as a continuation. The calm "room activity" line is the only trace. Intermittent crying is common (settling, hiccuping sobs, waking and falling back), and a missed alarm is the worst failure.

Owner decision, 2026-12-14 (chat): **B + C**.

- **B, sliding window.** The baby sums the loud time within the last W seconds and alerts when the sum reaches the hold. W defaults to 20 s (owner: smaller default; coordinator pick) and is adjustable (advanced).
- **C, re-report after an alert.** Within 2 minutes after an alert (the parent's existing 120 s event rule, no new number), about 1 s of loud sound gives a short vibration in the same event number (a continuation; the claim stays calm; at most one per 30 s per link). Owner, 2026-12-14: **only a short vibration**, no audio on the parent speaker and no new full-screen alert. Coordinator decision (review C1): it stays short only below the hold; when the loud time since the gate turned quiet reaches the hold, it is a normal full alarm that rings every parent.

## Sequence

Build this change **after `parent-adjusts-sensitivity` is archived** (it is in slice 11 of 13 and owns the per-parent gate values, the request message and the status): the protocol message then gets the window field once, and the per-link event numbers and the claim that C touches exist in `main`. This change is **next** in `docs/backlog.md` ("In progress"); it starts when one of the three places frees up, or on an owner exception to the WIP limit. The proposal, map and design may be reviewed now.

## What Changes

- **Core gate:** the opening rule "stretch lasted the hold and loud samples cover half of the last hold time" is extended: the gate also turns loud when "the loud time within the last W seconds reaches the hold" (union with the old rule, so nothing alerts later than today). Loud time that led to an opening is not counted again; the count restarts when the gate turns quiet or a talk restarts the hold. The rule for turning quiet (2 s without a loud sample), the audio tail and the claim span are unchanged.
- **W is a third gate value** next to threshold and hold: default 20 000 ms, range 2 000 to 60 000 ms, and always at least twice the hold. Per link like the hold, part of the per-parent gates, of the request `set_noise_gate` (optional `window_ms`) and of `DeviceStatus` (`noise_window_ms`). An older baby (no field) shows no window setting and keeps the old rule only; a request may omit the field.
- **Re-report:** after an alert, while 120 s have not passed since that link's last loud sample, the gate opens again after 1 s of loud time, as a continuation with the **same event number**, at most once per 30 s per link (at most 4 per event window). The parent plays one short vibration and nothing else; a web parent shows a visible cue. When the loud time since the gate turned quiet reaches the hold, the baby sends a normal full alarm that rings every parent, also one silenced by the other's claim (a short re-report keeps a silenced parent calm). Only the baby decides what is a re-report.
- **UI:** the window is an advanced setting on the baby and in the parent's Sensitivity control; no warning chip (a larger window only adds alerts).
- Out of scope: the release time, the audio tail, the parent event length (120 s), the claim lifetime (180 s), the room-activity line, the pause breakthrough rule, presets, a sensitivity "relation" that includes W, video, on-device sound classification.

**Behaviour change for existing installs:** with the default W of 20 s every baby device now alerts on sound that adds up to the hold within 20 s (about 25 % of the time at hold 5 s), and a continuous cry opens 100 ms earlier than today (4.9 s instead of 5.0 s), so the golden traces change. That is the owner's decision; the cost (more false alarms from a fan or a TV) is in `design.md` D1 and the example map.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `audio-monitoring`: MODIFIED "Local noise detection" (scenarios that assumed a half-coverage rule) and "Noise gate turns loud" (the window rule); new requirements for the loud-time window, the window setting and the re-report after an alert.
- `link-supervision`: new requirement for `window_ms` in the remote message and `noise_window_ms` in the status, with the old-device rules, and for the re-report marker on `noise_alert`.
- `device-setup`: new requirement for the window setting on the baby (Advanced) and in the parent's Sensitivity control.
- `parent-alerts`: new requirement for the re-report on the parent (one short vibration, same event, no audio, no new alert).

## Impact

- Core: `crates/guardedsleep-core` (`noise/gate.rs`, `noise/window.rs`, `noise/stretch.rs`, `noise/mod.rs` constants and the window bound, `link/config.rs`, `link/audio.rs`, `hub/gate.rs` event allocation and sound span, `hub/claim.rs`, `link/peer_messages.rs` and `protocol/data` for `window_ms` and the re-report marker, `protocol/device_status.rs`, `link/noise_event.rs` on the parent), the `ffi` and `wasm` façades and their `api.txt` snapshots, generated TS types, golden and negative vectors, sim scenarios and traces (bless, review by hand), mutants on core.
- Android: `ui-contract`, `platform` (per-pairing store gains the window), `app` (Advanced row, Sensitivity control). Web: `contract/models.ts`, models, `ParentMonitorScreen.svelte`, the Advanced settings. `locales/*.json`.
- Docs: `docs/concept/threat-model.md` (alarm availability, false-alarm cost), glossary `openspec/glossary/audio-monitoring.md`.
- No signaling server change, no new dependency, two new numbers (1 s for a re-report and the 30 s gap; 120 s and 2 s exist).
- **Role review:** the change alters a core safety rule (the noise gate), so the Critical Reviewer is mandatory before apply (AGENTS.md §6); task 0.3.
