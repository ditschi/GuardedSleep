# Tasks

Briefs for the `implementer` sub-agent. Each slice is vertical (core → platform → UI) and starts with a red test at the seam of the example map, marked `// spec: <capability>/<scenario-slug>`; the implementer stops after the red test and the planner confirms solid red before the green step.

- **Layer rules:** status logic only in the Rust core (`hub`); the platform joins statuses with saved names; the UI renders `ui-contract` only; copy only in `locales/*.json` (no critical keys, no list separator as a UI literal); no new dependency.
- **Stack:** after PR #369 and after `one-quiet-rule` merged; first command in the worktree `git fetch && git merge origin/main` (once; no rebase once a PR exists). Overlap check against open PRs before the start (AGENTS.md §10.3).

## 1. Slice: status per parent device (link-supervision: both-parents-connected, dad-drops-past-his-grace-period, last-parent-away, probe-is-not-allowed-failure-guard, waiting-in-the-join-window, stopped-on-the-parent-device, needs-pairing-again, lasting-failure-has-no-allow-failure-guard, no-status-outside-monitoring)

- [x] 1.1 Red: Kotlin acceptance DSL (`AcceptanceLinkSupervision.kt`, two-device harness, host core): the row sentences at 19:01, 20:00, 22:03, 22:05, during the probes (22:05–22:06, 22:15), for the last parent away, stopped, needs-pair-again, lasting failure and no session; core unit tests for the precedence of design D2 (also: `PlacesFull` clears when a grace ends, M2 window with no parent trusted).
- [x] 1.2 Green: `emit_status(now)`, `HubLinkState::{Allowed, PlacesFull}` (unit variants); ffi/wasm mirrors and `apps/web/src/lib/contract/models.ts` (exhaustive switches); `ConnectionUi.status`; row sentence in `RoleList` rows; locale keys in all 20 locales (en master, others machine-translated).
- [x] 1.3 `just api-snapshot`; bless sim traces and insta snapshots that name `released`, review the diff by hand. No new conformance vector (sim traces and insta only); if one is unavoidable use a second vector file, the first has 492 bytes of room
- [x] 1.4 Commit with the tests green

## 2. Slice: Allow (link-supervision: dad-is-allowed-back, allowed-window-ends-unused, allow-opens-every-released-device, allow-on-the-baby-unit-is-not-a-parent-rejoin, nothing-to-tap-that-disconnects-failure-guard)

- [x] 2.1 Red: DSL: baby taps Allow on Dad's row at 22:10, Dad connects at 22:11; unused window ends at 22:12 with no sound; Grandma's row also allowed; the 6 parent rejoins stay used up; no Allow on a connected or places-full row.
- [x] 2.2 Green: "Allow" on `Released` rows calls `reopen_join`; a Robolectric table test maps every `ParentDeviceStatus` to its sentence and Allow yes/no.
- [x] 2.3 Commit with the tests green

## 3. Slice: list rows (link-supervision: removed-and-pending-devices-stay-off-the-list)

- [x] 3.1 Guard test at `ConnectionBook` (the list's source): a tombstone (also a former child-state lease holder; do not assert the lease) and a pending invite link give no row.
- [x] 3.2 Commit

## 4. Slice: names and the join button (pairing: every-connected-name, nobody-connected, no-names-over-the-lock-screen-failure-guard, join-button-gone-from-the-baby-unit, someone-else-paired-first)

- [x] 4.1 Red: DSL for "Connected: Mum's phone, Dad's phone" and after Dad's release; Robolectric: no `baby_let_another_join`, the parent keeps `parent_let_another_join`, over the keyguard the count only (keyguard count in `Entry.kt`).
- [x] 4.2 Green: `connectedNames` (design D4, not in `toString`, not in logs and not in the debug inject receivers); remove the baby button (the `letAnotherJoin` key stays for the parent); entry label "Parent devices" (D5).
- [x] 4.3 Gate: AC-13g and `maestro/open-rejoin-window.yaml` open the rejoin from the parent (design D7); `LetAnotherJoinTests` parent case only plus a baby Allow case. `scripts/poc/gate.sh` is also edited by `one-quiet-rule`: resolve conflicts row by row, keep both sides.
- [x] 4.4 Roborazzi: re-record the monitor and Parent devices baselines in the pinned build image only
- [x] 4.5 Commit with the tests green

## 5. Slice: parent hint (connection-status: hint-with-the-prompt, no-hint-before-the-prompt)

- [x] 5.1 Red: DSL, parent offline from 22:00, hint absent at 22:04, present at 22:05.
- [x] 5.2 Green: line in the prompt card and troubleshooter (Android and web parent), non-critical key (design D6).
- [x] 5.3 Commit with the tests green

## 6. Close

- [x] 6.1 Glossary rows (`openspec/glossary/link-supervision.md`, `pairing.md`, `connection-status.md`) for the new DSL verbs
- [x] 6.2 Quick gate run of AC-13g (`GATE_MULTI_STEPS`) (emulator gate passed in CI on PR #389, 2026-12-21)
- [x] 6.3 `just spec-check`, `just mutants`, `just lint`, `just test`
