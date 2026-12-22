# Concept: add or let in a parent device from the baby device

STATUS: concept draft v4 (after UX round 1, Critical review, bug findings), 2026-12-19, not decided. Reference only (AGENTS.md precedence 4); it becomes binding only through an OpenSpec change after the owner's OK.

Roles applied: Product Owner, Technical Architect, Security/Privacy Architect (author); UX/Usability Expert and Critical Reviewer as independent sub-agents (sections "UX review" and "Critical review").

## 1. Problem

The unlocked baby screen has a button "Let another parent device join" (`native.ui.connections.letAnotherJoin`, testTag `baby_let_another_join`, `BabyMonitorScreen.kt:128-134`). The owner expected it to do two things: add a **new** parent device on the spot, and let an **already saved** parent device back in. In the common case it does neither.

Verified path: `UiContract.kt` `letAnotherParentJoin()` → `LinkController.kt:598` → `ParentIntents.kt:213-219` (baby role: `runner.reopenJoin()`) → `LinkRunner.kt:241` → `BabyHubHost.kt:239` `HubInput.ReopenJoin` → `hub/mod.rs` → `hub/grace.rs:270-290` `reopen_join`. The core opens a rejoin window only for **released** links (`slots.any(|s| s.released)`). Findings:

- **F1 Silent no-op.** With one parent, or with no released link, the tap does nothing and shows nothing. The baby always runs the hub (`LinkRunners.kt:74`, `withHub = role == BABY`), so this is the normal case.
- **F2 Never adds a device.** New devices can only be paired before monitoring (baby Home invite) or by a manager parent (`parent-invites-parent`, mostly built: `hub/invite.rs`). The person at the cot, the strongest trust anchor we have, is the one who cannot add a device mid-session.
- **F3 No per-device feedback.** The rejoin opens _every_ released link; the UI cannot say which device may now connect or what that device's owner must do.
- **F4 "Not my device" is single-parent era** (`BabyMonitorScreen.kt:165-178`, `pairing` "Parent device shown on the baby unit"). It shows only the last name that pinned (`BabyModel.kt:209`, `parentName = event.name`). `forgetPairing()` (`LinkController.kt:361`) forgets `connections.activeId(role)`, the session's chosen pairing, not necessarily the connected stranger, and `ConnectionForgetter.pairing` first calls `stopMonitoring()`, so every parent stops listening. It also contradicts `device-setup` "Connected parent cannot be forgotten" (it forgets a connected parent).
- **F5** The unlocked parent list (`ConnectionRow.kt`) already has rename, forget-when-not-connected, "Manager" label and "May manage" switch. The coordinator session is adding an entry "Manage parent devices" / "Elterngeräte verwalten" on the unlocked baby screen that opens it (light-track branch `fix/baby-manage-parents-entry`, owner decision 2026-12-19). This concept takes that entry as given.

## 2. Goals and non-goals

Goals:

- One place on the baby device, reachable after hold-and-slide, from which the person at the cot can (a) add a new parent device and (b) let a saved one back in, with copy that says what happens and what to do on the other phone.
- Every tap gives visible feedback; no silent no-op.
- Fold "Not my device" into the same per-device list, so removal hits exactly the device the user means and does not stop the others.
- Reuse the built invite machinery (`hub/invite.rs`: pending link, pin held in memory, check code, burn rule, notices) instead of a second pairing path.

Non-goals: remote pairing (stays `DEFERRED`); web baby (stays single-parent, memory-only); kicking a connected parent to free a place ("swap", see Discarded); any change to grace, join window length or places (2 connected, 10 saved); in-app PIN (`DEFERRED`).

## 2a. Findings: logic and behaviour bugs

Every logic or app-behaviour problem found while writing this concept or in its reviews, also outside the join flow. Severity: High (wrong device or monitoring stops), Medium (misleading, no feedback), Low (wording, edge case). Track: light = PR with a test (AGENTS.md §6 light track); change = OpenSpec change.

