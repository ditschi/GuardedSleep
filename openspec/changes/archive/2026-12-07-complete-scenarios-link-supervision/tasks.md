# Tasks

Values and seams: `example-map.md` (rounds R1–R30, divergences D1–D13). Every test that proves a scenario carries `spec: link-supervision/<slug>` (or `signaling-relay/<slug>`). Tests are named in the map as of commit 4ecee423; after the core split they live under `crates/guardedsleep-core/tests/link_pair/*.rs` and `crates/guardedsleep-core/src/link/`. A guard test that passes at once is reported as a guard; a guard that fails is a new divergence and goes to the owner before any code change.

Verify per seam (each with a timeout): core slices `scripts/cargo.sh test -p guardedsleep-core` plus `just spec-check`; simulation `scripts/cargo.sh test -p guardedsleep-sim`; Android `just verify-android`; web `just test-web`; protocol changes additionally `just api-check` and the vector tests through every binding (`just test`).

## 0. Coordination

- [x] 0.1 Before archiving: for every requirement this change MODIFIES that another active change also MODIFIES (list in design, "Risks"), rebase the block of whichever change archives second on the archived text, keeping both sides. Verify: `openspec validate --all --strict`; the merged requirement contains both.
- [x] 0.2 After `alpha-field-test-feedback` is archived: put markers for its scenarios of "Acknowledging a deliberate stop" on `acknowledging_a_deliberate_baby_stop_stops_the_parent`, `an_acknowledgment_while_the_restarted_babys_attempt_is_in_progress_keeps_monitoring` and `a_stale_peer_stopped_acknowledgment_keeps_monitoring`. Done early on 2026-12-07 (spec-check reads markers for scenarios of active changes): `baby-stopped-on-purpose` and `baby-restarted-before-the-tap-failure`.
- [x] 0.3 `059-design-atdd` review of map, specs, design and these tasks; record the outcome in design. Verify: outcome "ready".

## 1. Slice: markers on existing tests whose values already match

- [x] 1.1 Add markers (no logic change) for the scenarios the map marks "existing" and whose test already asserts the confirmed values: Link without a PSK, Late callback from a closed attempt, Forged offer against a verified attempt, Stranger in the room, Envelope from an old session, Reflected envelope, PSK holder after pinning, Trace replay, Missing seed, Heartbeat interval bounds, Alarm at the level-3 threshold, Alarm too close to liveness, Backoff schedule, Stale baby socket, Every relay refuses at first pairing, Certificate mismatch at first pairing, Wrong code at first pairing, Spoofed mismatch after pairing, Media blocked, Last contact during an outage, Grey zone, Level thresholds, Parent is stopped on purpose, Relay forges a stop, Stored stop after a restart, Stored stop from a retired sender session, Replayed stop, Acknowledge on the baby, Acknowledgment cleared on recovery, Listen mode after a short outage, Listen mode after a long outage (failure), Baby process restarted during the outage, Noise during a fully covered outage, No samples at all (failure), Signaling drops, media continues, Ten-minute Doze gap, Ten-minute Doze gap, peer gone (failure), Clock runs backwards (failure), Baby SDP would receive audio, Parent listens in time, Already listening, Delay set during an event, New event after quiet, Loud heartbeat extends the event, plus the `signaling-relay` scenarios Default install, Public STUN not chosen, Google STUN in the code and No direct path between the networks (no "Try again"). Where a test asserts weaker values than the scenario, sharpen the assertion; a sharpened assertion that fails moves to the slice of its requirement. Done for every scenario whose test already asserts the values. These did not and move on: slice 2 (Stranger in the room, Envelope from an old session, PSK holder after pinning: the tests use other message classes); slice 4 (Last contact during an outage: 60 s outage, not 90 s; Parent is checking: no 299 999 ms boundary; Acknowledgment cleared on recovery: checks 80 s, not 60 s; Audio gap boundary: 3 s gap, not 2 000/2 001 ms; Half-open relay socket: 19/39 s, not 34 999/35 000 ms; First start: stops at 65 s; Ping cadence and Stop notice lost (failure): no test; Signaling drops, media continues: no probe-time socket death); slice 6 (Parent listens in time, Already listening, Delay set during an event, New event after quiet, Loud heartbeat extends the event: old D7 values or no test); slice 5 (Peer never arrives and Project server unreachable stop at 65 s); slices 8–9 (the signaling-relay scenarios Default install, Public STUN not chosen and No direct path between the networks: no test exists yet). Verify: `just spec-check` lists only the scenarios of slices 2–8 as untested; `scripts/cargo.sh test -p guardedsleep-core`.
- [x] 1.2 Commit

