# Design

## Context

See proposal.md. Status: draft for the owner; the example map is not confirmed.

What exists today:

- Saved parents: at most 5 pairings (`pairing` "Saved pairings and connection names"), 2 connected (`link-supervision`, "Places full", `hub/mod.rs:67`, `:76`).
- Only the baby device manages the list: `device-setup` "Forgetting a parent device that is not connected" allows forgetting only a parent that is not connected, and names a connected one "Connected now…". A forgotten parent "is not told" (`device-setup` "Forget confirmation text on the baby unit").
- "Places full" is authenticated and bound to the attempt, then the link's window closes (`link-supervision` "Places full"); the parent shows a notice (`connection-status` "Places full notice on the parent").
- A parent can already ask for a rejoin (`ReopenJoin`, `protocol/data/mod.rs:82`, `ParentIntents.kt:165`), limited per session by the hub (`hub/mod.rs:548-560`). That is the model for a parent-to-baby request with a hub-enforced limit.
- Forget confirmation conventions (equal buttons, error colour, no undo): `device-setup` "Forget confirmation".

## Goals / Non-Goals

**Goals:** a manager frees a place from its own unlocked device, also from "places full"; the permission lives only on the baby device; the baby core decides; plain UX.

**Non-Goals:** managers removing managers; remote grant; web as manager; re-keying revocation (`DEFERRED`); renaming remotely; changing places rules.

## Decisions

### D1: A separate change, stacked under `parent-invites-parent`

- **Options:** (a) one change with both features; (b) `parent-manager-role` first, invites depend on it.
- **Pros of (b):** the role and removal are a destructive, security-sensitive capability with their own review; invites need only "who may ask: managers"; each can be built and cut separately.
- **Cons of (b):** two changes in the WIP count (owner exception covers both); same hub files, so one branch stack.
- **Recommendation:** (b), both in PR #297; this one is built first.

### D2: The permission is a per-pairing flag, set only at the baby device

Stored encrypted with the pairing record (`pairing` delta), carried in the core's `LinkConfig`, changed only through a baby-device input from the unlocked kiosk. No parent-to-baby message can change it, and the parent learns its own state over its verified link.

- **Default for the first parent:** on, only if the baby has no manager (question 1). Existing saved parents start off.
- **Pros:** works from the first night without visiting settings; physical access remains the only way to grant.
- **Cons:** whoever pairs first on a fresh baby device is manager; they are physically at the baby device.
- **Recommendation:** adopt. Alternative: always off, explicit switch only (discarded: nobody could use it before a settings visit).

### D3: Removal is a hub input in the core; the platform only relays

`remove_parent {slot}` over the pinned DataChannel; the hub checks (trusted link, permission on now, target not manager, not self, per-session limit 3, unlock fact on the parent side) and answers with an authenticated result bound to the request, like "places full". `slot` is a random per-pairing id given in the list (never derived from the PSK, room id or parent secret). On success the platform deletes the stored pairing (the core emits the action), the hub closes the link, ends its claim and frees the place.

### D4: The removed parent is told, unlike a normal forget

The baby sends an authenticated, bound `removed_by_manager` before closing the link; a parent that was offline gets it at its next verified attempt. This keeps the lost-connection story honest: the removed device shows a plain notice instead of an alarm, and does not escalate. The removed pairing stays on the removed device (no delete is forced) until its user forgets it, as today.

### D5: Management-only session after "places full"

- **Options:** (a) a manager that gets "places full" stays in a 2-minute silent session; (b) the manager must be connected to manage; (c) the baby device offers management on a separate channel.
- **Pros of (a):** the real emergency is "I cannot get in"; no audio or alerts flow, so no place is taken.
- **Cons of (a):** the "places full" close semantics change for managers (the link stays 2 minutes); one more hub state.
- **Recommendation:** (a) plus management from a connected manager (same screen). (b) alone fails the emergency; (c) is more transport.

### D6: Unlock rule shared with invites

Same lock fact and core input as `parent-invites-parent` D5: the list request, the screen, the confirmation and the removal need the device unlocked with its screen on; locking closes the screen and discards the pending request. Over the lock screen (`monitor-over-lock-screen`) the entry asks for an unlock first. Viewing the list is gated too, because it exposes other devices' names.

### D7: Only managers may invite

`parent-invites-parent` "Who may ask for an invite" adds "and whose manager permission is on" (question 3). It narrows R1 of that change to manager phones.

## UX sketches

Plain wording; no "link", "peer", "pairing", "slot"; copy only in `locales/en.json` (en master, machine translations for the rest); none of these keys is critical except the removed-device notice (it explains why monitoring stopped), which is.

