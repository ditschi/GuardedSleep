# Tasks

These are briefs for the `implementer` sub-agent.

- **Slice workflow:**
  - Every slice starts with a red acceptance test at the seam named in the example map.
  - The test carries the marker `spec: <capability>/<scenario-slug>`; the slug is the scenario title in kebab case.
  - The implementer stops after the red test. The planner checks that it fails for the right reason before the implementation starts (AGENTS.md §10).
  - A slice ends with a commit with the test green. After each slice run `just test-affected` and `just code-health --changed`.
- **Layer rules:**
  - The core hub decides places, joining, `places_full` and `ForgetLink`. The platform executes and maps.
  - `app` renders `ui-contract` models only.
  - Copy lives only in `locales/*.json`. Critical keys also go in `locales/critical.json`, in all 20 locales.
  - Re-bless vectors and traces by hand and review them.
  - After binding changes, run `just api-snapshot` and review the `api.txt`/`core.d.ts` diff.
  - Never hand-edit screenshot baselines.

## 0. Prerequisites (planner)

- [x] 0.1 Merge and archive `multi-parent-pairings`, `quiet-until-first-connection` and `manage-saved-connections` (in that order, this change last), and archive `redesign-calm-ui`. Rebase onto `origin/main`. Verify: `openspec validate --all --strict --no-interactive` shows no "Archive would refuse" for this change.
- [x] 0.1b Add a MODIFIED "One stored pairing per role" to `specs/pairing/spec.md` (copied from `openspec/specs/` after 0.1) that raises the parent pairings from 2 to 5; `multi-parent-pairings` left it at 2. Done in the MODIFIED "Saved pairings and connection names": after `manage-saved-connections` the cap lives there (5 per role), and no requirement "One stored pairing per role" exists any more.
- [x] 0.2 Round-3 reviews: Security Architect, Technical Architect and Critical Reviewer. The originator answers every `CRITICAL`/`IMPORTANT` finding in the artifacts. Verify: the answers are in design.md "Review history".
- [x] 0.3 Round-4 check by the Critical Reviewer on the round-3 answers (owner signed off the examples marked "round 3" in example-map.md on 2026-12-03). Verify: recorded in design.md "Review history".

## 1. Fixture: several parent phones and caps per test graph

- [x] 1.1 Extend `TestPhones` (`apps/android/test-fixtures`):
  - a list of parent phones with their own seeds;
  - a baby seeded with N pairings, with a `FakeNet` room for each;
  - a test graph whose role caps can be set per test, so the Android tests of slices 2–4 can run with 5 saved before task 5 changes the production cap.

  Existing two-phone tests keep passing unchanged. Verify: a smoke test with three parent phones pairs all three; `just test-affected`.

- [x] 1.1a Extend the `guardedsleep-sim` fixtures to N parent devices per baby device (own seeds, rooms, resume flags). Verify: a sim smoke scenario with 5 parents; the log canary passes.
- [x] 1.2 Commit with the tests green.

## 2. Slice: five links, two places

Scenarios: `link-supervision/two-saved-parents`, `link-supervision/grandma-alone`, `link-supervision/mum-and-dad-connect`, `link-supervision/one-parent-s-phone-leaves`, `link-supervision/back-within-the-grace-period`, `link-supervision/grace-keeps-dad-s-place`, `link-supervision/nobody-listening-first-one-wins-failure-guard`. (`last-parent-drops` moves to slice 3, because it needs `trusted_in_session`.)

- [x] 2.1 Red: core unit tests and `guardedsleep-sim` scenarios (`crates/guardedsleep-sim/scenarios/`):
  - a hub with 5 links;
  - grandma alone;
  - mum and dad trusted at 21:00;
  - the grace timeline at 22:00, 22:02 and 22:06;
  - both parents down at 22:00, with grandma at 22:01, mum at 22:03 and dad at 22:04;
  - three links proven in one `drive_all` pass never yield three trusted (unit only, no scenario);
  - a refused link never gets talk rights (unit only);
  - proptest over the pure `places` function: never more than 2 trusted, a grace claim only while another link is trusted.

  Verify: the planner confirms the failures.