| #   | Where                                                                                  | What goes wrong                                                                                                                                              | Severity | Track                                                                                                     |
| --- | -------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------- | --------------------------------------------------------------------------------------------------------- |
| B1  | `BabyMonitorScreen.kt:131`, `hub/grace.rs:276` `reopen_join`, `hub/mod.rs:752`         | "Let another parent device join" with one parent, or with no released link, does nothing and shows nothing (F1).                                             | Medium   | light (copy: say when nothing can rejoin) now; list in change 1                                           |
| B2  | `BabyModel.kt:209` `parentName = event.name`                                           | With two parents the baby shows only the last name that pinned; "Connected to X" hides the other parent.                                                     | Medium   | light (show both names or "2 parent devices")                                                             |
| B3  | `LinkController.kt:361-363`, `ConnectionForgetter.kt:116`                              | "Not my device" forgets `connections.activeId(role)`, the session's chosen pairing, not necessarily the device the user means (with a hub: any of up to 10). | High     | change 2 (needs per-link forget); light stop-gap: hide "Not my device" when more than one parent is saved |
| B4  | `ConnectionForgetter.kt:117` `stopMonitoring()`                                        | "Not my device" stops monitoring for every parent, including the trusted ones, at night.                                                                     | High     | change 2                                                                                                  |
| B5  | `device-setup/spec.md:889` vs B3/B4                                                    | "Not my device" forgets a connected parent although the spec says a connected parent cannot be forgotten; app and spec disagree.                             | Medium   | change 2 (spec delta)                                                                                     |
| B6  | `locales/en.json:543` `forget.bodyBabySide`                                            | Says the device "is not told"; true today, but the copy will be wrong once C4 tells it, and it never mentions that the parent's alarm may fire.              | Low      | change 2                                                                                                  |
| B7  | `hub/manage.rs:109-115`                                                                | A manager removal without a wall clock keeps no tombstone (`drop_link`), so the removed device is never told and alarms on link loss.                        | Medium   | change 2 (live "removed" delivery covers it)                                                              |
| B8  | `hub/mod.rs:626` `manage_changes = 0` on start                                         | "Tonight: N changes" resets when the baby app restarts, so a change can disappear from the other parents' notice.                                            | Low      | light (persist or say "since restart")                                                                    |
| B9  | `parent-invites-parent/specs/parent-invite/spec.md` ("restarts … tell the new device") | After process death the baby cannot tell the joiner; the spec promises what the code cannot do. Joiner learns by timeout.                                    | Low      | fix wording inside `parent-invites-parent` before archive                                                 |
| B10 | `BabyMonitorScreen.kt:131` + `ParentIntents.kt:213-219`                                | The same intent means "reopen released links" on the baby and "send RequestRejoin" on the parent; the button label promises adding a new device on both.     | Medium   | change 1 (button removed on baby)                                                                         |
| B11 | `hub/grace.rs` refuse / last_parent_gone                                               | A saved but never-trusted device refused with places full gets no probe and never connects by itself; nothing tells the user.                                | Low      | change 1 (row text, no promise)                                                                           |

## 3. User journeys

Names: Mum (phone, manager), Dad (phone), Grandma (new tablet), Babysitter. Taps count after hold-and-slide.

**J1 Bedtime, new grandparent.** 19:30, baby monitors, Mum connected. Mum at the cot: hold-and-slide → "Parent devices" → "Add parent device" → the baby shows a QR code at low brightness with "Open GuardedSleep on the new device and scan this code" → Grandma scans → the baby shows "Grandma's tablet wants to join. Code 4 7 2 1" [Not this device] [Add] → Add → row "Grandma's tablet · Connected" (or "Waiting for a free place" if Mum and Dad are both connected). Mum's phone shows the existing name-free notice "A parent device was added" (`parent-invite` D9); the name is visible only in the baby's list. Taps on the baby: 3.

**J2 Known parent, phone restarted.** 02:10, Dad's phone was off for 12 min while Mum stayed connected; after the 5 min grace Dad's link was released. A released trusted link retries by itself (probe up to every 10 min), and Mum can use her existing remote "Let another parent device join", so most nights nobody needs to walk to the cot. If Dad stays disconnected, his phone says: "It tries again by itself. If it stays disconnected, ask someone at the baby device to open Parent devices and tap Allow." (I-6). At the cot: "Parent devices" → row "Dad's phone · Not connected" [Allow] → "Can connect for 2 minutes. Open GuardedSleep on Dad's phone." → "Connected". Taps: 2. Within the first 5 minutes the row says "Reconnecting by itself" and offers no button (I-4).

