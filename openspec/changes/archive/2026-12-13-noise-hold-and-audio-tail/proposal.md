# Proposal

## Why

Parents want to hear a child stirring before it cries hard, and to keep hearing the room for a while after a sound. Two limits get in the way today:

- The shortest noise hold the user can choose is 3 s, although the core already accepts 1 s.
- Audio stops 2 s after the last loud sample (`RELEASE_MS`), which also ends the noisy stretch. A child who whimpers, pauses for 5 s and whimpers again is heard in pieces, and each piece costs a full attach and detach of the audio sender.

Owner decisions, 2026-12-13 (chat). The analysis is slices 1 and 1b of the "early sounds" analysis.

## What Changes

- The hold choices on the baby device become 1, 2, 3, 5, 10 and 15 s (default stays 5 s). No core change: the core accepts 1 to 15 s.
- A new **audio tail** setting on the baby device, next to threshold and hold: how long audio keeps streaming after the last loud sample. Each new loud sample restarts it. Proposed (to confirm): choices 2 ("short"), 5, 10, 15, 30 and 60 s, default 15 s. Audio ends at the last loud sample plus the longer of the tail and the gate's 2 s release, so 2 s equals today's behaviour. No value is forbidden inside the core's ranges; risky ones show a hint (hold 1 s: "more alerts").
- A hard **cap** on audio that no alert is behind: tail audio ends at most 3 min (to confirm) after the gate was last loud, however often sounds restart the tail.
- The gate's release (2 s) and the noisy-stretch end stay as they are. The tail is a separate, additive timer in the core that only keeps the microphone path open.
- Out of scope, recorded in `docs/backlog.md` as `IDEA`: the soft "stirring" pre-stage, an early/late preset with test mode, pre-roll, morning log, time profiles, shift handover.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `audio-monitoring`: "Sensitivity settings" (hold choices, new tail setting), "Audio only on demand" (audio also during the tail, with the cap), and a new requirement "Audio tail".
- `device-setup`: "Settings in Basic and Advanced" lists the tail next to threshold and hold.

## Impact

- Core: `crates/guardedsleep-core` (`link/audio.rs`, `link/constants.rs`, the baby settings input and `LinkConfig`), the `ffi` and `wasm` facades and their `api.txt` snapshots, the generated TS types, sim scenarios and trace vectors.
- Android: baby settings (`ui-contract` model, `app` UI, `platform` settings store and `LinkConfigFactory`). Web: baby settings store and UI. `locales/*.json` (en master, then the generated locales).
- No protocol message changes (the parent never learns the tail), no server change. The effect on TURN is in `design.md`.
