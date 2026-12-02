# Tasks

Briefs for the `implementer` sub-agent. Every slice starts with a red acceptance test at the seam of the example map, carrying the marker `spec: <capability>/<scenario-slug>` (the scenario title in kebab case). The implementer stops after the red test; the planner confirms a solid red before the implementation starts (AGENTS.md §10). A slice ends with a commit with the test green. After each slice run `just test-affected` and `just code-health --changed`. Layer rules: the core hub decides places, `places_full`, the cadence and `ForgetLink`; the platform executes and maps; `app` renders `ui-contract` models only; copy only in `locales/*.json` (critical keys also in `locales/critical.json`, all 20 locales); vectors and traces re-blessed by hand and reviewed; `just api-snapshot` after binding changes, with the `api.txt`/`core.d.ts` diff reviewed. Never hand-edit screenshot baselines.

## 0. Prerequisites (planner)

- [ ] 0.1 `multi-parent-pairings` and `manage-saved-connections` are merged and archived, and `redesign-calm-ui` is archived. Rebase onto `origin/main`. Verify: `openspec validate --all --strict --no-interactive` shows no "Archive would refuse" for this change.
- [ ] 0.2 Round-2 reviews: Security Architect, Technical Architect and Critical Reviewer on this change. The originator answers every `CRITICAL`/`IMPORTANT` finding in the artifacts; open points go to the owner as an options checklist. Verify: answers in design.md "Review history".

## 1. Fixture: several parent phones

- [ ] 1.1 `TestPhones` (`apps/android/test-fixtures`) gets a list of parent phones with their own seeds, a baby seeded with N pairings, and the `FakeNet` rooms for each. Existing two-phone tests keep passing unchanged. Verify: a smoke test with three parent phones pairs all three; `just test-affected`.
- [ ] 1.2 Commit with the tests green.

## 2. Slice: five links, two places

Scenarios: `link-supervision/two-saved-parents`, `link-supervision/grandma-alone`, `link-supervision/mum-and-dad-connect`, `link-supervision/one-parent-s-phone-leaves`, `link-supervision/back-within-the-grace-period`, `link-supervision/last-parent-drops`, `link-supervision/grace-keeps-dad-s-place`, `link-supervision/nobody-listening-first-one-wins-failure-guard`.

- [ ] 2.1 Red: core unit tests and `guardedsleep-sim` scenarios (`crates/guardedsleep-sim/scenarios/`): a hub with 5 links; grandma alone is trusted; mum and dad trusted at 21:00; the grace timeline at 22:00, 22:02, 22:06; both down at 22:00 with grandma at 22:01, mum at 22:03 and dad at 22:04; three links proven in one pass never yield three trusted. Verify: the planner confirms the failures.
- [ ] 2.2 Green: split constants (design §1); `places_taken` in `BabyShared`; `refuse_places_full` closes the third attempt (the message itself comes in slice 3; here the third is released with `ReleaseReason::PlacesFull`); `other_parent` with `n >= 2`. Verify: 2.1 green; log canary passes.
- [ ] 2.3 Commit with the tests green.

## 3. Slice: "places full" (core, then Android, then web)

Scenarios: `link-supervision/grandma-starts-while-mum-and-dad-listen`, `link-supervision/forged-places-full-from-an-old-pairing-attack`, `link-supervision/stranger-probes-a-full-baby-device-attack`, `link-supervision/grandma-stays-on-home`, `link-supervision/mum-was-already-listening-failure-guard`, `connection-status/grandma-is-told-she-is-not-listening`, `connection-status/screen-off-at-the-start`, `connection-status/after-ok`, `connection-status/never-looks-monitored-failure`.

- [ ] 3.1 Red (core): protocol round-trip and negative vectors for `places_full { mac }`; sim scenarios: grandma gets it and enters the idle mode without escalation; a forged message from a PSK-only holder is ignored and the parent keeps escalating; a stranger gets nothing; mum, verified earlier in the session, ignores it and escalates; grandma never retries after dad stops. Verify: the planner confirms the failures.
- [ ] 3.2 Green (core): the message, its verification with the baby proof MAC, `LinkEvent::PlacesFull`, the idle mode only for never-verified links (design §2); at most one answer per opening per link; `ffi`/`wasm`; `just api-snapshot`. Verify: 3.1 green; `just api-check`.
- [ ] 3.3 Commit with the core tests green.
- [ ] 3.4 Red (Android): DSL test with three parent phones: grandma's device shows `parent_places_full_screen` with the critical copy, one notification with sound that stays until OK (screen off case included), OK returns to Home, no monitoring screen. Verify: the planner confirms the failures.
- [ ] 3.5 Green (Android): `ParentState.PLACES_FULL` in `ui-contract`, mapping in `LinkMapping`, the notice screen and the notification (design §4), critical keys in all locales. Verify: 3.4 green.
- [ ] 3.6 Web: the notice in the web client with a Vitest of the mapping and a Playwright check by id; contract mirror. Verify: tests green.
- [ ] 3.7 Commit with the tests green.

## 4. Slice: answer before the vibration stage

Scenarios: `link-supervision/answer-before-the-vibration-stage`, `link-supervision/parent-returns-by-itself`, `link-supervision/release-sends-no-stop-notice`, `connection-status/neutral-until-the-answer`.