**J2b Only parent, phone restarted.** Mum alone; the hub never releases the last trusted link and keeps the join open without an end (`link-supervision` "Parent grace period"), so her row says "Reconnecting by itself" and has no button. No silent no-op, no false countdown (I-4).

**J3 Places full.** Mum and Dad connected, Grandma's tablet (saved) is not connected. Her row: "Not connected. Two devices are connected; only two can be at once." No Allow button and nothing that would disconnect Mum or Dad. When one of them leaves, the Allow button appears. No promise that she connects by herself (I-5). "Add parent device" still works and says the same above the code.

**J4 Ten saved.** "Add parent device" shows the existing cap copy in place ("This device already has 10 parent devices. Forget one to add another.") and no QR code; the list does not scroll by itself.

**J5 A stranger scanned the QR** (photo of the code, neighbour, older sibling). The baby shows "Unknown phone wants to join. Code 8 8 0 6". Not recognised → [Not this device] → the joiner is told "not accepted" (D10 of `parent-invites-parent`), nothing is stored. Two devices on the same code → "Two devices tried to join with this code, so it was cancelled. Show a new code." [Show new code]. Added by mistake → Forget on that row (J6).

**J6 Someone else is connected ("Not my device").** Row "Neighbour's phone · Connected" [Forget] (visible on the row, UX-7) → dialog "Forget Neighbour's phone? It stops listening now and needs a new code to come back." [Keep] [Forget] → only that link closes, that device is told "removed" (tombstone, `parent-manager`), everyone else keeps listening, monitoring continues. Taps: 3 (as before: button + confirm, plus opening the list).

**J7 Babysitter adds her own phone at night without telling the parents.** If the baby phone has no screen lock, hold-and-slide is not a secret, so she can (J1). Detection: Mum and Dad get the existing name-free notice "A parent device was added" (persistent in the app, one quiet notification), the baby's row says "Added today at 23:14", and turning on "May manage" for it would count as a change too. With a screen lock on the baby phone she needs the unlock first (`monitor-over-lock-screen`). See S1 and O3.

## 4. Screens and copy (mockup level)

EN is the master; DE follows the existing `de.json` register (formal address, "Babygerät", "Elterngerät"). Final copy goes through `locales/*.json`; existing strings are reused where they exist (`connections.addParent`, `connections.forget`, `connections.capTitleBaby`, `invite…checkCode`).

<!-- typos:off -->

### 4.1 Baby monitor screen (unlocked)

