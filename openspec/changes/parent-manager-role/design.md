# Design

## Context

See proposal.md. Status: reworked after the independent review (`review-parent-invites`) and the owner's chat statements of 2026-12-11. The example map still waits for the owner's confirmation; the coordinator sets its markers.

What exists today:

- Saved parents: at most 5 pairings (`pairing` "Saved pairings and connection names"), 2 connected (`link-supervision` "Baby hub", `hub/mod.rs` `MAX_SAVED_PARENT_LINKS = 5`, `MAX_TRUSTED_PARENT_LINKS = 2`; the ffi constant at `ffi/src/lib.rs:173-177`).
- Only the baby device manages the list; a forgotten parent "is not told" (`device-setup` "Forget confirmation text on the baby unit").
- "Places full" is an authenticated outcome (`gs-places-full/1` tag, `link/proofs.rs`), runs through `Phase::Refusing`, an untrusted linger, and then the link is released.
- After the join window, never-trusted links stay closed; links trusted tonight open for 60 s every 10 min (`link-supervision` "Released link").
- A parent device name travels only in the parent pin; the baby's local connection name is never sent (`pairing`).

## Goals / Non-Goals

**Goals:** a manager removes parent devices that are not connected, from its own unlocked device; the removed device is told and cleans up; the permission lives only on the baby device; the baby core decides; plain UX; the saved limit is no longer the bottleneck.

**Non-Goals:** managers removing managers or connected parents; remote grant; web as manager; re-keying revocation (`DEFERRED`); remote renaming; changing the 2-connected limit.

## Owner decisions (2026-12-11, chat)

- Manager questions 1-3 confirmed with the recommended answers; Q4 (remove a connected parent during an alert) is moot, see O3.
- O1: removal only when the target is not currently monitoring.
- O2: the saved-device limit is lifted; only simultaneous connections matter.
- O3 (option B): the management-only session after "places full" is cut. A manager removes only while it is itself connected, and only targets that are not connected.
- A removed device removes the baby from its own list, with an info card and a notification; what happens when its app is off is answered below.

## Per-saved-pairing cost and the saved cap

Numbers come from the code and the archived `baby-hub-five-parents` design; they are estimates, not measurements.

| What                             | Cost of one more saved pairing                                                                                                                                                        |
| -------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Storage                          | Under about 1 KB sealed (PSK, parent secret, name, flags).                                                                                                                            |
| Night, pairing absent            | About 0 sockets, 0 keepalives, 0 TURN credentials: a never-trusted link stays closed after the join window.                                                                           |
| Join window (the only real cost) | One link with up to 6 mailbox sockets and one room join each; a few KB. Per IP, the project server allows 10 new rooms/min, 20 joins/min and 16 open sockets (`signaling-relay`).     |
| TURN                             | Credentials only for rooms that form (two members); the cap of 16 holds with 8 + 2 + 4 = 14 today, and grows by about 2 per extra answering room, which stays bounded by 2 connected. |
| LAN listener                     | 6 admission keys today (5 parents plus an invite); 11 with 10 parents, still a small list checked per frame.                                                                          |

Is the cap of 5 technically needed? No. The only hard limit is the join-window burst on one address: 10 links at one mailbox hit exactly the 10 new rooms/min limit, and 10 links at two mailboxes exceed 16 open sockets.

**Recommendation: a cap of 10 saved parent devices on a baby unit, with a staggered join window (waves of at most 5, next wave when one answers or after 20 s).** No cap would let a bug or an abusive pairing loop fill storage and the join burst without bound; 10 is a high abuse limit that still fits one address with waves. The parent role keeps 5 saved baby devices (no night cost, owner statement was about parent devices on a baby unit; raising it is a one-line follow-up). A server test must show 10 rooms from one address in waves pass (task 1). Alternative: keep 5 (smaller change, no waves, no server test). The rule that holds the cap is in this change's deltas of `pairing`, `link-supervision` and `device-setup` (MODIFIED), not a separate change.

## Decisions

### D1: A separate change, stacked under `parent-invites-parent`

- **Options:** (a) one change with both features; (b) `parent-manager-role` first, invites depend on it.
- **Pros of (b):** the role and removal are a destructive, security-sensitive capability with their own review; invites only need "who may ask: managers".
- **Cons of (b):** two changes in the WIP count (owner exception covers both); same hub files.
- **Recommendation:** (b), both in PR #297; this one is built first.

### D2: The permission is a per-pairing flag, set only at the baby device

Stored encrypted with the pairing record, carried in `LinkConfig`, changed only through a baby-device input from the unlocked kiosk (a hub input reaches a running link, so a revoke works while monitoring). The first parent on an empty list gets it on (owner Q1); existing pairings start off. The parent learns its own state over its verified link.

### D3: Removal is a hub input in the core; the platform only relays