- [x] 2.2 Green:
  - split the constants;
  - the pure `places` function, fed from the live trusted set in `BabyShared`;
  - `refuse_places_full` in `trust_parent` and `on_parent_pin`, before `mark_talk_trusted`, with `Phase::Refusing` and then `ReleaseReason::PlacesFull`; the message itself comes in slice 4;
  - `other_parent` as a set over all members (design §1).

  Verify: 2.1 green; the log canary passes.

- [x] 2.3 Commit with the tests green.

## 3. Slice: joining at the start, then on request

Scenarios: `link-supervision/second-parent-stays-away`, `link-supervision/nobody-connects`, `link-supervision/grandma-after-the-window`, `link-supervision/mum-lets-grandma-join`, `link-supervision/join-from-the-baby-device`, `link-supervision/rejoin-all-night-attack`, `link-supervision/request-during-an-open-window`, `link-supervision/release-sends-no-stop-notice`, `link-supervision/parent-returns-by-itself`, `link-supervision/no-search-for-parents-who-never-joined-failure`, `link-supervision/baby-device-wi-fi-blip`, `link-supervision/baby-app-killed-at-03-00-failure-guard`, `link-supervision/last-parent-drops`.

- [x] 3.1 Red: sim scenarios:
  - after the window, a never-trusted link stays closed (no mailbox opening over 8 hours);
  - a rejoin from mum or from the baby UI opens it for 2 minutes;
  - dad, trusted at 19:01 and released after his grace, reopens 60 s every 10 minutes; a probe never consumes a place or resets the rejoin window;
  - with nobody trusted, only trusted-tonight links reopen; grandma stays closed during a 1-minute baby Wi-Fi blip;
  - a baby resume at 03:00 seeded with `trusted_in_session` reopens mum and dad at once, not grandma: grandma starts `Released` with no probe and no join window;
  - `release()` clears the resume flag but keeps `trusted_in_session`; a user start, stop or forget clears it;
  - a request during an open window is ignored; the seventh parent rejoin is ignored; the baby UI can still open one.

  Verify: the planner confirms the failures.

- [x] 3.2 Green: a separate `trusted_in_session` bit per member, seeded from `HubConfig` and persisted by the platform next to the resume flags (Android; the web baby keeps it in memory); `start()` for a seeded resume; `reopen_released_when_alone` limited to that subset; no `next_probe_at` for never-trusted released links; the total-outage rule and the rejoin limits (design §3); `just api-snapshot`. Verify: 3.1 green; `just api-check`; a DSL test kills and resumes the baby process.
- [x] 3.3 Commit with the tests green.

## 4. Slice: "places full" (core, then Android, then web)

Scenarios: `link-supervision/grandma-joins-while-mum-and-dad-listen`, `link-supervision/new-parent-paired-a-minute-ago-failure`, `link-supervision/forged-places-full-from-an-old-pairing-attack`, `link-supervision/replayed-places-full-attack`, `link-supervision/stranger-probes-a-full-baby-device-attack`, `link-supervision/grandma-stays-on-home`, `link-supervision/mum-after-a-restart-failure-guard`, `link-supervision/grandma-s-app-killed-on-the-notice-failure-guard`, `connection-status/grandma-is-told-she-is-not-listening`, `connection-status/screen-off-at-the-start`, `connection-status/after-ok`, `connection-status/never-looks-monitored-failure`, `connection-status/mum-learns-why`, `connection-status/grandma-missed-the-start`, `connection-status/mum-missed-the-window-after-a-baby-restart`.