- "Connected to Mum's phone" becomes **"Connected: Mum's phone, Dad's phone"** / **"Verbunden: Mamas Handy, Papas Handy"** (all connected, max 2); none: **"No parent device is connected"** / **"Kein Elterngerät ist verbunden"**. (Not "listening": that word belongs to the parent's Listen toggle, UX-1.)
- **One** secondary button **"Parent devices"** / **"Elterngeräte"** (the coordinator's entry; same label as the settings row, UX-8). A text badge only when someone waits for the baby's answer or was refused with places full: "1 waiting" / "1 wartet", also in the contentDescription (UX-3).
- Removed: "Let another parent device join" and the quiet "Not my device".

### 4.2 Parent devices screen (baby, unlocked; dark kiosk palette; auto-lock paused; visible 48 dp "Close" / "Schließen")

Top: primary **"Add parent device"** / **"Elterngerät hinzufügen"** (existing string).

One row per saved parent device (existing `ConnectionRow`), connected first, then by last used. Each row is one merged TalkBack node with name, "Manager" label, one status sentence, at most one visible button, and the existing overflow (Rename, May manage).

| State (core, C3)                            | Status sentence EN / DE                                                                                                                          | Button                     |
| ------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------- |
| Connected                                   | Connected now. / Jetzt verbunden.                                                                                                                | **Forget** / **Vergessen** |
| Not connected (released)                    | Not connected. / Nicht verbunden.                                                                                                                | **Allow** / **Zulassen**   |
| Allowed (window open)                       | Can connect for 2 minutes. Open GuardedSleep on {name}. / Kann sich 2 Minuten lang verbinden. Öffnen Sie GuardedSleep auf {name}.                | —                          |
| Reconnecting (lost < 5 min, or last parent) | Reconnecting by itself. / Verbindet sich von selbst neu.                                                                                         | —                          |
| Not connected, places full                  | Not connected. Two devices are connected; only two can be at once. / Nicht verbunden. Zwei Geräte sind verbunden; mehr gehen nicht gleichzeitig. | —                          |

The last-used line shows "Added today at 19:42" / "Heute um 19:42 hinzugefügt" for 24 h after an add (UX-9), otherwise the existing "Used today" lines. When the 2-minute window ends without a connection the row goes back to "Not connected" with no sound.

### 4.3 Add flow (on the baby)

1. **Code screen**: QR (inverted), the screen goes to low brightness (about 10 %) by itself, "Make code brighter" stays as the step up (UX-6); "Open GuardedSleep on the new device and scan this code." / "Öffnen Sie GuardedSleep auf dem neuen Gerät und scannen Sie diesen Code."; countdown 5:00 (as the existing invite); with two connected also "Two devices are connected; only two can be at once." (I-5) No copyable text (O4). [Cancel].
2. **Confirm screen** (replaces the code once a device proved it; announced once, politely): heading "**Grandma's tablet** wants to join" / "**Omas Tablet** möchte sich verbinden"; "Code **4 7 2 1**" in at least 32 sp, one text node with spaced digits; hint "Is this the code on that device? If not, tap Not this device." / "Steht dieser Code auf dem anderen Gerät? Wenn nicht, tippen Sie auf Nicht dieses Gerät." Buttons [Not this device] (plain) and [Add] (primary), ≥ 48 dp, ≥ 16 dp apart, Add not where Cancel was, no default focus on Add (UX-5).
3. **Done**: back on the list, "Grandma's tablet was added." No sound, no vibration (kiosk rule). Brightness back to kiosk level; also on cancel, timeout and kiosk lock (spec scenario, UX-6).

Errors, each with the next step: expired → "The code expired. Show a new one." [Show new code]; nobody confirmed within 2 min → "Nobody confirmed. Show a new code to try again."; burned → J5 copy; ten saved → J4.

### 4.4 Forget (replaces "Not my device")

"Forget" everywhere, as the existing list and dialog (UX-4). Connected device: "Forget {name}? It stops listening now and needs a new code to come back." / "{name} vergessen? Es hört sofort nicht mehr zu und braucht einen neuen Code, um zurückzukommen." [Keep] [Forget]. If it is the last connected one, add: "Then no parent device is connected. Nobody will get alerts." / "Dann ist kein Elterngerät verbunden. Niemand bekommt Alarme." (UX-12). The existing `bodyBabySide` ("It is not told") is corrected: the device is told "removed".

<!-- typos:on -->

### 4.5 Kiosk interplay

- Auto-lock (30 s) applies on the list as everywhere (Close is optional). It is paused only while the code or confirm screen of an open invite is in front and ends with the invite (5 min + 2 min, M-4). Locking the kiosk otherwise cancels the open invite and restores brightness.
- Over the system lock screen (active change `monitor-over-lock-screen`) the kiosk shows "N parents connected" and no names; opening Parent devices asks for the system unlock first when the baby phone has one (I-3).
- An open invite never survives a restart of the app: the pending link lives only in memory.
- Hold-and-slide stays the only unlock. No haptics, no sound. `FLAG_SECURE` on the code screen (as the existing baby invite screen).

## 5. Core, spec and security-model changes

The safety logic stays in the core (AGENTS.md §5.1). Platform only renders and forwards. Delivered as three small changes (I-8), see 5.4.

### 5.1 Core

**C1 The baby unit itself can open an invite.** Generalise the inviter of `hub/invite.rs` from `by: LinkId` to `enum Inviter { Parent(LinkId), BabyUnit }`. New `HubInput::RequestLocalInvite`, answered by the platform with the existing `OpenInvite` (fresh PSK and mailboxes). For `BabyUnit`: joined, refusals and the end go as `HubEvent`s to the baby UI instead of `DataMessage`s; the answer comes as `HubInput::AnswerLocalInvite { accept: Option<bool> }`. `lapse_invite` and `inviter_can_decide` are redefined for `BabyUnit` (it can decide while the kiosk is unlocked); no parent can answer an invite started at the cot (test, M-2). Reused: one open invite (a cot request while a parent's invite is open gets "Someone is adding a parent device right now. Try again in a few minutes.", M-3), 10 saved incl. pending, 5 min + 2 min, pin in memory only, pending link silent, burn rule, `invite_declined`, name-free notices to connected parents (D9, I-1). The joiner's name goes through the existing name validation (length bound, control and bidi characters stripped; verify in the change, M-11). Changes the FFI/WASM API snapshots.

**C2 dropped** (I-8, M-1). "Allow" uses today's `ReopenJoin`, which reopens every released link for 2 minutes. That only lets known pairings back in, and the per-device states (C3) show honestly which rows are open.

**C3 Per-device status from the core.** The hub emits one status per saved parent: `Connected | Reconnecting | NotConnected | Allowed{until} | NotConnectedFull` plus the add time (I-4). `Reconnecting` covers a link inside its grace and the last parent (open without end); `Allowed` comes only from a window the user opened, never from the 60 s probe; `NotConnectedFull` when two are connected. Tombstones and the pending invite are not listed (M-9). Contract: a `ParentDeviceUi` list in `BabyMonitorState` (replaces `parentName` and the `parentDevices` counts), ids are `ConnectionId`.

**C4 Forget a connected parent from the baby, and tell it (C-1).** New `HubInput::RemoveLink { link }` from the unlocked baby. Before closing the live link, the hub sends the authenticated "removed" outcome over that link (the existing places-full tag with the "removed" outcome byte: no new key derivation, no new MAC input), then drops the link and keeps a tombstone as today in case the message did not arrive. The parent that receives it (or later the tombstone answer) deletes the pairing and shows "This phone was removed at the baby device"; it raises **no** link-loss alarm (test). The removed link's claim ends as if it left, its talk-back ends at once, its pause ends (I-7). Other links, microphone and monitoring continue; `ConnectionForgetter` gets a per-link path without `stopMonitoring()`. The last-connected warning (4.4) applies. Fixes F4. Forgetting a parent that is not connected stays as today (no tombstone, not told).

**Manager grant (I-2).** Turning on "May manage" for a parent counts as a change under `parent-manager-role` (towards "Tonight: N changes" and the notice to the other parents). A babysitter who adds her phone and makes it a manager is therefore visible to both parents.

### 5.2 Spec deltas

- `pairing`: "Parent device shown on the baby unit" → per-device list with Forget (also connected); the refused-parent security warning (pairing "places full") moves to the list: badge plus row text (M-8); "Invite shown by the baby unit" gains "also while monitoring, from Parent devices"; no copyable text while monitoring (O4).
- `link-supervision`: "Join from the baby device" scenario names what each row shows; "Rejoin limits" unchanged.
- `device-setup`: "Connected parent cannot be forgotten" and "It is not told" are replaced by C4; "Baby kiosk" gains the invite-only auto-lock pause and low brightness on code and confirm screens with restore on every exit.
- `parent-manager`: "A removal leaves nothing behind … offline by definition" gains the connected case (claim, talk-back, pause end); "A tombstone answers only removed" gains the live delivery; "May manage" grant counts as a change.
- `parent-invite`: inviter may be the baby unit; restart wording fixed: after an app restart the pending invite is gone and the joiner sees its own timeout (M-5).
- `connection-status`: parent-side hint of J2.
- `docs/concept/threat-model.md`: S1 and the manager-grant path.

### 5.3 Security model

No new crypto, key label or MAC input; the only new wire use is the existing "removed" outcome sent over a live, pinned link (C4). The physical-scan rule is kept. What changes: a person at the unlocked baby device can add a listener **during** monitoring. Mitigations: check-code confirmation, one open invite, single use, 5 min, burn rule, name-free notices on every connected parent device, "Added today at …" on the baby, Forget at the cot, manager grant counted as a change, system unlock first where the baby phone has a screen lock (`monitor-over-lock-screen`). Residual risk S1 (J7, baby phone without screen lock) to the owner (O3). Names stay off lock screens, notifications and logs.

### 5.4 Delivery (I-8)

1. **`baby-parent-devices-list`**: C3, Allow with today's `ReopenJoin`, the join button removed, J2 copy on the parent. Small, no new wire, builds on the coordinator's entry.
2. **`baby-forget-connected-parent`** (Security Architect + Critical Reviewer): C4, "Not my device" removed, manager grant as a change.
3. **`baby-unit-invite`**: C1, after `parent-invites-parent` is archived.

## 5a. Existing rules: kept, extended, bent

The concept extends the existing model; it adds no parallel one.

| Existing rule                                                                           | Effect of this concept                                                                                                                                                                                   |
| --------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Pairing slots: 2 connected, 10 saved                                                    | Kept. No swap, no eviction for a place.                                                                                                                                                                  |
| Join window (2 min at start) and rejoin window (2 min, released links only)             | Kept. "Allow" is today's `ReopenJoin`.                                                                                                                                                                   |
| Rejoin limit: 6 parent requests per session, unlocked baby unlimited                    | Kept.                                                                                                                                                                                                    |
| Parent grace 5 min; last trusted link never released                                    | Kept; made visible as "Reconnecting by itself".                                                                                                                                                          |
| Invite QR: one open invite, single use, 5 + 2 min, check code, burn rule, pin in memory | Kept and reused. **Extended**: the baby unit may be the inviter (C1).                                                                                                                                    |
| Manager role: only a manager parent removes others, ≤ 3 changes a night, notice         | **Bent**: the person at the unlocked baby device may forget a connected parent without being a manager (C4), as it may already forget a not-connected one. Granting "May manage" now counts as a change. |
| Tombstone: answers "removed" only in a join or rejoin window                            | **Extended**: "removed" is also sent once over the live link when a connected parent is forgotten.                                                                                                       |
| "Connected parent cannot be forgotten" (`device-setup`)                                 | **Bent**: allowed from the baby with a stronger confirmation; the app already breaks it today (B5).                                                                                                      |
| Pairing before monitoring: first scan wins                                              | Kept on Home. **Bent** during monitoring: confirmation with name and code, because a listener can now be added while someone already relies on monitoring.                                               |
| Kiosk: 30 s auto-lock, kiosk brightness, no sound                                       | **Bent**: auto-lock paused and brightness raised only while an invite code or confirmation is shown.                                                                                                     |
| Home connection list and the "Manage parent devices" entry                              | Kept: the list is the same `ConnectionRow` list; this concept adds rows' status sentences and buttons.                                                                                                   |
| Names never on lock screen, notification, log                                           | Kept; notices stay name-free.                                                                                                                                                                            |

Each bent rule is also listed under Cons of the matching option in section 6.

## 6. Options

### D1 Where the entry lives

- (a) **One entry "Parent devices"** (coordinator's entry), list with "Add" on top and per-row "Allow"; join button and "Not my device" removed. Pros: one place, one mental model, fewer buttons on the kiosk, room for per-device feedback. Cons: one extra tap for J1 compared with a direct button.
- (b) Two buttons on the monitor screen, "Add a parent device" and "Parent devices". Pros: J1 one tap shorter. Cons: two adjacent buttons to choose from at night; "let in" still hidden in the list.
- (c) Keep the join button, make it smart (sheet: "New device" / "A device that was here before"). Pros: matches the owner's original expectation of that button. Cons: a chooser the user must reason about; duplicates the list.
- **Recommendation: (a).**

### D2 Let in: per device or all

- (a) Per device (new core input). Pros: opens only the named device. Cons: core and wire-adjacent change for little gain.
- (b) **All released (today's `ReopenJoin`), shown per row.** Pros: no core change; only known pairings reopen; the rows show which are open. Cons: tapping Allow on Dad also opens Grandma for 2 minutes.
- **Recommendation: (b)** (changed after Critical review I-8; first draft recommended (a)).

### D3 Confirmation of a new device on the baby

- (a) **Confirm with name and check code** (reuse built flow). Pros: defends a photographed or shoulder-surfed QR; no new core path; same as `parent-invites-parent`. Cons: one tap more, the person must glance at two screens.
- (b) No confirm, first scan wins (like pairing before monitoring). Pros: fastest. Cons: the photo/race attack during an active night; a second core path.
- Bends: "first scan wins" of the pre-monitoring pairing (5a).
- **Recommendation: (a)**, code and name equally prominent, as in `parent-invite` (M-6). Pairing on Home before monitoring stays first-scan-wins: no listener exists yet, so there is nothing to protect (M-7, intentional difference).

### D4 Forget a connected parent from the baby

- (a) **Allowed with a strong confirm, only that link ends, tombstone tells it.** Pros: fixes F4, keeps others listening, the removed device knows it is no longer monitoring. Cons: an accidental removal ends one parent's monitoring (mitigated by confirm text and "removed" on that phone). Bends the manager-only removal rule and "Connected parent cannot be forgotten" (5a).
- (b) Keep "Not my device" as today. Cons: wrong pairing hit, stops everyone.
- (c) Only allow removal when not connected. Cons: no way to evict a stranger at the cot without stopping monitoring.
- **Recommendation: (a).**

## 7. Discarded alternatives

- **Swap a connected parent for a waiting one from the baby** (free a place): would silently end a parent's monitoring at night; removal (D4) covers the real need explicitly. Keep as `IDEA` if asked.
- **Per-device let in (`ReopenJoin { link }`)** (first draft C2): little gain over reopening known pairings, see D2.
- **Device names in the notices to other parents** (UX-9 request): needs a new wire field and shows names to non-managers (`parent-manager` notice rule); counter stays name-free.
- **A second pairing path for local invites** (the pre-monitoring pairing run next to the hub): two code paths for the same safety rules; contradicts "safety logic lives once" (`parent-invites-parent` D4).
- **Opening the join window for any scan of a saved invite** (`parent-invites-parent` discarded list): a shared QR would admit anyone.
- **OS credential prompt on the baby for every add** by default: many baby phones are old and have no screen lock; would also be the first credential prompt on the kiosk. Kept as owner option O3.
- **"Added tonight" chip** (first draft): wrong in the daytime; replaced by the last-used line (UX-9).
- **Ticking countdown and a separate "Ready" state** (first draft): too many states for the user to tell apart at night (UX-2).
- **Copyable invite text on the baby during monitoring**: text travels over messengers, turning a physical scan into a remote one; QR only (O4).

## 8. UX review (round 1)

Independent UX/Usability Expert, verdict APPROVED WITH CONCERNS, 15 findings (full text in the session scratchpad). Answers:

| #     | Finding                                                               | Answer                                                                                                                                 |
| ----- | --------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| UX-1  | "Listening" collides with the parent's Listen toggle                  | Accepted: "Connected: …" / "Verbunden: …", "wants to join" / "möchte sich verbinden" (4.1, 4.3).                                       |
| UX-2  | Five row states, countdown, sorting rules too much at night           | Accepted: four states with full sentences, static "for 2 minutes", "Ready" dropped (4.2, C3).                                          |
| UX-3  | Badge without meaning                                                 | Accepted: text badge only for a pending answer or a refused attempt, also in contentDescription.                                       |
| UX-4  | "Remove" vs existing "Forget"                                         | Accepted: "Forget" throughout, existing strings reused; `bodyBabySide` corrected (4.4).                                                |
| UX-5  | Confirm screen invites tapping Add by habit                           | Accepted: plain "Not this device", 16 dp gap, no default focus, single polite announcement, ≥ 32 sp code, hint and timeout copy (4.3). |
| UX-6  | Code too dark to scan at kiosk brightness                             | Accepted: about 10 % on code and confirm screens, restored on every exit; `device-setup` delta with a scenario (4.3, C5).              |
| UX-7  | Forget hidden in overflow for connected rows                          | Accepted: visible button on connected rows (4.2).                                                                                      |
| UX-8  | Label differs from the settings row                                   | Accepted as recommendation "Parent devices" / "Elterngeräte"; owner picks (O1).                                                        |
| UX-9  | "Added tonight" chip wrong by day; notice should name device and time | Partly: chip replaced by "Added today at …" on the baby. Notices to other parents stay name-free (overruled by Critical review I-1).   |
| UX-10 | Parent side does not say what to do                                   | Accepted: one line on the parent's not-connected screen (J2, C5 `connection-status`).                                                  |
| UX-11 | Close, TalkBack, auto-scroll                                          | Accepted: visible 48 dp Close, merged row nodes, no auto-scroll (4.2, J4).                                                             |
| UX-12 | Last-parent warning too technical                                     | Accepted: "Nobody will get alerts" copy (4.4).                                                                                         |
| UX-13 | Burn error sounds like an attack                                      | Accepted: neutral copy plus "Show new code" (J5).                                                                                      |
| UX-14 | Merge "Ready" into Allowed                                            | Accepted with UX-2.                                                                                                                    |
| UX-15 | German register                                                       | Accepted: formal address, "Babygerät", "Elterngerät"; "Zulassen" for Allow.                                                            |

## 9. Critical review (round 1)

Verdict NEEDS REWORK: 1 CRITICAL, 8 IMPORTANT, 11 MINOR (full text in the session scratchpad). All CRITICAL and IMPORTANT findings verified against the code and answered:

| #         | Finding                                                                                              | Answer                                                                                                             |
| --------- | ---------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| C-1       | A tombstone answers only in a join or rejoin window; a removed connected phone would alarm all night | Accepted: "removed" is sent over the live link before closing, tombstone as fallback, test for no alarm (C4).      |
| I-1       | Named notices need a new wire field and reach non-managers                                           | Accepted: notices stay name-free; counter reset on restart is an existing gap, noted for `parent-manager` backlog. |
| I-2       | Babysitter adds herself and grants "May manage"                                                      | Accepted: grant counts as a change with notice; threat model updated (5.1).                                        |
| I-3       | Ignores `monitor-over-lock-screen`                                                                   | Accepted: names only unlocked, system unlock first; O3 narrowed (4.5, O3).                                         |
| I-4       | States incomplete (grace, probe, last parent)                                                        | Accepted: `Reconnecting` state, core-emitted status, `Allowed` only from a user window (C3).                       |
| I-5       | "Connects when a place is free" is false                                                             | Accepted: no promise; Allow appears when a place frees (J3).                                                       |
| I-6       | J2 sends parents to the cot needlessly                                                               | Accepted: parent hint only after its own retries (J2).                                                             |
| I-7       | Missing spec deltas, connected-removal side effects                                                  | Accepted: deltas listed, claim/talk/pause end (5.1, 5.2).                                                          |
| I-8       | Too big; drop C2                                                                                     | Accepted: three changes (5.4), C2 dropped (D2).                                                                    |
| M-1..M-11 | Minor                                                                                                | All accepted where they still apply; M-1 moot with C2 dropped, M-7 kept as an intentional difference.              |

## 10. Open decisions for the owner

- O1 Label of the entry: "Parent devices" / "Elterngeräte" (recommended, matches the settings row) or "Manage parent devices" / "Elterngeräte verwalten".
- O2 D1–D4 as recommended.
- O3 S1: `monitor-over-lock-screen` already asks for the system unlock before any kiosk action when the baby phone has a screen lock. Open question is only the baby phone **without** a screen lock: add with hold-and-slide plus notices (recommended) versus require a screen lock for "Add parent device" (like "Set a screen lock to manage places").
- O4 No copyable invite text during monitoring (recommended) versus same as the pre-monitoring invite.
- O5 Scheduling: WIP is full (add-android-release, monitor-over-lock-screen, parent-invites-parent). Change 1 (`baby-parent-devices-list`) when a slot frees; change 3 only after `parent-invites-parent` is archived. Or an owner exception for change 1.

## 11. Review of 2026-12-22

Four role reviews (critic, KISS, security, personas) after the party question "my phone is nearly empty and I use a friend's phone as the monitor".

- **Step 2 demoted.** `baby-forget-connected-parent` is now an `IDEA` (`docs/backlog.md`): it needs the baby unit in hand, so it does not serve the party emergency, and a stranger connected is near impossible with physical QR pairing.
- **"Not my device" removed as a bug fix** (B3, B4, B5): it forgot the session's chosen pairing, not the device named, and stopped every parent first, against "a connected parent cannot be forgotten". A wrong device is removed by Stop, Parent devices, Forget, then a new code. D4 (a) is therefore not built; the options stay below as the record.
- **Guest place and replace-on-connect rejected** (`docs/backlog.md`): a standing open door, a scan can evict a real parent, silent end of monitoring, a second pairing lifecycle.
- **The party case is served** by `parent-invites-parent` (the manager's one-use invite QR for a borrowed phone) and step 3 (`baby-unit-invite`); "Only for tonight" (an invite that expires after 12 h) and a manager removing a connected parent remotely are `IDEA`s.
- The discarded alternatives and options in sections 6 and 7 stay unchanged.