- **Baby device, unlocked parent list** (kiosk unlock first): each row "Mum's phone · Manager", "Dad's phone", with a switch "May manage this baby device" and the line "This device can remove other parent devices to free a place." The existing "Connected now" line stays.
- **Parent device, monitor menu "Manage places"** (managers only, unlocked): title "Places", subtitle "2 of 2 listening · 4 of 5 saved". Rows: "Mum's phone (this device) · Manager · Connected", "Dad's phone · Connected", "Grandma's tablet · Not connected". Remove is a text button on rows that may be removed; managers and this device have none. Footer: "Only the baby device can change who can manage."
- **Confirm dialog:** "Remove Grandma's tablet?" / "It can't listen any more. It can only come back with a new code from the baby device. This can't be undone." / buttons "Keep" and "Remove" side by side, same size, nothing pre-selected, Remove in the theme error colour, never safety colours. There is no undo, and the dialog says so.
- **After removing:** a short line "Grandma's tablet was removed." and the list updates; the baby kiosk shows "A parent device was removed" without a name; other parents get a silent notice.
- **Places-full screen for managers:** "Not listening: two other parent devices are using {name}." with "Free a place" (primary) and OK; "Free a place" opens the same list titled "Free a place", with the 2-minute countdown in plain words ("This stays open for 2 minutes."); after a removal the primary button becomes "Connect".
- **Removed device:** "{name} removed this device from the baby device. To listen again, add it on the baby device." with OK; no alarm, no escalation.
- **Locked:** the entry shows "Unlock your device to manage places."
- Accessibility: every action is reachable by screen reader; the confirmation announces the device name; focus returns to the list heading after a removal.

## Discarded alternatives

- **Managers may remove managers:** a stolen manager phone could strip the other parent. Kept as an owner alternative (question 2).
- **All parents manage by default / no role:** any parent could evict others; rejected, the owner wants a permission granted at the baby device.
- **Grant the permission remotely by another manager:** removes the physical anchor; discarded.
- **Soft removal with undo:** needs the baby device to keep the pairing; contradicts "free a place" and complicates places; the dialog says there is no undo.
- **Re-keying revocation:** `DEFERRED` (failure model F-7); removal deletes the baby's pairing and pin, so the removed device cannot connect, which is enough for a place.
- **Management on the web client:** a browser cannot know the lock state.

## Critical review

One round on the new part. First pass: NEEDS REWORK. After the answers: APPROVED WITH CONCERNS (R1, R2).

- **CRITICAL: Stolen unlocked manager phone evicts the other parent in the night and takes the baby monitor to its own control.** An eviction is also a denial of service of the alert chain.
  - Answer: only managers (default only the first parent), unlocked rule, confirmation, 3 removals per session, managers are not removable (so the other manager survives), authenticated notice to the removed device and a notice to the baby and other parents, and the removed device can be re-added only at the baby device. Residual risk R1.
- **CRITICAL: A removed parent was not told in the old model; losing a place silently is the missed-alarm failure.**
  - Answer: D4, an authenticated notice and a connection that does not escalate falsely; a removed device that was offline is told at its next attempt. Scenarios "Dad is connected" and "Forged removal notice".
- **IMPORTANT: Changing "places full" for managers could break its guarantees** (replay, forged outcome).
  - Answer: the management session starts only after the same authenticated "places full" bound to the attempt; the link carries only management messages; core test that no audio or alert reaches it.
- **IMPORTANT: Race between removal and a noise claim or an alert in flight.**
  - Answer: "Removal frees the place at once" ends the claim; the shared noise gate is untouched; simulation scenario "Claim of the removed parent".
- **IMPORTANT: Privacy: the list exposes other parents' device names.**
  - Answer: names travel only inside the DataChannel to a verified manager, never on a lock screen, in a notification or a log; canary scan.
- **IMPORTANT: Default for the first parent.** An unexpected manager on an old baby device after an update.
  - Answer: only a fresh state (no manager) at pairing time; existing pairings start off; the baby device shows the "Manager" label.
- **IMPORTANT: Interaction with `parent-invites-parent` and `monitor-over-lock-screen`.**
  - Answer: stacked order; both gated; one lock port.
- **SUGGESTION:** a revoke-all-managers button on the baby device. Covered by the per-parent switch; no change.

## Risks / Trade-offs

- **R1:** An unlocked, stolen manager phone can evict a non-manager within the limit and invite devices.
- **R2:** A removal cannot be undone and the removed person may be a spouse in a bad moment; the confirmation and notices are the mitigation.
- **R3:** The management-only session widens "places full" for managers by 2 minutes of an open link.
- **R4:** No revoke of a manager from a parent; a lost manager phone must be forgotten at the baby device (existing "Lost device hint").
- **R5:** More hub states; mutation testing on the core.

## Open Questions

The four owner questions are in example-map.md, each with a recommended answer; the design assumes all four recommendations.

## Testing seams

Core and simulation for permission, removal rules, limits, claim end, places, management-only session, canary; Kotlin acceptance DSL for the screens, confirmation, unlock rule and names off the lock screen; emulator gate once for the real keyguard.