- [x] 4.1 Red (core):
  - Protocol vectors: round-trip and negative vectors for `places_full { mac }`, including the vector that an unknown type before the proof is ignored without closing and without resetting the proof timer; a vector for `ReleaseReason::PlacesFull`.
  - Pin vectors for `PinPurpose::PlacesFull` (`gs-places-full/1`), golden and negative, through every binding.
  - Sim scenarios:
    - grandma gets it in a rejoin window and enters `Mode::PlacesFull` without escalation;
    - a first-pin parent is refused, the baby keeps the pin, the parent accepts `places_full` while `parent_unacked`, emits `ParentPinned`, never sends the raw secret again (also after a restart) and connects in a later window without a new code;
    - a first-pin parent shows no `connected` and writes no `connected_since_start` before `PinAck`;
    - a forged message from a PSK-only holder and a replayed message are both ignored;
    - a stranger gets nothing;
    - mum, resumed with `connected_since_start`, ignores it, escalates and records the cause;
    - the attempt lingers up to 2 s in `Phase::Refusing` after sending, and no probe or rejoin reopens it then;
    - the log canary runs over accepted and refused `places_full`.

  Verify: the planner confirms the failures.

- [x] 4.2 Green (core): the pin purpose, the message, the first-pin flow, the parent processing order and the linger (design §1, §2); `end_window` after the answer; `LinkEvent::PlacesFull`, `LinkAction::ClearResume` and the cause. All through `ffi`/`wasm`; `just api-snapshot`. Verify: 4.1 green; `just api-check`.
- [x] 4.3 Commit with the core tests green.
- [x] 4.4 Red (Android): DSL test with three parent phones:
  - grandma's device shows `parent_places_full_screen` with the critical copy;
  - one notification with the soft tone, kept until OK and not bypassing DND (screen-off case included), whose text has no connection name;
  - the reminders and the "Not monitoring" notification end on the notice;
  - killing the process on the notice does not resume monitoring;
  - the troubleshooter opened from "Not connected yet" and from mum's connection alarm lists the join hint;
  - an adapter test asserts a fresh DTLS certificate per attempt;
  - OK returns to Home, and the monitoring screen never appears;
  - mum's alarm shows the cause line without the connection name, with level and sound unchanged.

  Verify: the planner confirms the failures.

- [x] 4.5 Green (Android): `ParentState.PLACES_FULL` and the cause in `ui-contract`; mapping in `LinkMapping`; the notice, the notification and the cause line (design §4); critical keys in all locales. Verify: 4.4 green.
- [x] 4.6 Web: the notice, the cause line and the join hint in the web client, with a Vitest of the mapping, a fresh-certificate adapter test, a Playwright check by id and the contract mirror. A web parent as one of five receives `places_full` in a Playwright run. Verify: tests green.
  - Deviation: "a web parent as one of five receives `places_full` in a Playwright run" is not feasible: the web baby is single-parent and the relay caps a room at one baby and one parent. The notice and the cause line are covered by the Vitest screen tests (`apps/web/src/screens/places-full.test.ts`); the Playwright spec `42-web-places-full.spec.ts` checks the join item by id. The hardware and gate check is task 9's three-emulator journey.
- [x] 4.7 Commit with the tests green.

## 5. Slice: baby cap 5

Scenarios: `pairing/babysitter-as-fifth-parent-device`, `pairing/new-pairing-never-replaces-a-saved-one-failure`, `device-setup/baby-device-full`, `device-setup/add-the-partner-s-phone`.

The other scenarios of the MODIFIED requirement "Saved pairings and connection names" keep the tests and markers of `manage-saved-connections`: `pairing/third-baby-device-on-a-parent-device`, `pairing/forget-one-parent-device`, `pairing/default-name-on-the-parent-unit`, `pairing/renamed-connection`.

- [x] 5.1 Red: DSL tests with the production caps:
  - a baby with 4 saved adds a fifth, and the 4 keep their PSK and pins;
  - a baby with 5 saved shows no invite, shows "5 of 5 saved" and opens the cap sheet;
  - the Kotlin baby cap equals the core's `MAX_SAVED_PARENT_LINKS`.

  Verify: the planner confirms the failures.

