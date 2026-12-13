# Proposal

## Why

The noise threshold and the hold time can be set only on the baby device. A parent who hears too many alerts from a fan, or too few from a quiet child, has to walk into the nursery and use the baby device. Two parents also want different alerts: one at the first sounds, the other only on real crying (backlog `IDEA`, ADR-018 scope tier T2: "remote sensitivity change"; `docs/technical/alpha-ux-flows.md` option B).

Owner decisions, 2026-12-13 (chat):

1. While monitoring, a parent device may change its noise threshold and hold time on the baby remotely, on Android and web. The audio tail joins later, so the message must be extensible.
2. No extra limits. The parent gets the same ranges as the local setting, including making its own alerts less sensitive. Risky values get a warning, never a prohibition.
3. **Way A, per-parent alert settings:** each parent link on the baby has its own gate and its own tail on the same levels. A parent gets alerts and audio only from its own gate. The baby's own setting is the default for new parents, with "Reset all parents". One acknowledgement still ends the other parent's open alert for the same sound. Each parent sees the other's setting read-only. Free values; presets stay an `IDEA`.
4. There is no lock switch on the baby. The baby shows a per-parent line "changed from the parent device: old → new".
5. A remote change persists like a local one, per pairing.
6. The control is a "Sensitivity" button next to the level meter, with a one-step undo.

## Security review required before apply

**This change alters the security model:** a parent device gains a remote control surface over its own detection on the baby (talk-back settings stay baby-only), and the hub gains per-link gates. Round 1 of the Critical Reviewer and Security Architect covered the earlier shared-gate draft; round 2 of the Critical Reviewer covered the way A rework (hub gates, claim, calm-parent risk). Both are answered in `design.md`, "Review responses".

## Sequence

Build this change **after, and stacked on the branches of, `noise-hold-and-audio-tail`** (PR #339; both touch `link/config.rs` and `hub/mod.rs`), which keeps one baby hold and tail; this change then splits hold and tail per link (superseding its D5 and its scenario "Several parents share one tail"; its tail rules apply per link) and carries them in the message; the tail joins the message in a follow-up that only extends the message and the status. Owner exception to the WIP limit, 2026-12-13 (`docs/backlog.md`).

## What Changes

- **Per-link gates in the hub:** one `NoiseGate` per link on the shared samples, with its own threshold, hold and tail; per-link `noise_alert`, microphone path and audio (audio ends at the last loud sample plus the longer of the 2 s release and the link's tail; the hold only sets when the alert comes). Event numbers are per link per loud episode; links are correlated only through the claim, which the hub stores and replays to a gate that opens while it lives; the acknowledgement result says whether another parent was alerted; the missed-events log is per link.
- **A new parent → baby DataChannel message** `set_noise_gate` with optional `threshold` and `hold_ms` (at least one; absent means unchanged), applied to the sender's link only, validated by the same range checks as the local input. No new range.
- **Trust:** a neutral core predicate per message and per link against live state, after the proof gate; the envelope decoder rejects the type structurally; web parents hold a pin like Android parents.
- **`DeviceStatus`** gains the link's hold time and the other parent's relation (more, same, less sensitive; no values). "Applied" means every present field equals the status; an absent hold is unknown; a no-op request is answered with a status flush.
- **Parent monitoring screen:** a "Sensitivity" button for this device beside the level meter with a persistent warning chip while the value is risky, the statement that this device alerts by its own setting, the other parent's relation, pending and failed states, and a core-owned one-step Undo.
- **Baby:** its setting is the default for parents without their own; "Reset all parents"; one line per parent and a persistent "Own setting" chip per deviating parent; values persisted per pairing and deleted when a parent is forgotten.
- **Rate limit:** 1 000 ms on the parent, 750 ms per link on the baby.
- A change fires no alert. Talk-back stays baby-only.

Out of scope: the audio tail itself (follow-up), presets, any other remote setting, a lock switch, confirmation on the baby, tighter clamps, a new range, changes through a mailbox, parent-side gates.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `audio-monitoring`: MODIFIED "Sensitivity settings" (the baby's setting is the default; the hold is how long a sound must last); new requirements for per-parent alert settings, audio of a link, event numbers per link correlated by the claim, the remote change and its confirmation, seeing the other's setting, baby default and reset, the baby's persistent chips, no alert, the parent control and undo.
- `link-supervision`: new requirements for the wire message, trust and scope, per-link gates in the hub and the rate limit.
- `device-setup`: MODIFIED "Settings in Basic and Advanced" (baby default and reset, parent has no sensitivity row) and new "Sensitivity on the parent monitoring screen".

## Impact

- Core: `crates/guardedsleep-core` (`hub/mod.rs` and `hub/gate.rs` per-link gates and the stored claim, `hub/log.rs` per-link log, `link/hub_gate.rs`, `link/config.rs`, `link/input.rs` parent input, `link/audio.rs` with a `source` parameter, `link/peer_messages.rs`, `protocol/data` parse and encode, `protocol/device_status.rs`), the `ffi` (`remote_types.rs`) and `wasm` façades and their `api.txt` snapshots (`NoiseGateChanged` carries a link id), generated TS types, golden and negative vectors, sim scenarios and traces.
- Android: `ui-contract` models, `platform` (`ParentModel`, `AppController`, per-pairing settings store), `app` UI. Web: `contract/models.ts`, `parent-model.ts`, `baby-model.ts`, `ParentMonitorScreen.svelte`. `locales/*.json`.
- Docs: `docs/concept/threat-model.md` (sections 1, 3.6, 3.8, 3.9, 4, 5, 6, the security-review-alpha row, and the calm-parent residual risk), AGENTS.md §7 and §9.
- No signaling server change, no new dependency.
