# Tasks

Briefs for the `implementer` sub-agent. Every slice starts with a red acceptance test at the seam of the example map, carrying the marker `spec: <capability>/<scenario-slug>` (the scenario title in kebab case), and ends with a commit with the test green. After each slice run `just test-affected`. Layer rules: core decides places, busy and in-place forget; `platform` executes and stores; `app` renders `ui-contract` models only and never imports binding types; copy only in `locales/*.json` (new keys in all locales, `machineTranslated`); stable snake_case testTags (design §10). Never hand-edit screenshot baselines.

## 0. Prerequisites (planner)

- [ ] 0.1 `multi-parent-pairings` is merged to `main` and `redesign-calm-ui` is archived; `alpha-field-test-feedback` 6.9 (equal-weight stop dialog) is merged. Rebase this branch onto `origin/main`; `openspec validate --all --strict --no-interactive` shows no "Archive would refuse" for this change. Verify: the validate output.
- [ ] 0.2 Role reviews before code (AGENTS.md §6): Security Architect (design review flags S1–S6), Technical Architect (T1–T3) and Critical Reviewer (prior decisions of `multi-parent-pairings` and `redesign-calm-ui`, the security model). The originator answers every `CRITICAL`/`IMPORTANT` finding in the artifacts; unresolved points go to the owner as an options checklist. Verify: the answers are recorded in design.md "Review history".

## 1. Slice: five saved per role, no overwrite

Scenarios: `pairing/third-baby-device-on-a-parent-device`, `pairing/fifth-parent-device-on-a-baby-device`, `pairing/new-pairing-never-replaces-a-saved-one-failure`.

- [ ] 1.1 Red: Kotlin acceptance DSL over TestPhones (`apps/android/test-fixtures`, test in `apps/android/app/src/test/.../acceptance/`): a parent with 2 saved adds a third; a baby with 4 saved adds a fifth and all 4 earlier pairings keep their PSK and pins; a baby with 5 saved shows no invite. Verify: the tests fail only on the cap.
- [ ] 1.2 Green: `PairingStore.MAX_PER_ROLE = 5` (slots 2–4 created empty, existing slots kept); expose `AppState.connectionCap` through `ui-contract` (web contract mirror in `apps/web/src/lib/contract/models.ts`); keep the baby slot rule `pairAgainSlot ?: freeId`; `RolePairingsTest` updated, not deleted. Verify: 1.1 green, `just test-affected`.
- [ ] 1.3 Commit with the tests green.

## 2. Slice: LAN admission and TURN cap for five pairings

Scenario: `link-supervision/five-saved-two-connect` (transport part).

- [ ] 2.1 Red: a `guardedsleep-relay` test that the LAN admission of a baby device with 5 saved parent pairings admits a joiner whose answer matches any of the 5 admission keys and rejects others; a server test that the TURN allocation cap per client address allows the allocations of 2 connected parents with 5 saved pairings. Verify: tests fail on the old limits.
- [ ] 2.2 Green: admission tries up to 5 keys (`add-offline-lan` design, `gs-relay-admit/2` where present); re-size the server's TURN per-address cap; document both numbers with a comment and doc link. Verify: 2.1 green; `just smoke`.
- [ ] 2.3 Commit with the tests green.

## 3. Slice: the connection sheet

Scenarios: `device-setup/travelling`, `device-setup/managing-a-connection-from-home`, `device-setup/row-starts-the-connection`, `device-setup/same-sheet-in-settings`, `device-setup/sheet-on-the-baby-device`.

- [ ] 3.1 Red: Robolectric UI journey (`apps/android/app/src/test/.../journey/`): 3 saved parent connections; tap ⋮ on "Grandma's" opens the sheet with Rename, Connect automatically, "Forget this baby device…", Close and starts nothing; tapping the row starts it; the same sheet from Settings › Connections; on the baby role no "Connect automatically". Verify: fails because there is no ⋮.
- [ ] 3.2 Green: a `ConnectionSheet` composable used by `RoleHomeScreens.kt` and `SettingsScreen.kt` `ConnectionsPage`; ⋮ button 48 dp with label `native.ui.connections.more` and a TalkBack custom action; "Connect automatically" wraps the existing set/clear default; focus rules of design §1; testTags of design §10; copy keys in all locales. Maestro flows (`apps/android/maestro`) updated by id. Verify: 3.1 green; Roborazzi shots re-recorded in the pinned image only.
- [ ] 3.3 Commit with the tests green.

## 4. Slice: last used

