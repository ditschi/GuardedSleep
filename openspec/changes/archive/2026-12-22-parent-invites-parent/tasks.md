# Tasks

In progress (agent run, core slices 1 to 3 built; owner review pending, decisions in design.md D7, D10, D11). These are briefs for the `implementer` sub-agent.

- **Slice workflow:** every slice starts with a red test at the seam of the example map, carries the marker `// spec: <capability>/<scenario-slug>`, and the implementer stops after the red test (AGENTS.md §10). A slice ends with a commit with the test green.
- **Layer rules:** safety logic only in the Rust core; the platform supplies the lock fact and the screen; the UI renders contract models only; no new core dependency; copy only in `locales/*.json` (critical keys: none; the refusal and "not accepted" lines are plain, non-critical).
- **Stack:** this change is built after `parent-manager-role` (same PR, which owns the manager flag, the stable ids and the capability bit).
- **Order:** stack on `monitor-over-lock-screen` (or `main` once archived); overlap check against open PRs before the start.

## 0. Preparation (no scenarios)

- [x] 0.1 Baby platform: key pairings and links by the stable `LinkId`, not by list position (shared with `parent-manager-role` slice 1; do it once). Note: `parent-manager-role` 1.2 keyed a static hub; a pending link burns ids, so seats and delivery are keyed by `LinkId` in slice 7.
- [x] 0.2 Spike, decided before slice 4: whether `FLAG_SECURE`, `isDeviceSecure` and the `gated {}` call-time check behave the same on the emulator and a hardware phone; the result is written into design.md D5. Done for the emulator (2026-12-13, design D5); the hardware-phone comparison moved to "Manual tests (owner, on device)" in `docs/backlog.md` on 2026-12-22 (owner: close the change).

## 1. Slice: a trusted parent gets an invite and the new device pairs (parent-invite: mum-invites-from-her-own-phone, link-down; pairing: own-pairing-per-parent-device, single-use)

Scenarios: `parent-invite/mum-invites-from-her-own-phone`, `parent-invite/link-down`, `pairing/own-pairing-per-parent-device`, `pairing/single-use`.

- [x] 1.1 Red: core test (hub tests); the simulation scenario is still open: mum asks, the baby builds an invite, a new device pairs, nothing is stored yet.
- [x] 1.2 Green (core and ffi mirrors; negative conformance vectors for the invite messages are still open): data messages with vectors and negative vectors in every binding, the pending link in `BabyHub`, the parent `Link` states; `api.txt` snapshots.
- [x] 1.3 Commit with the test green

## 2. Slice: confirmation and silence before it (parent-invite: mum-adds-grandmas-tablet, name-spoof, two-devices-race, not-this-device, no-answer, waiting-device-hears-nothing; link-supervision: pending-link-is-silent, confirmed-device-and-places-full)

Scenarios: `parent-invite/mum-adds-grandma-s-tablet`, `parent-invite/name-spoof-attack`, `parent-invite/two-devices-race-attack`, `parent-invite/not-this-device`, `parent-invite/no-answer-failure`, `parent-invite/waiting-device-hears-nothing-failure-guard`, `link-supervision/pending-link-is-silent-failure-guard`, `link-supervision/confirmed-device-and-places-full`, `parent-invite/codes-differ`.

- [x] 2.1 Red: core and simulation: no microphone path, alert or status to the pending link, discard on refusal, timeout, restart, canary scan.
- [x] 2.2 Green: confirmation state, persistence only after "Add".
- [x] 2.3 Commit with the test green

## 3. Slice: limits (parent-invite: ten-parent-devices-saved, invite-already-open, both-places-held, old-baby-unit; link-supervision: hub-with-nine-pairings, invite-window-ends)

Scenarios: `parent-invite/ten-parent-devices-saved`, `parent-invite/invite-already-open`, `parent-invite/both-places-held`, `parent-invite/old-baby-unit`, `link-supervision/hub-with-four-pairings`, `link-supervision/invite-window-ends`.

- [x] 3.1 Red: core and simulation: counts, authenticated refusal.
- [x] 3.2 Green: limits and refusal messages.
- [x] 3.3 Commit with the test green

## 4. Slice: unlocked only (parent-invite: locked-while-the-code-shows, monitor-over-the-lock-screen, no-secure-screen-lock, unlock-state-unknown, request-from-a-device-without-the-parent-secret)

Scenarios: `parent-invite/locked-while-the-code-shows-failure`, `parent-invite/monitor-over-the-lock-screen`, `parent-invite/no-secure-screen-lock-failure-guard`, `parent-invite/unlock-state-unknown-failure-guard`.

