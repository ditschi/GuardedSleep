# Proposal

## Why

Owner request (2026-11-11): parents alternate nights and both want to monitor at the same time when both are at home, so one baby unit serves two parent units. Re-based on `main` and shrunk by the owner on 2026-12-06: named connections, saved lists and their screens now belong to `manage-saved-connections` and `baby-hub-five-parents`; this change keeps the core of multi-parent monitoring.

Today (built) is 1 baby unit plus 1 parent unit. Multi-parent changes a prior decision (ADR-018 deferred it) and the baby unit's security model (several trusted parents), so the Critical Review Gate applies; the review is in design.md section 9.

## What Changes

- **One pairing per parent device.** Each is an ordinary pairing with its own PSK, room, pin and invite; protocol, crypto and relay stay unchanged (`SIGNALING_MAX_PARENTS` stays 1).
- **Baby hub in the core.** A sans-IO `BabyHub` owns the baby's parent links (at most 2 connected) and the rules between them: join window, grace period, last parent never dropped, release without stop notice plus a probe for links trusted in this session, `reopen_join`, resume after process death.
- **Shared noise gate and alert log** with per-session event ids and missed events for a rejoining parent.
- **One microphone, one track per link**; audio enabled per link.
- **Shared noise acknowledgment** (`noise_ack` to `noise_acked_elsewhere`), never for connection alarms, tests or Pause.
- **Other-parent line** on the parent, parent count on the baby's touch-wake; typed `needs_pair_again`.
- Protocol v3 additive messages with vectors and traces, multi-record pairing store plumbing, LAN admission key per pairing, web parent display, i18n, simulation scenarios, a three-device gate scenario.
- **Removed from this change** (owned elsewhere): named connections, saved list per role (cap 2), default connection, per-session choice, "Add parent device", Settings -> Connections, the TURN cap.
- Out of scope: more than 2 connected parents, join requests without a QR scan, a web baby unit with two parents.

## Capabilities

### New Capabilities

### Modified Capabilities

- `pairing`: "One baby unit and one parent unit" (second parent only through its own pairing), "One stored pairing per role".
- `link-supervision`: baby hub, released link, join window, grace, rejoin, shared gate; MODIFIED "Never give up while monitoring", "Deliberate stop is not an outage", "Process death", "Supervision lives only in the core Link".
- `audio-monitoring`: audio per parent link; MODIFIED "Audio only on demand".
- `parent-alerts`: shared noise acknowledgment.
- `connection-status`: other-parent status, pair again, parent count on touch-wake.

## Overlapping changes

Deltas are written against the current `openspec/specs/`; this change does not wait for `quiet-link-no-rtp`, `add-offline-lan` or `add-talk-back` to archive.

Intended archive order: (1) `add-talk-back`, `quiet-link-no-rtp`, `add-offline-lan` as they are ready, in any order; (2) **`multi-parent-pairings`**; (3) `baby-hub-five-parents`; (4) `manage-saved-connections`. Which changes adapt:

- `baby-hub-five-parents` MODIFIES "Baby hub", "Join window", "Released link", "Parent grace period" and "Rejoin limits" that this change ADDs: it archives after this one. Its MODIFIED "Saved pairings and connection names" no longer exists anywhere (dropped here): it becomes ADDED there. It owns the TURN cap (16) and the places rules.
- `manage-saved-connections` MODIFIES "Saved pairings and connection names" (and device-setup requirements that did not reach `main`): convert to ADDED where the requirement is not on `main` when it archives.
- `add-offline-lan` adapts its listener delta: one admission key per held parent pairing.
- `add-talk-back` keeps the per-parent talk-back switch in Basic settings; its "Supervision lives only in the core Link" and "Audio only on demand" edits, if any, must merge with the MODIFIED copies here (whichever archives second re-copies current text).
- `quiet-link-no-rtp` keeps its per-sender detach; the slice "Android" uses it per track.
- `quiet-until-first-connection` and `simplify-navigation` touch the same status and Home texts: the parent-count and other-parent lines follow their wording when they land.

## Impact

`crates/guardedsleep-core` (hub, additive v3 messages, vectors, traces), `crates/guardedsleep-ffi` and `-wasm` (API snapshots), `crates/guardedsleep-sim`, `apps/android` (multi-record store, one media engine with a track per link, runners under one hub), `apps/web` (parent display), `locales/*.json`, emulator gate, `AGENTS.md` section 9 row, `docs/backlog.md`.
