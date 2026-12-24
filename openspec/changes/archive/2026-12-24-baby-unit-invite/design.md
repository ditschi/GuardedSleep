# Design

## Context

Built today (checked 2026-12-22):

- `crates/guardedsleep-core/src/hub/invite.rs`: `InviteState { asked, open, made }`; `Open.by` is a `LinkId`, the connected parent that asked. Limits: 5 min code, 2 min confirm, 10 s build, 20 s after a refusal. Busy while one invite is open (`:83`), full at `MAX_SAVED_PARENT_LINKS = 10` (`:85`), a second joiner burns the invite (`:199`). A confirmed device keeps its pairing when both places are taken and waits (`hub/tests/invite_places.rs`).
- The only start is `HubInput::OpenInvite { by: LinkId, … }` (`hub/mod.rs:141`), which the platform sends after a parent's `invite_request`. Offer, joined, refusals and the end travel to the inviter as data messages (`protocol/data/invite.rs`).
- An add counts as a change (`manage_changes`, `hub/invite.rs:317`) and reaches the other parents through `SetManageInfo`; the notice copy exists (`ui.manage.notice`, `native.notif.removalNoticeTitle`).
- Android: the parent's invite UI is `InviteScreen.kt` with the contract type `InviteUi` (Requesting, Showing, Joined, Refused); platform glue in `HubInviteMaker.kt`, `InviteRuns.kt`, `InviteView.kt`. The baby's list is `ManageParentsScreen.kt`, an overlay on the kiosk that shares the 30 s auto-lock (`BabyMonitorScreen.kt:69`); the system unlock gate is `OverKeyguard.kt` `gated()`.
- The invite is plain text (`{"v":4,…}`), not a link. The web client joins with its own scanner (`ParentPairScreen.svelte`) and never invites.

Constraints: safety logic only in the core (AGENTS.md §5.1); no pairing material in Intents, URLs, logs or on disk (§7.2); copy only in `locales/`; the kiosk makes no sound and no vibration.

## Goals / Non-Goals

**Goals:**

- The person at the unlocked baby unit adds a parent device during monitoring, with the rules of the built invite and no second pairing path.
- Every end of the invite (add, refusal, timeout, burn, lock, restart) is defined and leaves nothing behind.
- The parents see that a device was added.

**Non-Goals:**

- Remote or copyable invites; a QR code that is a link.
- Any change for the joiner on the wire, to places, grace or windows.
- Forgetting a connected parent at the baby unit; the web baby.

## Decisions

### D1 Who the inviter is

- (a) **`enum Inviter { Parent(LinkId), BabyUnit }` in `hub/invite.rs`.** Pros: one invite state machine; busy, full, burn and deadlines apply to both without a second copy; the compiler finds every place that assumed a parent link. Cons: every use of `Open.by` is touched.
- (b) A reserved `LinkId` for the baby unit. Pros: fewer edits. Cons: a magic value in an id space that also addresses wire links; a send to it must be caught at run time.
- (c) A second, local invite path in the platform that reuses the pre-monitoring pairing. Cons: two code paths for the same safety rules; it would run next to the hub.
- **Decision: (a).** About six sites use `Open.by` (offer target, join note `:185`, answer filter `:212`, decide gate `:395`, `is_open(by)` `:134`, `asked` `:41`); `HubEvent::InviteNeeded` and `HubInput::OpenInvite` carry the `Inviter`. `lapse_invite` ends an invite when `inviter_can_decide` is false, which today needs a connected manager link: for `BabyUnit` it is the freshness rule of D3 instead, so the invite lives with no parent connected (the party case; core test).

### D2 Inputs and events for the local invite

New `HubInput::RequestLocalInvite`, `AnswerLocalInvite { accept: Option<bool> }` (`None` cancels, the shape of the built `on_invite_answer`) and `LocalInviteAlive` (D3). The hub answers a request with the existing ask for an invite to the platform (`HubInviteMaker` builds PSK and mailboxes), and the platform returns it with the existing `OpenInvite`, now carrying `Inviter::BabyUnit`. For a local inviter the hub emits `HubEvent`s instead of data messages: offer (the invite text and its deadline), joined (name, check code, confirm deadline) and ended (reason: added, declined, expired, unanswered, burned, busy, full, unnamed, unsupported, cancelled). The joiner's side is unchanged.

The answer filter stays a comparison of the inviter (`Inviter::Parent(from)`), so an `invite_confirm` or `invite_cancel` from any parent link is ignored while the open invite belongs to the baby unit, and `AnswerLocalInvite` is ignored while it belongs to a parent (example map Q11). Tested in both directions.

### D3 Who may decide, and the lock rule

- (a) The platform sends a cancel when the kiosk locks, the screen turns off, the invite screen leaves the front or the app stops. Pros: same shape as "Unlocked device only" on the parent. Cons: fails open: a platform bug or a late tap delivers `accept: true` with nobody at the cot, and the core cannot tell.
- (b) The core asks the platform at every step whether the kiosk is unlocked. Pros: fail-closed. Cons: a new synchronous answer for a state the screen owns.
- (c) **Alive sign:** the composed invite screen sends `LocalInviteAlive` about every 5 s; the core ends the invite after 15 s without one (in `lapse_invite`, already ticked) and accepts `accept: true` only while the sign is fresh. The explicit cancel of (a) stays as the fast path. Pros: fail-closed with one input and no synchronous call; lock, screen off, leaving the screen and process death all end in silence. Cons: one more input; a main thread stalled for 15 s ends the invite (the user shows a new code).
- **Decision: (c)** (changed after the Critical review, finding 1; the first draft chose (a)).

