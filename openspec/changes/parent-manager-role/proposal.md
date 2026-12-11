# Proposal

## Why

Owner follow-up, 2026-12-11: the baby device can give parent devices the permission to manage it, so that such a parent can remove other parent devices that cannot manage themselves, with good UX. The owner then narrowed it in chat (same day): a removal is allowed only for a parent device that is not connected right now ("not currently monitoring", which removes the silent-removal problem), a removed device removes the baby from its own list with an info card and a notification, and the saved-device count is not a technical problem, so the saved limit should be lifted.

This change therefore does three things: it adds the manager role and the removal of an offline parent device; it lifts the saved-parent limit on a baby unit from 5 to 10 (numbers in design.md, "Per-saved-pairing cost"); and the manager role becomes the single permission that also gates `parent-invites-parent` (owner, same day: only managers may invite). The connected limit stays: at most 2 parent devices connected, otherwise "places full".

Second change, stacked under `parent-invites-parent` in PR #297; this one is built first.

## What Changes

- **Manager permission per saved parent**, granted and revoked only on the baby device, as a "May manage this baby device" switch in its parent list. Default: the first parent saved on a baby unit whose saved parent list is empty. Stored encrypted with the pairing, never sent to other peers.
- **A connected, unlocked manager can remove a saved parent device that is a non-manager and not connected** (and not in its grace after a drop). The baby core decides over the trusted DataChannel; the platform only relays. A removal ends no running session, alert, claim or talk-back, because the target is by definition offline.
- **A bounded tombstone on the baby unit** (at most 30 days, until delivered, at most 10): it only answers "removed" to the removed device's next attempt, authenticated by the existing pairing proof path and the existing places-full tag (no new key derivation). The removed device deletes that baby from its own list, shows an info card and, if its app is running, one audible-once notification. If the baby unit is never reached, the device shows a calm "Can't reach the baby device" after 24 hours, never an alarm.
- **Unlocked only** (call-time check, secure lock required), one confirmation dialog ("cannot be undone"), persistent notices for everyone else, and **one shared per-night budget of 3 manage actions** (removals plus invites).
- **Saved parent devices on a baby unit: 10 instead of 5**, with the hub opening links in waves of at most 5 in the join window (per-IP relay limits).
- **Cut** (owner, same day, option B): the management-only session after "places full". A manager must be connected to manage. Question 4 (remove a connected parent during an alert) is moot.

Out of scope: managers removing managers or themselves, remote grant, remote renaming, revocation with re-keying (`DEFERRED`, failure model F-7), a manager on the web client (it cannot know the lock state; it can be removed), the web baby unit (single parent), removing a connected parent.

Tier: **T0** (alpha). Owner exception to the WIP limit, 2026-12-11.

## Capabilities

### New Capabilities

- `parent-manager`: the permission, removal of an offline parent, the tombstone and the removed-device notice, the Manage places screen, confirmation, unlocked-only, notices, the per-night budget and the capability bit.

### Modified Capabilities

- `link-supervision`: the join window opens links in waves; a removed pairing becomes a tombstone answered with one outcome; the saved limit of the hub is 10.
- `connection-status`: a removed parent device shows a card and one notification, and a calm "can't reach" hint.
- `pairing`: the manager flag and the tombstone live with the pairing record; the parent-supplied device name (never the local connection name) is what managers see; saved parent devices on a baby unit are 10.
- `device-setup`: the parent list switch and label; the add-parent cap is 10.

## Impact

- Rust core: manager flag in the pairing record and `LinkConfig`; messages `manage_list`, `manage_list_reply`, `remove_parent`, `manage_refused`; a hub input to change the flag of a running link; hub tombstone state (a `Phase::Refusing` variant with the outcome `removed`); wave opening in the join window; a parent-side unreachable timer; vectors, traces, sim scenarios; `ffi` and `wasm` `api.txt`.
- Baby `platform`: a stable pairing id instead of positions, tombstone persistence and purge (the 30-day timer is a core input, not platform logic).
- Parent `platform`/`ui-contract`/`app`: Manage places, the removed card and notification, the switch on the baby kiosk; call-time lock gate; `locales/*.json`.
- Relay and TURN: no code change; limits must be verified with a server test of 10 rooms from one address (design.md).
- Overlaps `parent-invites-parent`, `monitor-over-lock-screen`, `baby-hub-five-parents` (archived).