## 2. Slice: attempts, offers and senders (core guards)

- [x] 2.1 Red or guard (`link_pair/handshake.rs`, `signaling.rs`, `security.rs`, `link_proptest`): Replacing a failed attempt; Room membership changes; Unauthenticated stop (real peer id without a seal); Late ICE after verification; Parent session not confirmed yet (no-attempt asserts); Member that never answers; Parent client left the room; Only an unverified baby offers (proptest invariant, 300 runs); Both sides start at the same time (forced crossing); Request lost (failure); Offer answers an older request; Known aid from a stranger; Parent process restarts while the baby is verified (≤ 27 s, max level 1, also `sim/parent-restart.json`). Report each as red or guard.
- [x] 2.2 Green where red, after owner confirmation for anything not decided in the map (D1 already decides that the open request is dropped once an attempt verifies; if the code keeps it, the change gets the Critical Reviewer). Outcome: all 13 were guards, no code change. Weak spots, to be checked by `just mutants` in 11.2: Room membership changes, Unauthenticated stop and the verified half of Late ICE after verification pass because the closed mailbox drops the frames first (the outcome holds, the inner path is not reached); Offer answers an older request cannot observe whether the older request is dropped (D1); Parent process restarts while the baby is verified asserts the 27 s bound in the core World only, not in `sim/parent-restart.json`.
- [x] 2.3 Commit

## 3. Slice: D9, closed attempts are never resumed (protocol change)