- [ ] 4.1 Red: sim scenarios with the parent escalation clock: while mum and dad hold both places, grandma started at every offset within a 90 s cycle receives `places_full` within 40 s and never reaches level 2; with one place held, a released link still opens 60 s every 10 min. Verify: the planner confirms the failures.
- [ ] 4.2 Green: `FULL_PROBE_EVERY_MS = 90 s` while 2 places are held (design §3), back to the normal cadence when a place frees. Verify: 4.1 green.
- [ ] 4.3 Commit with the tests green.

## 5. Slice: forget a parent that is not connected while monitoring

Scenarios: `link-supervision/forget-b-while-a-keeps-listening`, `link-supervision/forgotten-parent-can-no-longer-connect-failure`, `link-supervision/connected-parent-is-not-dropped`, `device-setup/forget-a-parent-that-is-not-connected-during-the-night`, `device-setup/connected-parent-cannot-be-forgotten`, `device-setup/forget-a-parent-while-the-baby-device-is-not-monitoring`, `device-setup/rename-on-the-baby-device`, `device-setup/forgotten-parent-can-no-longer-connect-failure`.

- [ ] 5.1 Red: core and sim: `ForgetLink` on a released, a waiting and a recovering link while A is trusted closes it for good and A stays trusted; on a trusted link it is refused; a forgotten parent is never accepted again; a sim scenario "forget B while B talks" is refused because B is trusted; DSL: the baby sheet shows Forget for B and the "Connected now …" note for A; kill the process between the marker and the deletion and check that the next start completes the forget before the hub runs. Verify: the planner confirms the failures.
- [ ] 5.2 Green: hub input and tombstone with `LinkForgotten`/`ForgetRefused` (design §5) through the bindings; platform marker, order and start-up completion; baby sheet rules; `just api-snapshot`. Verify: 5.1 green; `just api-check`.
- [ ] 5.3 Commit with the tests green.

## 6. Slice: baby cap 5

Scenarios: `pairing/babysitter-as-fifth-parent-device`, `pairing/new-pairing-never-replaces-a-saved-one-failure`. The other scenarios of the MODIFIED "Saved pairings and connection names" (`pairing/third-baby-device-on-a-parent-device`, `pairing/forget-one-parent-device`, `pairing/default-name-on-the-parent-unit`, `pairing/renamed-connection`) keep the tests and markers of `manage-saved-connections`.

- [ ] 6.1 Red: DSL test: a baby with 4 saved adds a fifth and the 4 keep PSK and pins; a baby with 5 saved shows no invite and opens the cap sheet; a test that the Kotlin baby cap equals the core's `MAX_SAVED_PARENT_LINKS`. Verify: the planner confirms the failures.
- [ ] 6.2 Green: `RoleCaps(baby = 5)`. Verify: 6.1 green.
- [ ] 6.3 Commit with the tests green.

## 7. Slice: who is listening

Scenarios: `connection-status/who-is-listening`, `connection-status/one-of-two-connected`, `connection-status/adult-checks-the-baby-phone`, `connection-status/five-saved-two-connected`, `connection-status/other-parent-leaves`, `connection-status/own-link-down`.

- [ ] 7.1 Red: DSL test: touch-wake with mum and dad connected shows "2 of 2 parent devices connected: Mum's phone, Dad's phone"; one connected with 3 more saved names only the connected one; mum's screen shows the other-parent line with 5 saved. Verify: the planner confirms the failures.
- [ ] 7.2 Green: names from the hub status mapped to local connection names; the other-parent line for `n >= 2`; critical keys. Verify: 7.1 green.
- [ ] 7.3 Commit with the tests green.

## 8. LAN admission and TURN cap

Scenario: `link-supervision/mum-and-dad-connect` (transport part over LAN).

- [ ] 8.1 Red: a `guardedsleep-relay` test that the baby listener admits a joiner whose answer matches any of 5 admission keys, binds the socket to that link, rejects others, and takes the same number of HMAC checks whatever key matches; a server test that the TURN per-address cap admits 2 trusted links plus 1 answering attempt. Verify: tests fail on the old limits.
- [ ] 8.2 Green: the multi-key loop (design §7); the derived TURN cap with a comment and doc link; align `openspec/changes/add-offline-lan` design and tasks (5 keys per baby device on the PC relay). Verify: 8.1 green; `just smoke`; `openspec validate --all --strict --no-interactive`.
- [ ] 8.3 Commit with the tests green.

## 9. Docs (planner)

- [ ] 9.1 AGENTS.md §9 multi-parent row: up to 5 saved parent devices per baby device, at most 2 connected, a further one gets "places full". `docs/backlog.md`: the IDEA "Join notification to all paired devices" stays; add an IDEA "notice to a forgotten parent device" if not already added by `manage-saved-connections`. Verify: `just lint-text` green.

## 10. Final checks

- [ ] 10.1 `just spec-check`, `just mutants` (zero survivors in core and relay unless listed in `tools/mutants/equivalent.toml`), then `GS_SLOT_WAIT=60 GS_RUN_TIMEOUT=480 just lint` and `just test`; report every SKIPPED task.
- [ ] 10.2 `just gate` with a baby device holding 5 saved parent pairings and 2 connected for 30 minutes: record battery and bytes with the faster cadence in design "Risks", with the pass threshold the planner sets before the run. Verify: gate log and the recorded numbers.
- [ ] 10.3 `refactor-scout` in diff mode against `origin/main`; hand accepted findings to the implementer; re-run 10.1.

## Workflow follow-up

- Archive after `multi-parent-pairings`, `redesign-calm-ui` and `manage-saved-connections`, once 0.2 has no open `CRITICAL` finding.