Scenarios: `pairing/last-used-updated-by-a-verified-session`, `pairing/last-used-day-stays-private-failure-guard`, `device-setup/last-used-wording`.

- [ ] 4.1 Red: DSL test that a verified session writes today's day into the sealed record of that pairing (parent and baby hub link); a JVM test of the wording for today, yesterday, 12 days and never; the simulation log canary extended to a session that writes the day. Verify: tests fail.
- [ ] 4.2 Green: `lastUsedDay` in the sealed record (optional when reading), written once per session per pairing on the first verified link (design §3); redacted in `toString`; `ConnectionUi.lastUsedDay`; plural keys. Verify: 4.1 green; `scripts/cargo.sh test -p guardedsleep-sim` (canary) green.
- [ ] 4.3 Commit with the tests green.

## 5. Slice: a full role is explained

Scenarios: `device-setup/four-saved`, `device-setup/five-saved`, `device-setup/make-room-for-a-new-device`, `device-setup/baby-device-full`.

- [ ] 5.1 Red: UI journey: 4 saved → no count line, scan opens; 5 saved → "5 of 5 saved" and the cap sheet instead of the scan; forget "Travel cot" in the cap sheet through the confirmation, then "Set up new devices" enabled and the scan only on tap; baby with 5 saved → no invite, cap sheet for parent devices. Verify: fails.
- [ ] 5.2 Green: the add button always visible (remove the `canAdd*` hiding), `home_cap_line_{role}`, `CapSheet` sorted least recently used first, the connection in use without Forget; the cap from `AppState.connectionCap`. Verify: 5.1 green.
- [ ] 5.3 Commit with the tests green.

## 6. Slice: forget confirmation and managing while monitoring

Scenarios: `pairing/forget-a-connection-that-is-not-in-use`, `pairing/forget-on-the-baby-unit`, `pairing/other-role-kept`, `device-setup/clean-up-during-the-night`, `device-setup/connection-in-use-is-locked`, `device-setup/stop-from-the-sheet-asks-first-failure`, `device-setup/forget-a-baby-device-on-the-parent`, `device-setup/forget-the-default-connection`, `device-setup/looking-for-how-to-cut-off-a-lost-phone`.

- [ ] 6.1 Red: DSL test: the parent monitors "Nursery", renames and forgets "Grandma's", and the link of "Nursery" never drops; UI journey: the sheet of "Nursery" shows the locked note and Stop; Stop opens the stop confirmation, monitoring stops only on confirm and the sheet reopens on Home; the forget dialog texts and equal-size buttons (same width and height at 100 % and 200 % font scale); the default note; the lost-device hint. Verify: fails.
- [ ] 6.2 Green: Settings › Connections reachable while monitoring (remove the read-only page and `readOnlyNote`); `ForgetDialog` on the shared equal-weight button row of `StopMonitoringDialog`; side-specific bodies; the one-shot "reopen sheet" in `AppState`; Forget pairing only cancels snooze and restores DND when no pairing is left in the role (spec). Verify: 6.1 green.
- [ ] 6.3 Commit with the tests green.

## 7. Slice: forget all

Scenarios: `pairing/device-given-away`, `pairing/unreadable-record-deleted-too-failure`, `pairing/forget-all-while-monitoring`, `device-setup/forget-all-confirmation`.

- [ ] 7.1 Red: DSL test with 2 parent and 3 baby pairings: forget all deletes all 5 files and Keystore aliases (fake Keystore), settings unchanged; one record made unreadable is deleted with its alias; while monitoring nothing is deleted and "Stop monitoring first." is shown; UI test of the confirmation counts. Verify: fails.
- [ ] 7.2 Green: `RolePairings.forgetAll()` (design §8), `settings_forget_all` at the bottom of Settings › Connections, `dialog_forget_all`. Verify: 7.1 green.
- [ ] 7.3 Commit with the tests green.

## 8. Slice: places and the busy outcome (core first)

Scenarios: `link-supervision/two-saved-parents`, `link-supervision/five-saved-two-connect`, `link-supervision/third-parent-starts`, `link-supervision/busy-parent-never-looks-monitored-failure`, `link-supervision/after-ok`, `link-supervision/a-place-becomes-free`, `link-supervision/stranger-probes-a-full-baby-device-attack`.