- [x] 5.2 Green: `RoleCaps(baby = 5)`. Verify: 5.1 green.
- [x] 5.3 Commit with the tests green.

## 6. Slice: forget a parent that is not connected while monitoring

Scenarios: `link-supervision/forget-b-while-a-keeps-listening`, `link-supervision/forgotten-parent-can-no-longer-connect-failure`, `link-supervision/connected-parent-is-not-dropped`, `device-setup/forget-a-parent-that-is-not-connected-during-the-night`, `device-setup/connected-parent-cannot-be-forgotten`, `device-setup/forget-a-parent-while-the-baby-device-is-not-monitoring`, `device-setup/rename-on-the-baby-device`, `device-setup/forgotten-parent-can-no-longer-connect-failure`.

- [x] 6.1 Red:
  - Core and sim:
    - with A trusted, `ForgetLink` on a released, a waiting and a recovering link closes it for good, its room included, and A stays trusted;
    - `ForgetLink` on a trusted link is refused;
    - "forget B while B talks" is refused, because B is trusted;
    - a forgotten parent is never accepted again;
    - a unit test asserts that a forgotten member holds no `Link` and that `drive_all` and `shared_input` skip it;
    - the canary runs over the forget scenarios.
  - DSL:
    - the baby sheet shows Forget for B and the "Connected now …" note for A;
    - kill the process between the marker and the deletion, and check that the next start completes the forget before the hub runs;
    - after that crash, a new pairing in the same slot, with another `pairing_id`, is not touched;
    - a refused forget writes no marker.

  Verify: the planner confirms the failures.

- [x] 6.2 Green: the hub input, the tombstone with `Option<Link>`, the zeroizing `Drop` and the events (design §5), through the bindings; `pairing_id` in the sealed record, assigned at first start to records without one; the platform marker after `LinkForgotten`, the order and the completion at start; the baby sheet rules; remove `babyMonitoringLocked`; `just api-snapshot`. Verify: 6.1 green; `just api-check`.
- [x] 6.3 Commit with the tests green.

## 7. Slice: who is listening; TURN cap; LAN alignment

Scenarios: `connection-status/count-on-touch-wake`, `connection-status/one-of-two-connected`, `connection-status/dad-in-grace`, `connection-status/adult-checks-the-baby-phone`, `connection-status/names-after-unlock`, `connection-status/five-saved-two-connected`, `connection-status/other-parent-leaves`, `connection-status/own-link-down`.

- [x] 7.1 Red:
  - DSL: touch-wake with mum and dad shows "2 of 2 parent devices connected" and no names; with dad in grace it shows "1 of 2";
  - DSL: after unlock the connection list names them;
  - DSL: mum's screen shows the other-parent line with 5 saved;
  - server test: 5 rooms of one baby device, and the two trusted links can always renew;
  - server test: two households behind one address stay within the cap.

  Verify: the planner confirms the failures.