A baby phone without a screen lock is allowed to add (owner Q8). Discarded: requiring a screen lock for the entry, see "Discarded alternatives".

### D4 UI and contract

`BabyMonitorState` gains `invite: InviteUi?` with the built sealed type (its `toString` already hides the invite text). `ManageParentsScreen` shows "Add parent device" on top while monitoring and replaces its content with the code or the confirmation while `invite` is set. Reused from the parent's `InviteScreen.kt`: the QR composable, countdown and confirmation layout, moved to a shared composable where both screens need them. New test tags: `baby_add_parent`, `baby_invite_code`, `baby_invite_brighter`, `baby_invite_cancel`, `baby_invite_add`, `baby_invite_decline`, `baby_invite_new_code`.

The confirmation has no default focus on "Add", "Not this device" is a plain button at least 16 dp away, the code is one text node of at least 32 sp, and it is announced once (concept UX-5).

### D5 Kiosk during an invite

While `invite` is `Showing` or `Joined`, the auto-lock timer does not run, the window asks for about 10 % brightness ("Make code brighter" raises it), and the window is secure through the built `SecureWindow.kt` (one more reason next to the pairing code and the keyguard). Every end restores the kiosk brightness and restarts the 30 s timer. The pause is bounded by the core's deadlines (5 + 2 minutes); a stuck screen cannot keep the kiosk open longer because the core ends the invite and the UI follows the state.

### D6 Copy

Reused keys: `connections.addParent`, `connections.capTitleBaby`, `invite.countdown`, `invite.qrAlt`, `invite.cancel`, `invite.dialogTitle`, `invite.check`, `invite.checkHint`, `invite.add`, `invite.decline`, `invite.refusedBusy`, `invite.refusedBurned`, `invite.refusedExpired`, `invite.refusedUnnamed`, `invite.refusedUnsupported`, `manage.notice`. New keys (en master, 19 locales machine-translated, none critical): the scan hint on the baby unit, the places hint above the code, "Nobody confirmed. Show a new code to try again.", "{name} was added.", "Added today at {time}", "Show new code" if no shared key exists.

The owner confirmed slightly different sentences for expired, burned and busy in the question round. One wording per meaning across both invite paths wins (fewer strings to translate and to learn); the existing sentences are kept.

### D7 Add time on the row

The platform stores the wall-clock add time with the pairing (`StoredPairing`, sealed like the rest) when the hub reports "added", and the row shows "Added today at {time}" for 24 hours. It is display only: no rule depends on it, so it stays out of the core. An add through a parent's invite gets the same line (same event).

### D8 Web client

No production change. A browser joins with the web client's scanner; the baby unit's code is the same invite text. A link that opens the web client was considered and rejected (see below).

## Risks / Trade-offs

- **S1: a person at an unlocked baby unit without a screen lock adds a listener at night** (babysitter, older sibling). Accepted by the owner (Q8). Mitigation: notice on every connected parent device, the add time on the row, "Tonight: N changes". Residual: if no parent device is connected at that moment, nobody is told until one connects and reads the count.
- **Photographed code:** defended by the check code and the burn rule, as for the parent's invite. Residual: a person who does not compare the codes taps "Add" for the wrong device; the name and "Forget" on the row are the way back.
- **Auto-lock pause:** the unlocked list is open up to 7 minutes if the baby unit is left alone with a code on screen. The screen offers only "Cancel" then, and the confirmation needs a device that proved the code.
- **Count lost on restart:** "Tonight: N changes" starts at 0 when the hub starts (`hub/mod.rs:644`), so an add before an app restart can drop out of the count that a parent sees later (existing gap, concept B8).
- **Merge hotspot:** `hub/invite.rs` and `ManageParentsScreen.kt` are quiet now (no open PR touches them after #396); check again before the start (AGENTS.md §10.3).

## Discarded alternatives

- **Require a screen lock on the baby phone for "Add parent device"** (Q8 b). Pros: closes S1. Cons: many baby units are old phones without a lock; the feature would fail in the emergency it is built for; whoever holds the unlocked baby unit can already stop monitoring.
- **A QR code that is an `https` link opening the web client.** Pros: a friend without the app scans with her camera and is in. Cons: the PSK would sit in a URL (browser history, share sheets, link previews), against AGENTS.md §7.2. Rejected; the web client's own scanner serves the case.
- **Copyable invite text during monitoring**, as on Home. Cons: text travels over messengers and turns a physical scan into a remote invite (`DEFERRED`).
- **A connected manager may confirm the baby unit's invite.** Cons: the person who shows the code sees the device that scans; a remote parent does not.
- **A reserved `LinkId` for the baby unit** and **a second pairing path**, see D1.
- **Device name in the parents' notice.** Cons: a new wire field, and names on lock screens and in notifications (`parent-manager` notice rule).
- **Sound or vibration on "Add".** Cons: the child sleeps next to the baby unit (kiosk rule).

## Role review

Product Owner, Technical Architect, Security/Privacy Architect and UX reviewed the concept (concept §8, §9, 2026-12-19) and the party case (2026-12-22). Critical Reviewer and Security round for this change (2026-12-22): no CRITICAL, 6 IMPORTANT, all accepted: fail-closed alive sign (D3), `lapse_invite` and the other `Open.by` sites (D1), the list requirement of `link-supervision`, the `parent-invite` requirements that became wrong (lock state, limits, notices), the missing scenarios (no parent connected, monitoring stops, rejoin window, no name, lock screen), the restart residual. Minor findings accepted: one answer input, `SecureWindow` reuse, a test that the new tags never skip the unlock (`gatedFor`). Not accepted: dropping the add-time line (the owner confirmed it, Q7).
