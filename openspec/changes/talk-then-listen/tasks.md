# Tasks

Markers follow `spec: <capability>/<scenario-slug>` (the kebab-case scenario title). Core seams: Rust unit tests next to `talk/` and `link/` plus `guardedsleep-sim` scenarios. Android seam: the acceptance DSL in `apps/android/test-fixtures` (new `AcceptanceTalkBack.kt` and `openspec/glossary/talk-back.md` for the talk verbs; parent-alerts verbs go into the existing pair). Web: Vitest on the store logic.

## 1. Slice: talk again at once, bounded by the budget (core)

Scenarios: `talk-back/talk-again-right-after-a-slip`, `talk-back/chained-presses-while-the-baby-cries-failure`, `talk-back/budget-used-up`.

- [x] 1.1 Red: arbiter unit test (release at 00:05, request at 00:06 is granted), and a `guardedsleep-sim` scenario where two parents chain presses for 10 min with a cry from minute 3 and assert an alert within 92 s; both fail on today's cooldown denial (`scripts/cargo.sh test -p guardedsleep-core talk::` and `-p guardedsleep-sim`)
- [x] 1.2 Green: remove `TALK_COOLDOWN_MIN_MS`, `cooldown()` and the `Cooldown` deny path from `talk/arbiter.rs` and `link/talk_flow.rs`; keep `TalkDenyReason::Cooldown` in `protocol/talk_wire.rs` for parsing with a test that an old `cooldown` deny still parses; update `talk/tests/admission.rs`, `talk/tests/vocabulary.rs` and blessed vectors/traces (review the diff by hand); the tests from 1.1 pass
- [x] 1.3 Commit with the tests green

## 2. Slice: budget denial on the parent offers Listen (Android, web)

Scenario: `talk-back/budget-used-up` (parent side), plus an old baby's `cooldown` shown like a budget wait.

- [x] 2.1 Red: DSL test on Android (budget used up → "available again at …" and the Listen offer); Vitest for the web store mapping of a `cooldown` deny to the budget wait
- [x] 2.2 Green: map both deny reasons to one contract state in `platform` and the web link driver; any new copy in `locales/en.json` plus all 20 locales (`just gen`); tests pass
- [x] 2.3 Commit with the tests green

## 3. Slice: 60 s after-talk listen with countdown, Stop, restart and end vibration (core + Android)

Scenarios: `talk-back/reaction-after-the-talk`, `talk-back/hold-5-s`, `talk-back/hold-12-s`, `talk-back/talk-again-while-listening`, `talk-back/stop-the-after-talk-listen`, `talk-back/end-of-the-listen-is-felt`, `talk-back/locked-phone-keeps-listening`, `talk-back/parent-was-already-listening`, `talk-back/keep-listening`.

- [x] 3.1 Red: core unit tests in `link/` for the 60 s length, the restart after a re-press, an untouched deliberate listen and the end event; Android DSL tests for the tile ("Listening · 60 s", Stop, end vibration, lock keeps it); they fail on 10 s and the missing Stop/event
- [x] 3.2 Green: `TALK_AFTER_LISTEN_MS = 60_000`; the release after a re-press re-arms `listen_until`; a new end event (design D3) through `ffi`/`wasm` (`just api-snapshot`, review the snapshot diff); `ui-contract` field for the remaining seconds; `app` tile with a Stop control (testTag `talk_after_listen_stop`) and one short vibration on the end event; copy in all locales; tests pass
- [x] 3.3 Commit with the tests green

## 4. Slice: after-talk listening on the web parent

Scenario: `talk-back/web-shows-after-talk-listening`.

- [x] 4.1 Red: Vitest on the web talk store (60 s countdown, Stop, restart); Playwright selector check by test id if the e2e talk spec covers the tile
- [x] 4.2 Green: Svelte tile and store follow the new contract; `navigator.vibrate` where available; tests pass
- [x] 4.3 Commit with the tests green

## 5. Slice: after-talk listen does not acknowledge; its end starts the alert chain (core)

Scenarios: `talk-back/parent-fell-asleep-after-talking-failure`, `talk-back/cry-ends-during-the-after-talk-listen`, `talk-back/stop-while-the-cry-goes-on`.

- [x] 5.1 Red: `guardedsleep-sim` scenario (event from 2 s, talk 3–8 s, still crying at 68 s → alert chain starts at 68 s) and core unit tests for the cry ending at 30 s (no alert) and Stop during a running event (alert at once); they fail because the listen acknowledges today
- [x] 5.2 Green: design D2 in `link/talk_flow.rs` and `link/noise_event.rs`: the talk acknowledgment ends with the talk, the after-talk listen holds the event as covered without acknowledging, its end or Stop re-evaluates the event and starts the chain from step 0; a deliberate Listen keeps acknowledging (`parent-alerts/listen-before-the-delayed-sound` stays green); bless traces after a hand review; tests pass
- [x] 5.3 Android DSL test that the alert screen appears at 68 s in the same scenario (guard over the core event); fix any platform gap it shows
- [x] 5.4 Commit with the tests green

## 6. Slice: talking never silences another parent or a fault alarm (core)

Scenarios: `talk-back/other-parent-keeps-alerts`, `talk-back/link-loss-during-the-after-talk-listen-failure`, `talk-back/battery-warning-during-the-after-talk-listen`.

- [x] 6.1 Guard: `guardedsleep-sim` scenario with two parent links for the other-parent alert and the link loss, and a core test for the battery warning during the listen; no red stop needed if they pass on the slice-5 code, a failing one is fixed here
- [x] 6.2 Commit with the tests green

## 7. Slice: a pause closes the gentle window (core + Android)

Scenarios: `parent-alerts/pause-during-the-gentle-window-shows-one-banner`, `parent-alerts/quiet-end-after-a-pause-in-the-window-reopens-it`, `parent-alerts/end-after-a-pause-in-the-window-leaves-it-closed`, `parent-alerts/restart-during-a-pause-restores-no-window-failure`.

- [x] 7.1 Red: core unit tests in `link/` (pause inside the window closes it and persists the close; quiet end reopens until 04:10; End leaves it closed; restore after restart yields none) and an Android DSL test for the single banner; they fail because `on_start_pause` leaves the window open
- [x] 7.2 Green: design D4 in `link/noise_event.rs` and `link/soft_window.rs`; Android and web banners follow the core state with no platform rule; tests pass
- [x] 7.3 Commit with the tests green

## 8. Slice: Pause on a running soft alert (Android guard)

Scenarios: `parent-alerts/pause-a-soft-alert`, `parent-alerts/pause-a-soft-alert-from-the-notification`.

- [x] 8.1 Guard: two DSL tests over the two-device harness (alert screen and notification action on a locked phone); a red result is fixed in this slice
- [x] 8.2 Commit with the tests green

## 9. Closing checks

- [ ] 9.1 `git fetch && git rebase origin/main`, then `just test-affected`, `just lint-code`, `just fmt-check` and `just spec-check` pass; `openspec validate --all --strict` passes
- [ ] 9.2 `just mutants` on the changed core shows zero survivors (or entries in `tools/mutants/equivalent.toml` with a reason); refactor-scout diff pass and its accepted findings done
- [ ] 9.3 Critical Reviewer pass over the core diff (D1, D2, D4); every `CRITICAL`/`IMPORTANT` finding answered in the PR

## Workflow follow-up

- Open the PR with Auto-fix and rebase auto-merge; CI judges the emulator gate.
- Archive the change after merge (`/openspec-archive-change`), which renames "Talk cooldown and budget" to "Talk budget" in `openspec/specs/talk-back`.
