# Tasks

Briefs for the `implementer` sub-agent. Each slice is vertical (core → platform → UI) and starts with a red test at the seam of the example map, marked `// spec: <capability>/<scenario-slug>`; the implementer stops after the red test and the planner confirms solid red before the green step. Guard tests for built behaviour need no red stop.

- **Layer rules:** invite logic only in the Rust core (`hub/invite.rs`); the platform forwards inputs, events and the kiosk lock; the UI renders `ui-contract` only; copy only in `locales/*.json` (reuse the `invite.*` keys, design D6; no critical keys); no new dependency; the invite text never reaches a log, Intent, URL, notification or `toString`.
- **Start:** Q13 of the example map answered; overlap check against open PRs for `hub/invite.rs`, `ManageParentsScreen.kt` and `InviteScreen.kt` (AGENTS.md §10.3); first command in the worktree `git fetch && git rebase origin/main`.

## 1. Slice: add at the baby unit (parent-invite: grandma-is-added-at-the-cot, add, both-places-held, ten-parent-devices-saved-failure, mum-s-invite-is-open-failure, the-baby-unit-s-invite-is-open-failure)

- [x] 1.1 Red: Kotlin acceptance DSL (`apps/android/test-fixtures/…/AcceptanceParentInvite.kt`, a third device joins): baby unlocked taps "Add parent device", the joiner scans, the baby confirms, the row says "Connected now."; with two connected the row says places full and nobody drops; ten saved gives no code; busy in both directions. Core unit tests in `hub/tests/` for `Inviter::BabyUnit` (request, offer event, joined event, add; the invite survives with no parent connected and when a parent drops; a rejoin window next to it). The simulation canary covers the invite text from this slice on.
- [x] 1.2 Green core: `enum Inviter { Parent(LinkId), BabyUnit }`, `HubInput::{RequestLocalInvite, AnswerLocalInvite, LocalInviteAlive}`, local invite events (design D2), `Inviter` in `InviteNeeded`/`OpenInvite`/`asked`, `inviter_can_decide` for the baby unit (design D1, D3); ffi mirror; `just api-snapshot`.
- [x] 1.3 Green Android: platform glue (`HubInviteMaker`, `InviteRuns`), `BabyMonitorState.invite: InviteUi?`, button, code screen and confirmation in `ManageParentsScreen` with the shared composables (design D4), test tags, locale keys in 20 locales.
- [x] 1.4 Commit with the tests green

## 2. Slice: only the baby unit answers, refusals (parent-invite: a-stranger-scanned-a-photo-of-the-code-attack, two-devices-on-one-code-attack, a-parent-device-cannot-confirm-it-failure-guard, nameless-device-at-the-baby-unit-failure-guard, nobody-answers-failure, device-waiting-for-the-baby-unit-hears-nothing-failure-guard)

- [x] 2.1 Red: core unit tests: a parent's `invite_confirm` and `invite_cancel` are ignored for a baby-unit invite and `AnswerLocalInvite` for a parent's invite; decline, 2-minute timeout and burn store nothing and tell the joiner; the pending link gets no audio, alert or status. DSL for the visible sentences.
- [x] 2.2 Green: the rules in `hub/invite.rs`; refusal sentences and "Show new code" on the baby screen.
- [x] 2.3 Commit with the tests green

## 3. Slice: ends of the invite (parent-invite: code-runs-out, baby-unit-locked-while-the-code-shows-failure, the-screen-stops-reporting-failure-guard, monitoring-stops-failure, app-restarts-failure, no-copy-no-share-failure-guard; pairing: no-copyable-text-while-monitoring)

- [x] 3.1 Red: core unit tests with the test clock (5 minutes, cancel, 15 s without the alive sign, "Add" with a stale sign or after a deadline stores nothing, stop of monitoring). Then Robolectric: the screen sends the alive sign while composed and the cancel on kiosk lock, screen off and leaving; no copy/share/save action; the window is secure (`SecureWindow`).
- [x] 3.2 Green: the cancel paths in the platform and the screen.
- [x] 3.3 Commit with the tests green

## 4. Slice: kiosk during an invite (device-setup: code-on-screen-for-a-minute, brightness-restored-after-the-invite, silent-invite-failure-guard)

- [x] 4.1 Red: Robolectric: no auto-lock after 60 s with the code in front, lock 30 s after the invite ended; brightness request about 10 %, "Make code brighter", restore on every end; no haptic or sound call.
- [x] 4.2 Green: auto-lock pause and brightness in `BabyMonitorScreen`/`ManageParentsScreen` (design D5).
- [x] 4.3 Roborazzi: record the code and confirmation baselines in the pinned build image only
- [x] 4.4 Commit with the tests green

## 5. Slice: visible to the parents (parent-invite: added-at-the-baby-unit, babysitter-adds-her-own-phone; link-supervision: added-tonight, removed-and-pending-devices-stay-off-the-list)

- [x] 5.1 Red: DSL: the second parent device shows the notice without the name; core unit test that an add by the baby unit counts as a change; row line "Added today at 19:31" with the test clock (and the Q13 answer after midnight).
- [x] 5.2 Green: add time in `StoredPairing` (design D7), the row line, locale keys.
- [x] 5.3 Commit with the tests green

## 6. Slice: baby phone without a screen lock, web (parent-invite: no-parent-device-is-connected, a-parent-device-drops-while-the-code-shows, a-rejoin-window-is-open, over-the-system-lock-screen-failure-guard, baby-phone-without-a-screen-lock, web-baby, friend-joins-in-the-browser, camera-app-failure-guard)

- [x] 6.1 Guard tests: Robolectric: without a secure lock the entry is offered after hold-and-slide, with one `gated()` asks first, over the keyguard the action is absent, and `baby_add_parent` is not in `WithoutUnlock` and does not start with `manage_` (`gatedFor`); web: the baby screen offers no add while monitoring; Vitest on the web controller: the joiner shows its check code, waits and handles "not accepted"; core: the invite text does not parse as a URL.
- [x] 6.2 Commit

## 7. Close

- [x] 7.1 Gate: one step in the AC-12 pairing journey (Maestro, by test tags): the baby unit adds a second parent during monitoring; quick run with `GATE_MULTI_STEPS`
- [x] 7.2 Docs: `docs/concept/threat-model.md` (S1), AGENTS.md §9 "Remote pairing" row (baby-unit invite as the second exception), `docs/backlog.md` (delete the `baby-unit-invite` item), glossary rows in `openspec/glossary/parent-invite.md`; at archive, extend the Purpose of `openspec/specs/parent-invite/spec.md` by hand (a delta cannot change it): the baby unit may invite too
- [x] 7.3 `refactor-scout` in diff mode, then `just spec-check`, `just mutants`, `just lint`, `just test` once
- [x] 7.4 Owner on a device: add a phone at the baby unit with a real camera in a dark room (added to "Manual tests" in `docs/backlog.md`) (open; tracked there, not done at archive time)