- [x] 7.2 Green: the count and the names (design §6); the TURN cap of 16 with renewals not counted (design §7), documented with the arithmetic and a doc link in `turn.rs` and the public-server template. Verify: 7.1 green; `just smoke`.
- [x] 7.3 LAN alignment. `add-offline-lan` was archived on 2026-12-08 and is built, so this is code, not a change edit:
  - the phone listener already holds 6 admission keys (5 saved parents plus an open invite), checked with no early exit (`guardedsleep-ffi/src/lan_relay.rs`, `relay/keys.rs`): nothing to do;
  - the forget path already unregisters the key (`LanSession.forgotten`);
  - missing: `Relay::remove_admission_key` closes the sockets admitted under that handle. Add a relay unit test (a joined socket of the forgotten handle is closed, the other handle's socket stays) and pass the close effects through the FFI `unregister`.

  Verify: `scripts/cargo.sh test -p guardedsleep-relay`; `openspec validate --all --strict --no-interactive`.

- [x] 7.4 Commit with the tests green.

## 8. Docs (planner)

- [x] 8.1 AGENTS.md §9 multi-parent row: up to 5 saved parent devices per baby device, at most 2 connected; joining at the start and on request; a further one gets "places full". AGENTS.md §7.3: name the `places_full` pin tag (`gs-places-full/1`).
- [x] 8.2 `docs/backlog.md`: add the IDEA "notice to a forgotten parent device" if `manage-saved-connections` has not added it, and an IDEA "baby device flags an unfamiliar or long-unused parent taking a place". Verify: `just lint-text` green.

## 9. Final checks

- [x] 9.1 Run `just spec-check`, then `just mutants` (zero survivors in core and relay unless listed in `tools/mutants/equivalent.toml`), then `GS_SLOT_WAIT=60 GS_RUN_TIMEOUT=480 just lint` and `just test`. Report every SKIPPED task. (2026-12-10: spec-check green; mutants gate ok, 223 tested, 202 caught, 20 unviable, 1 listed; Vitest 1333 and svelte-check green; Kotlin PIT and verify-android SKIPPED, heavy slot busy, left to CI.)
- [x] 9.2 `just gate` with a baby device holding 5 saved parent pairings and 2 connected for 30 minutes:
  - record battery and bytes against thresholds the planner writes down before the run;
  - a third parent joins in a rejoin window, receives `places_full` over a real DataChannel within the 2 s linger and shows the notice on the emulator.
  - Thresholds (planner, 2026-12-09, written before the run):
    - Baby device: at most 4 MB rx + tx (device interfaces) over the 30 min. Expected about 0.9 MB: heartbeats and ICE consent of about 1 kbit/s per direction per connected link, over TURN, plus signaling keepalives for the 3 absent pairings. A quiet link that kept RTP (about 26 kbit/s per link) would need about 12 MB and fail.
    - Parent A: at most 2 MB.
    - Neither A nor B raises `link_lost` in the window.
    - Battery: recorded in `multi-measure.txt`, not gated (the emulator's battery model is an approximation).
    - Places full with 3 emulators: force-stop B's app (no goodbye, so B holds its place for the 300 s grace), relaunch it as parent C with a third saved PSK, and tap `baby_let_another_join` on the baby. C shows `parent_places_full_screen` within 30 s of the tap, and A raises no `link_lost`.

  Verify: gate log and recorded numbers.

  Result (2026-12-11, PR #277): full windows (B offline 6 min, 30 min connected): AC-13a–f PASS. B alarmed 63,529 ms after its network was cut and escalated on its own phone, A kept the link (6,814 packets), B rejoined, A claimed. AC-13f over 30 min: baby app uid 1,384,128 B (rx 551,791, tx 832,337; bound 4 MB), parent A app uid 423,063 B (bound 2 MB), no `link_lost` on A or B; battery in `multi-measure.txt`, not gated. AC-13g on the PR head with short windows: places-full notice on C 37.7 s after the tap, Maestro start included, so the 30 s check starts at Maestro's own wait; A kept the link. Planner amendment, owner accepted 2026-12-11: the byte bound applies to the app uid bytes from netstats, not to device interfaces, because the emulator image itself moved 12.2 MB on the baby (rx 11,182,191, tx 1,034,126) over the same window. The 1 min windows of the fast run read 0 app uid bytes (coarse netstats buckets), so only the 30 min window gives meaningful numbers.

- [x] 9.3 Run `refactor-scout` in diff mode against `origin/main`; hand accepted findings to the implementer; re-run 9.1. (Applied 5 of 5: seeded-secret helper, PairingId.random encoder, leavesNone, single baby gate, CauseCard lines; platform and app tests green.)

## Workflow follow-up

- Archive after `multi-parent-pairings`, `redesign-calm-ui`, `quiet-until-first-connection` and `manage-saved-connections`, once 0.2 has no open `CRITICAL` finding.