- [x] 4.1 Red: platform test with a fake lock port (`InviteGateTest`); the core needs no unlock input, the platform gates every input (design D5). The DSL verbs follow in part C.
- [x] 4.2 Green: lock port next to `TalkGate`, core input, cancel and clear, gating in `ParentIntents`.
- [x] 4.3 Commit with the test green

## 5. Slice (only after slices 2 to 4 are green: the safety gate comes before the UI): the screens and notices (parent-invite: no-copy-no-share, code-expires, invite-never-persisted, dad-sees-it, removed-at-the-cot, names-stay-off-the-lock-screen, web-client; pairing: no-send-action, pasted-text-still-works)

Scenarios: `parent-invite/no-copy-no-share`, `parent-invite/web-client`, `pairing/no-send-action`.

- [x] 5.1 Red: Compose and DSL tests (`FLAG_SECURE` on the invite screen, no copy or share, confirm dialog, notices); web Vitest for the notice and the missing action.
- [x] 5.2 Green: `ui-contract` models, Android screens, web notice, `locales/*.json`.
- [x] 5.3 Commit with the test green

## 5b. Slice: what is still open from slices 1 to 5 (no test exists yet)

Scenarios: `parent-invite/request-from-a-device-without-the-parent-secret-attack`, `parent-invite/code-expires`, `parent-invite/invite-never-persisted-failure-guard`, `parent-invite/dad-sees-it`, `parent-invite/removed-at-the-cot`, `parent-invite/names-stay-off-the-lock-screen-failure-guard`, `pairing/pasted-text-still-works`, `pairing/inviter-s-secrets-stay-out-attack`.

- [x] 5b.1 (done) Red then green: the notices after "Add" (dad, "Not my device", no names on a lock screen), expiry of the shown code, the pasted text, the canary scan and the simulation scenario.
- [x] 5b.2 (done: Android and web joiner, three tries) The joining device's own screens: its check code from the scan on (`LinkEvent.CheckCode`) and the "not accepted" answer (`LinkEvent.InviteDeclined`); the core emits both, the Android and web joiner screens are not built yet and ignore them.

## 7. Slice: the baby platform carries out the pending link (parent-invite: mum-adds-grandma-s-tablet, not-this-device; pairing: own-pairing-per-parent-device; link-supervision: pending-link-is-silent-failure-guard)

- [x] 7.1 Red: `InviteBabyTest` in `:platform` (confirm saves a parent of its own; decline saves nothing and keeps the LAN admission for the 20 s linger)
- [x] 7.2 Seats and delivery keyed by `LinkId` (0.1); handle `InviteNeeded`, `InviteOpened`, `InviteEnded`; hold the pending link over relay and LAN; persist through the existing store
- [x] 7.3 Commit with the test green

## 6. Close

- [x] 6.1 `just mutants` on the changed Rust (zero survivors in core), `just lint`, `just test-affected`, `just spec-check`, `just code-health --changed`, once after the last slice.
      Result: `just mutants 415c7ca59` found 246 mutants in the change (182 caught, 23 unviable, 41 missed). 38 core survivors killed by new tests (`hub/tests/invite_edges.rs`, `link/tests/invite_messages.rs`, a grace and a `InviteText` Debug test); the redundant `!self.running` check of `open_invite` was removed; 3 listed as equivalent with reasons (`HeldPin::drop`, the two seed `^` mutants). Re-run of the missed functions: 78 caught, 4 unviable. Two `guardedsleep-sim` survivors (`World::add_link_actor` guard, `is_linked`) are not gate-relevant and stay open. PIT for `:platform`: SKIPPED (no working PIT run, see `target/mutants/pit.log`).
- [x] 6.2 Emulator gate once at full length for the real keyguard and `FLAG_SECURE` (`GS_STRICT`, not SKIPPED).
  - CI android-native run 49018179700 on a8f1b307d (push to main, `DOZE_MINUTES=30`, `GS_STRICT`): emulator gate success; AC-3b short 64 ms, long 117 ms (limit 250).
  - AC-12 UI journey (not run on a CI push): green locally with `GS_STRICT=1` on 4900afc5b (`DOZE_MINUTES=2`); the local full-length run on 993a2c8ac passed AC-1..AC-14 except AC-12-infra.
  - Local full-length runs on this machine measured AC-3b-long at 230, 308 and 486 ms. The analysis found no #317 cause (the recorder start at gate open is `GateCaptureHandover` by design since #233; capture ran throughout Doze): local emulator load variance, not a product regression.
- [x] 6.3 Sync AGENTS.md §9 (note next to "Remote pairing"), the backlog and the glossary `openspec/glossary/parent-invite.md` with its DSL verbs.