`remove_parent {id}` over the pinned DataChannel. The hub checks: trusted link, permission on now, target not a manager, not self, not connected, no grace claim, unlock fact (D6). `id` is a random per-pairing id from the list, never derived from the PSK, room id or parent secret. The baby platform keeps a stable `LinkId` per pairing (not positions), so a removal that races with a reorder cannot hit the wrong device. On success the core emits the delete action; the platform deletes the stored pairing.

### D4: What the removed device learns, and the tombstone

The removed device is offline by definition, so the baby cannot tell it at once. Options:

- **A (recommended): a bounded tombstone.** The baby keeps a sealed record of the removed pairing, at most 30 days or until delivered, at most 10. The record answers one thing: at the removed device's next attempt (join window or rejoin window) the hub verifies the same pairing proof as for any parent and answers the outcome "removed" through the existing `Phase::Refusing`, authenticated with the existing places-full tag; the outcome is part of the MAC input, so there is no new HKDF info string and no new MAC label (§7.3). The link is then released; the tombstone is deleted. The removed device deletes the baby from its list and shows the card; its running app also posts one notification that sounds once. A tombstone holds no place, receives nothing, and is not a saved pairing; a forged "removed" fails the tag.
- **B: no tombstone.** The device only shows "Can't reach the baby device" after 24 hours. Pros: nothing to store. Cons: it never learns why; contradicts the owner's request for an info.
- **C: a push through a third party.** Rejected (§7.1).

**If the app is off** at delivery time: the card shows at the next start, no notification (nothing can be sent without the app; no third-party push). **If the baby is never reached** (tombstone expired after 30 days, baby unit gone, or the device was never in range): after 24 hours without any answer the parent shows a plain "Can't reach the baby device. Check that it is on and still paired." with no alarm; it keeps the pairing. This is deliberately the same hint as for a baby unit that is off, so it never claims a removal it cannot prove.

Answers to the review: C1 (tombstone contradicts "forget is not told"): the contradiction is resolved by naming the tombstone as the exception, scoped to manager removal; the normal forget on the baby device stays untold. C2 (silent removal): the removed device learns by the verified outcome, persistent card and the one notification; others by D8 notices.

### D5: Cut the management-only session (owner O3, option B)

A manager must be connected to manage; places full is left exactly as built. This removes review C3 (an untrusted `Phase::Refusing` session with a 2-minute management channel), KISS cut 1, the places-full action on the parent, the 2-minute timer and the "Free a place" screen. Q4 and I8 are mostly moot: a removed device cannot hold a claim, a pause may linger and is ended by the removal (D3), and no link is closed.

**Option A (discarded): keep the session, gated by a parent proof.**

- **Pros:** the real emergency is "I cannot get in" while two phones hold the places; a manager frees one without walking to the cot.
- **Cons:** an extra hub state and a manageable channel on a link that was just refused; needs a new parent-proof gate over an untrusted `Phase::Refusing`; one more timer; widens "places full" for managers; the owner prefers removal only of offline devices anyway, which this does not need.
- **Recommendation:** discard (owner decision).

### D6: Unlock rule, call-time, secure lock

The screen, the list and the confirmation need the device unlocked with its screen on and a secure lock set, checked at call time through the same `gated {}` as `monitor-over-lock-screen` (`TalkGate.deviceUnlocked() = !KeyguardManager.isKeyguardLocked`, `AppGraph.kt:216-219`), and fail closed. No deferred continuation: over the lock screen the entry asks for an unlock and does nothing else; after the unlock the user taps again. `isDeviceSecure` is checked so that a device without a lock cannot manage (a swipe-only lock proves nothing). The fact is not pushed; it is read per action (review I5).

### D7: No budget of manage actions (removed by owner, 2026-12-12)

The baby core counts the manage actions of a session only for the notice (D8) and never refuses one for their number. Managers are trusted, and a limit could block adding or removing people in an emergency. Review I1 (takeover persistence) is answered by the other protections: manager permission, offline non-managers only for removal, an unlocked manager device, a confirmation, and a persistent notice for every change (D8). The rejected option is under "Discarded alternatives".

### D8: Notices stay until seen

The baby kiosk shows a line "Tonight: N changes" and "A parent device was removed" until acknowledged; every other connected parent gets a banner until acknowledged and one quiet notification. No device name on a lock screen, in a notification or in a log (canary scan). This answers review I1 and I8 (side effects), and shows tampering even to a parent who was asleep.

### D9: Names are the parent's own, and the capability bit

Managers see the name the parent itself sent in its pin; the baby's local connection name is never sent (review I4, `pairing` delta). The baby reports a capability bit; a parent without it says "Update the baby device to use this" and guesses with no timer (review I11).

### D10: Only managers may invite

`parent-invites-parent` "Who may ask for an invite" requires the manager permission (owner Q3). It limits R1 of that change to manager phones.

## Does the manager role still pay for itself?

