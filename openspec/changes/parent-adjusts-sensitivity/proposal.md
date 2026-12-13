# Proposal

## Why

The noise threshold and the hold time can be set only on the baby device. A parent who hears too many alerts from a fan, or too few from a quiet child, has to walk into the nursery, wake the room and use the baby device. The parent already sees the last minute of sound against the threshold line, so the parent knows what to change but cannot change it (backlog `IDEA`, ADR-018 scope tier T2: "remote sensitivity change"; `docs/technical/alpha-ux-flows.md` option B).

Owner decisions, 2026-12-13 (chat):

1. While monitoring, a parent device may change the baby device's noise threshold and hold time remotely, on Android and web from the start. The audio tail joins later, so the message must be extensible.
2. No extra limits for remote changes. The parent gets the same ranges as the local setting, including making the baby less sensitive. Risky values get a warning, never a prohibition: whoever reaches the settings is trusted to configure sensibly.
3. Both connected parents may change. The last write wins and the other parent sees the new values through `DeviceStatus`, which gains the hold time (and later the tail).
4. There is no lock switch on the baby. The baby screen shows a line "changed from the parent device: old → new".
5. A remote change persists like a local one.
6. The control sits on the parent monitoring screen: a "Sensitivity" button next to the level meter with its threshold line, plus a one-step undo.

## Security review required before apply

**This change alters the security model:** a parent device gains a new remote control surface over the baby device's detection, which today is baby-only (and, for talk-back, explicitly "no message from a parent SHALL change them"). The Critical Reviewer and the Security Architect reviews are mandatory before `/openspec-apply-change` (AGENTS.md §6, Critical Review Gate); the originator answers every `CRITICAL` and `IMPORTANT` finding. The perspectives applied so far (Product Owner, Technical Architect, UX) are in `design.md`.

## Sequence

Build this change **after `noise-hold-and-audio-tail`**: that change sets the hold choices (1 to 15 s) and adds the audio tail as a baby-only setting with explicitly no protocol change. This change then adds the remote message and carries the hold; the tail joins the message in a follow-up that only extends the message and the status (the message is built for it, `design.md` D1). Owner exception to the WIP limit, 2026-12-13 (`docs/backlog.md`).

## What Changes

- **A new parent → baby DataChannel message** (`set_noise_gate` with optional `threshold` and `hold_ms`, at least one; absent means unchanged; the audio tail joins as another optional field). The baby core validates it with the same range checks as the local `SetNoiseGate` input and applies it as the same gate input. No new range, no clamp.
- **Trust.** A neutral core predicate, evaluated per message and per link against live state (current attempt, verified, alive, parent in the current pin set, proof passed on this attempt), after the proof gate; the envelope decoder rejects the type structurally, so no mailbox carries it. Web parents hold a pin like Android parents; an unpinned legacy parent sees a disabled button with a reason.
- **`DeviceStatus` gains the hold time, a wrapping change counter and `gate_changed_by` (`local`|`parent`)**. "Applied" means every present field equals the status; an absent hold means unknown. A no-op request is answered with a status flush.
- **Pending and failed on the parent**, like `QuietRequest`: a request not confirmed within the core's 11 s window is shown as failed. The parent core and the baby both rate limit.
- **Parent monitoring screen:** a "Sensitivity" button beside the level meter opens a control for threshold and hold with a live preview against the sound strip, a warning for risky values, and a one-step "Undo" that is offered only while the baby still shows the values this parent set.
- **Baby screen:** one line "Changed from the parent device: {old} → {new}". No switch to lock it.
- **Hub:** the receiving link hands the change to the hub as an action; the hub sets the shared gate with the writing link's parameters and gives them to every link; the last write in tick order wins. The first core slice is a red two-parent test.
- **Visibility is the control:** the other parent sees a persistent banner when the counter moves without its own request, one ordinary notification for a risky result, and a risky chip from status on every parent; the baby persists the source and previous values until a local touch.
- **Undo** is a core input: a plain re-request whose precondition (status equals what this parent set, at most 10 minutes) the core checks.
- **Rate limit:** 1 000 ms on the parent, 750 ms per link on the baby.
- **Persistence:** like a local change (Android store; the web baby keeps its session memory behaviour).
- **Talk-back unchanged:** the rule that no parent message changes the talk-back settings stays as it is. The new rule is stated next to it (`design.md` D4).
- A change fires no alert and is not an alert.

Out of scope: the audio tail in the message (follow-up), alert profile or any other remote setting, a lock switch, confirmation on the baby, tighter remote clamps, a new range, changes through a mailbox, per-parent permissions.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `audio-monitoring`: MODIFIED "Sensitivity settings" (a parent may set the same values remotely; D5 of `noise-hold-and-audio-tail` is superseded for the hold when this lands); new requirements for the remote change, confirmation, two parents, other-parent visibility, no alert, the baby notice, the parent control and undo.
- `link-supervision`: new requirements for the wire message, trust and scope, the hub path and the rate limit.
- `device-setup`: MODIFIED "Settings in Basic and Advanced" (parent has no sensitivity row) and new "Sensitivity on the parent monitoring screen".

## Impact

- Core: `crates/guardedsleep-core` (`protocol/data` parse and encode, `protocol/device_status.rs`, `link/input.rs`, `link/audio.rs`, `link/peer_messages.rs`, `hub/gate.rs`, a parent input like `RequestQuiet`), the `ffi` (`remote_types.rs`) and `wasm` façades and their `api.txt` snapshots, the generated TS types, golden and negative vectors, sim scenarios and trace vectors.
- Android: `ui-contract` models (`ParentMonitorState`, `BabyMonitorState`), `platform` (`ParentModel`, `AppController`, settings store), `app` UI. Web: `contract/models.ts`, `parent-model.ts`, `baby-model.ts`, `ParentMonitorScreen.svelte`. `locales/*.json` (en master, then generated).
- No signaling server change, no new dependency.
- Docs: `docs/concept/threat-model.md` (sections 1, 3.6, 3.8, 3.9, 4, 5, 6 and the security-review-alpha row), AGENTS.md §7 and §9.
