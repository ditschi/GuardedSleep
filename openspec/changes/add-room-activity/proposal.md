# Proposal

## Why

The parent hears only about sustained noise: the noise gate fires after the hold time (default 5 s). A child who is awake, plays quietly or walks around the room makes many short sounds that never reach the hold time, so the parent screen keeps saying "All quiet since …". Parents want to see that the room is active without being alarmed by it. Short knocks against the cot must still stay invisible. (Owner request, 2026-12-02, from the `complete-scenarios-link-supervision` audit, rule R30, option B.)

## What Changes

- The baby core measures how much of the last 60 s was loud, using the noise-gate threshold. The room is active while at least 6 s of the last 60 s were loud.
- The baby heartbeat carries an optional `active: true` field while the room is active (absent means false; the protocol version stays).
- The parent core passes it on in `PeerHeartbeat{active}`. A lost link means not active.
- The parent screen on Android and web shows a calm line "Activity in the room since {time}" instead of "All quiet since {time}": no sound, no vibration, no notification, no safety colours. A running noise alert takes precedence.
- Activity never starts an escalation, never extends a noise event and is not part of the missed-events report.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `audio-monitoring`: new requirements "Room activity measure", "Room activity transport", "Room activity is calm" and "Room activity line"; "Parent monitoring screen" hides "All quiet since" while the activity line is shown.

## Impact

- Core: `crates/guardedsleep-core/src/noise` (activity window), `link/audio.rs`, `link/peer_messages.rs`, `link/event.rs`, `protocol` (heartbeat field, vectors).
- Bindings: `PeerHeartbeat` gains a field; `api.txt` snapshots and `core.d.ts` change.
- Android: `ParentModel.kt`, `UiContract.kt`, `StatusModel.kt`, parent monitor UI, acceptance DSL and glossary.
- Web: `parent-model.ts`, `parent-view.ts`, `models.ts`, monitoring screen.
- Locales: one new key `roomActiveSince`, not critical.
- No new dependencies.