- [ ] 8.1 Red: core unit tests and `guardedsleep-sim` scenarios (`crates/guardedsleep-sim/scenarios/`): hub with 5 saved, A and B trusted at 21:00, C pin-proven at 21:05 gets `busy` and its link is released; C's parent link goes to `busy`, raises no escalation and never reports connected; B stops at 23:00 and C stays idle; an attempt without a valid proof gets no `busy`; protocol negative tests for `busy`. Verify: tests fail.
- [ ] 8.2 Green (core): `BabyHub` up to 5 links and at most 2 places (trusted or in grace); protocol v3 `busy` (additive, validated); parent link state `busy`; vectors and traces re-blessed by hand; `ffi`/`wasm`; `just api-snapshot` and review the `api.txt`/`core.d.ts` diff. Verify: 8.1 green; `just api-check`; log canary passes.
- [ ] 8.3 Commit with the core tests green.
- [ ] 8.4 Red: DSL test over TestPhones with three parent phones: C shows `parent_busy_screen` with the critical copy, OK returns to Home, no monitoring screen. Verify: fails.
- [ ] 8.5 Green (Android): map `busy` in `LinkMapping`, the busy screen in `AlertScreens`, stop monitoring without escalation; critical key in all 20 locales. Verify: 8.4 green.
- [ ] 8.6 Web: the busy screen in the web client (`LinkAlarmScreen` sibling) with a Vitest of the mapping and a Playwright check by id. Verify: tests green.
- [ ] 8.7 Commit with the tests green.

## 9. Slice: forget a parent in place on the baby

Scenarios: `link-supervision/forget-b-while-a-keeps-listening`, `link-supervision/forgotten-parent-can-no-longer-connect-failure`, `device-setup/cut-off-a-lost-phone-at-night`, `device-setup/forget-the-only-connected-parent`.

- [ ] 9.1 Red: core and sim: hub trusts A and B, `ForgetLink(B)` closes B with a stop notice and A stays trusted with no gap; `ForgetLink` on the only trusted link is refused; B reconnecting later is never accepted and escalates with `peer_absent`; DSL: after kiosk unlock the confirmation "Forget B? A keeps listening.", and "Keep monitoring"/"Stop and forget" for the only parent. Verify: fails.
- [ ] 9.2 Green: hub input `ForgetLink` (design §5) through the bindings; `LinkController` deletes the record and key after the hub confirms; baby sheet and confirmations. Verify: 9.1 green; `just api-check`.
- [ ] 9.3 Commit with the tests green.

## 10. Slice: status for forgotten and unmonitored connections

Scenarios: `connection-status/baby-device-forgot-this-parent`, `connection-status/two-children-one-monitored`, `connection-status/unmonitored-baby-device-never-shown-as-monitored-failure`.

- [ ] 10.1 Red: DSL test: the baby forgot this parent, the parent reaches level 2 with `peer_absent` and the troubleshooter lists the new step (web: Vitest of the troubleshooter copy); UI journey: monitoring "Nursery" with "Leo's room" saved shows `home_not_monitored_{id}` and the monitor names "Nursery". Verify: fails.
- [ ] 10.2 Green: `core.peerAbsentForgottenStep` in the troubleshooter (Android and web), the "Not monitored" label and the monitored name. Verify: 10.1 green.
- [ ] 10.3 Commit with the tests green.

## 11. Docs and backlog (planner)

- [ ] 11.1 `docs/backlog.md`: delete the IDEA "Saved connections as a list … panic button" (picked up); add `REJECTED` swipe-to-delete and 90-day auto-delete with the reasons from design "Discarded alternatives"; add IDEAs: sealed "forgotten" notice (baby forgets automatically, parent only marks), connection detail page, "Not used since" hint; link the multi-baby IDEA (UC-5) to the "Not monitored" label. AGENTS.md §9 multi-parent row: 5 saved per role, at most 2 connected. Verify: `just lint-text` green.

## 12. Final checks

- [ ] 12.1 `just spec-check` (every scenario of this change has a marked test), `just mutants` on the changed Rust, then `GS_SLOT_WAIT=60 GS_RUN_TIMEOUT=480 just lint` and `just test`; report every SKIPPED task.
- [ ] 12.2 `just gate` with a baby device holding 5 saved parent pairings and 2 connecting: record battery and bytes over 30 minutes in design "Risks" (join-window cost). Verify: gate log and the recorded numbers.
- [ ] 12.3 `refactor-scout` in diff mode against `origin/main`; hand accepted findings to the implementer; re-run 12.1.

## Workflow follow-up

- Archive after `multi-parent-pairings` and `redesign-calm-ui`, once the reviews of 0.2 have no open `CRITICAL` finding.