- [x] 3.1 Red (`link_pair/handshake.rs`): A failed attempt is never resumed (late offer, answer and ICE with attempt 1's `aid`); Late answer for a replaced attempt; Answer without re (failure); a stranger's frame with a fresh `aid` is still refused (Critical review finding 2). Proptest: at most 8 remembered `aid`s per side.
- [x] 3.2 Green: `re` on answers in the protocol encoder and parser with vectors (with and without `re`); the baby drops answers whose `re` is absent or does not match its live attempt; both sides keep a bounded list of the last 8 closed `aid`s and drop signaling for them; `just api-snapshot` if the binding surface changes; regenerate affected traces and review the diff by hand.
- [x] 3.3 Critical Reviewer on the diff before merge (design, "Critical review"); commit

## 4. Slice: liveness, loss and scheduling (core)

- [x] 4.1 Red or guard (`link_pair/liveness.rs`, `escalation.rs`): Peer goes silent (25 000 alive / 25 001 lost on both devices); Disconnected alone is not loss; Peer connection fails or DataChannel closes; Signaling server restarts while connected (no mailbox opened); Baby learns whether a parent listens (also `sim/wifi-parent-90s.json` time window, if that scenario exists, otherwise a new sim scenario); Opaque t; Wi-Fi returns (0 ms); Long outage cap; Unverified attempt is abandoned (19 999 / 20 000); Other reset triggers; First start (sharpened); Terminal state accepts only stop (failure); One alarm per outage; Long outage (≤ `last_alive` + 62 s); Stop notice lost (failure); Baby is stopped on purpose (sharpened values); Stop for another session; Parent is checking (299 999 / 300 000); Acknowledge below level 2 (failure); Snooze never mutes escalation (failure); 60-second boundary; Restored reports down time (97 500); Audio gap boundary (failure); Half-open relay socket in a browser (34 999 / 35 000); Ping cadence; Wall clock jumps by an hour (±3 600 s on a verified link); Clocks of the two devices disagree (600 / 601).
- [x] 4.2 Green where red, after owner confirmation for anything the map does not decide. All 27 were guards: no code change.
- [x] 4.3 Commit

## 5. Slice: relay errors and mismatches (core)

- [x] 5.1 Red or guard: Outdated own relay while the project server works (two mailboxes, no hint, retry every 30 s); Relay rejects after loss (sticky hint, level 3 at 180 s, never terminal); Signal target required; One mismatch, then success; Mismatch after a restart; Peer never arrives (cadence 5 s, 15 s, 60 s, then 5 min for 10 min; level 3 at 180 s); Project server unreachable (≤ 15 s apart).
- [x] 5.2 Green where red, after owner confirmation (D14: `signal_target_required` keeps the mailbox open).
- [x] 5.3 Commit

## 6. Slice: noise timer and lifecycle (core, D7 values)

- [x] 6.1 Change the existing noise tests to the spec values (D7: 60 s → 120 s delay, 20 s → 30 s listen, 150 s → 10 min timer off). Red or guard: Noise nobody reacts to (119 999 / 120 000, exactly once); Timer off (failure) for 10 minutes; Minimum delay (failure) (999 / 1 000); Short noise, then quiet (D13); Quiet boundary (L + 119 999 / L + 120 000); Short knocks never reach the parent (two sounds under 1 s, 30 s apart, with the default 5 s hold).
- [x] 6.2 Green where red, after owner confirmation. All guards: the delay is a platform input (Android default 2 min = 120 s) and `NOISE_EVENT_QUIET_MS` already is 120 000; no code change.
- [x] 6.3 Commit

## 7. Slice: simulation

- [x] 7.1 `sim/path-switch-parent.json` and `path-switch-baby.json`: add `max_level 1`, `never link_lost` and the `down_ms` < 30 000 assertion (Wi-Fi to mobile data). `sim/single-attempt-setup.json`, `two-relays-one-down-for-the-whole-run.json` plus a two-relay setup run asserting one attempt per side (Clean setup builds one attempt). `sim/attack-forged-offer.json`: check that it delivers its frame; if not, trigger it during a probe or delete it. Markers in the scenario files or the runner test that loads them.
- [x] 7.2 Verify: `scripts/cargo.sh test -p guardedsleep-sim` (with a timeout); commit

## 8. Slice: Android

- [x] 8.1 Red: `TestPhones` calls `onAvailable` when a network is restored; DSL test Platform loses the network (40 s, one `network_available`, attempt within 1 s, peer connections = `create_attempt` count). Change the short-outage acceptance test from 25 s to 20 s (Short outage). `KioskTests.kt`: Baby side during a long outage with fake vibrator and audio. Robolectric `MonitorService`: Baby cannot restart monitoring (failure) (one `babyResume`, baby only); Parent service is sticky (`START_STICKY`, then `START_NOT_STICKY` after stop).
- [x] 8.2 Green where red; commit

## 9. Slice: D12, onboarding names the single point of failure (Android and web)

- [x] 9.1 Red: Compose test and Vitest find the sentence on the parent setup screen by test id `parent_single_point_of_failure`. Marker `onboarding-names-the-single-point-of-failure`.
- [x] 9.2 Green: catalogue key in `locales/en.json` and the 19 other locales (`machineTranslated`, not critical), rendered on Android and web; `just gen`.
- [x] 9.3 Commit

## 9a. Slice: signaling-relay ICE configuration

- [x] 9a.1 Red or guard: Default install (the ICE servers of a fresh install name only the signaling hosts of the pairing: core ICE config test plus `LinkConfigFactory` and `link-config.ts`); Public STUN not chosen (no host of `data/stun-servers.json` in the ICE list unless the user picked one); No direct path between the networks (cause `media_blocked` with its same-Wi-Fi hint and the "Try now" action (D15), on Android by test tag and on web by test id). Markers `signaling-relay/<slug>`.
- [x] 9a.2 Green where red, after owner confirmation; commit

## 10. Slice: gate

- [x] 10.1 Marker for OS kills the baby process on gate AC-4 (`scripts/poc/`), with the 75 s bound asserted; check that level 3 at 180 s is covered by Long outage in the core. Run `just gate` if KVM is present, otherwise report `SKIPPED`.

## 11. Backlog and close

- [x] 11.1 `docs/backlog.md`: `IDEA` "own relay outdated" hint (D10).
- [x] 11.2 `just spec-check` green for this change; `just mutants` on the changed core code (zero survivors unless listed).
- [x] 11.3 refactor-scout in diff mode; accepted findings fixed.
- [x] 11.4 `just lint`, `just test`; PR (ask the owner before merging).
