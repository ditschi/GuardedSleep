# Proposal

## Why

The limits stay: at most 2 parent devices connected at once, 5 saved, otherwise "places full" (`link-supervision`, `pairing`). Today only a person at the baby device can free a place, and only for a parent device that is not connected (`device-setup` "Forgetting a parent device that is not connected"). In an emergency (a phone left behind and still connected, grandma holding both places while the parents need one) nobody wants to walk to the cot (owner follow-up, 2026-12-11).

The owner wants the baby device to give chosen parent devices the permission to manage it: that parent can, for example, remove other parent devices that cannot manage themselves, and so free a place.

This is a second change, stacked under `parent-invites-parent` (decision: separate change, because it adds a new role and a destructive remote action with its own security review, and `parent-invites-parent` then only needs one rule: "only managers may invite"). Both ride in PR #297; this one lands first.

## What Changes

- **Manager permission per saved parent**, granted and revoked only on the baby device (physical access, kiosk unlock), as a "May manage this baby device" switch in the parent list. Stored encrypted with the pairing, never sent to other peers. The first parent paired on a baby device with no manager gets it by default (owner question 1).
- **A manager parent can remove non-manager parents** from the baby's saved list, from its own unlocked device ("Manage places"). The baby unit decides and enforces it in the core, over the pinned DataChannel. The pairing is deleted on the baby device; the removed device is told with an authenticated message and shows it. Managers cannot remove managers or themselves (owner question 2).
- **Free a place from "places full"**: a manager parent that receives "places full" stays in a management-only session for 2 minutes (no audio, no alerts) and can remove a parent right there, then connect.
- **Unlocked only**, same rule as `parent-invite`; confirmation dialog before a removal ("cannot be undone"); notices to the baby device, the other parents and the removed device after a removal.
- **Only managers may invite** (owner question 3; amends `parent-invites-parent`).
- Limits: at most 3 removals per session by parent devices; the baby device itself is not limited.

Out of scope: a manager removing managers, granting the role remotely, renaming other parents remotely, revocation with re-keying (`DEFERRED`, failure model F-7), web baby device (single-parent), the web client as manager (a browser cannot know the lock state; it keeps being removable).

Tier: **T0** (alpha). Owner exception to the WIP limit, 2026-12-11.

## Capabilities

### New Capabilities

- `parent-manager`: the manager permission, who grants it, what a manager may do, removal rules, unlocked-only, confirmation, notices and the "Manage places" screens.

### Modified Capabilities

- `link-supervision`: a management-only session for a manager after "places full"; removal closes the link, ends its claim and frees the place.
- `connection-status`: the places-full notice offers "Free a place" to a manager.
- `pairing`: the manager flag is stored encrypted with its pairing and never leaves the baby device except to its own parent.
- `device-setup`: the baby parent list gets the "May manage this baby device" switch and the default for the first parent.

## Impact

- Rust core: manager flag in the pairing record and `LinkConfig`; messages `manage_list`, `manage_list_reply`, `remove_parent`, `removed_by_manager`; hub state "management-only"; vectors, traces, sim scenarios; `ffi`/`wasm` `api.txt`.
- Android `platform`, `ui-contract`, `app` (Manage places, switch, dialogs), `locales/*.json`; web renders the "you were removed" notice.
- Overlaps `parent-invites-parent` (same hub, `ParentIntents`, `UiContract.kt`) and `monitor-over-lock-screen`.