Yes, narrowly. Without it the options are "every parent may remove" (a stolen parent phone strips others) or "nobody except at the cot" (nothing to build). With removal limited to offline, non-manager devices, the role no longer frees connected places, only saved slots, which matter less now that the cap is 10. Its main remaining value is as the single permission that gates invites (`parent-invites-parent`) and revocation of a lost, stolen or stale offline device from a phone, without a walk to the cot. If the owner drops invites, the role alone is a weak case; the simpler alternative would be "baby device only", which is already built. Recommended: keep, because the invite feature needs it, and owner Q3 confirmed the pairing.

## UX sketches

Plain wording; no "link", "peer", "pairing", "slot"; copy only in `locales/en.json`; the removed-device card and the "can't reach" hint are critical keys (they explain why monitoring stopped).

- **Baby device, unlocked parent list:** rows "Mum's phone · Manager", "Dad's phone" with a switch "May manage this baby device" and "This device can remove parent devices that are not connected."
- **Parent device, "Manage places"** (managers only, unlocked, connected): subtitle "2 listening · 4 of 10 saved"; rows "Mum's phone (this device) · Manager · Connected", "Dad's phone · Connected", "Grandma's tablet · Not connected"; Remove only on the last. Footer: "Only the baby device can change who can manage."
- **Confirm dialog:** "Remove Grandma's tablet?" / "It can't listen any more. It can only come back with a new code from the baby device. This can't be undone." / equal "Keep" and "Remove", nothing pre-selected, Remove in the theme error colour.
- **After removing:** "Grandma's tablet was removed." and the list updates; the baby kiosk and other parents get D8 notices.
- **Removed device:** card "{name} removed this device from the baby device. To listen again, add it on the baby device." until dismissed; one notification if the app runs; no alarm.
- **Locked:** "Unlock your device to manage places."
- Accessibility: every action is reachable by screen reader; the dialog announces the device name; focus returns to the list heading after a removal.

## Discarded alternatives

- **Management-only session after "places full" (option A):** see D5.
- **Removing a connected parent (original Q4):** an alert in flight and a claim make it risky; owner O1.
- **Managers may remove managers:** a stolen manager phone could strip the other parent (owner Q2: no).
- **All parents manage / no role:** any parent could evict others.
- **Grant remotely by another manager:** removes the physical anchor.
- **Soft removal with undo:** contradicts freeing a slot; the dialog says there is no undo.
- **Re-keying revocation:** `DEFERRED` (failure model F-7).
- **Management on the web client:** a browser cannot know the lock state.
- **Tombstone variants B and C:** see D4.
- **Night budget of 3 manage actions (removals and invites together), "No more changes tonight":** removed by owner 2026-12-12 because managers are trusted and it could block adding people in an emergency.
- **No cap:** unbounded storage and join burst; see the cost table.

## Critical review

Reworked against the independent review. Items for this change:

- **C1 tombstone contradicts "forget is not told":** resolved, D4 names it an exception for manager removal only.
- **C2 silent removal:** resolved, D4 and D8.
- **C3 untrusted `Phase::Refusing` management session:** moot, cut by owner decision O3 (D5).
- **I1 takeover persistence:** accepted with mitigation: persistent notices and the kiosk counter (D7, D8). Residual R1.
- **I3 undeclared MAC/HKDF:** none added, the removed outcome reuses the places-full tag with the outcome in the MAC input (D4); the `gs-places-full` info stays in the closed §7.3 list, and the §7.3 sentence needs no change.
- **I4 device names versus the pairing spec:** resolved, D9.
- **I5 pushed lock fact versus call-time `gated {}`, `isDeviceSecure`:** resolved, D6.
- **I6 baby platform and `LinkId`:** resolved, D3 and task 1.
- **I8 removal side effects:** mostly moot (offline target); pause ended by removal.
- **I9 coherent limits:** one table: 2 connected, 10 saved, 30-day tombstones at most 10, waves of 5.
- **I10 slice and spec-check gaps:** every scenario maps to a slice (tasks.md).
- **I11 old clients:** capability bit (D9).

## Risks / Trade-offs

- **R1:** An unlocked, stolen manager phone can remove offline non-manager devices and invite; persistent notices and the confirmation limit it.
- **R2:** A removal cannot be undone; the confirmation is the mitigation.
- **R3:** A removed device that is never in range keeps a stale entry; the 24 h hint and the card handle it calmly.
- **R4:** A lost manager phone must be forgotten at the baby device (existing "Lost device hint").
- **R5:** More hub states (tombstone outcome, waves); mutation testing on the core.
- **R6:** 10 saved parents is an untested scale; the wave test and a sim scenario with 10 pairings cover it.

## Open Questions

Remaining owner questions are in example-map.md: tombstone (A) versus nothing (B), the cap of 10 versus 5, and keeping the manager role.

## Testing seams

Core and simulation for permission, removal rules, tombstone, waves, canary; a server test for 10 rooms from one address in waves; Kotlin acceptance DSL for the screens, confirmation, unlock rule and names off the lock screen; emulator gate once for the real keyguard.
