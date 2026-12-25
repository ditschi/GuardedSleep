# Tasks

Briefs for the `implementer` sub-agent. Each slice starts with a red test at the seam of the example map, marked `// spec: signaling-relay/<scenario-slug>`; the implementer stops after the red test and the planner confirms solid red before the green step.

- **Layer rules:** the count lives in `guardedsleep-relay` (no clock, no I/O; it gets a day number); the server owns the wall clock, the switch and the log line; no room id in `DayTotal`, `RelayEffect` or `LogEvent`; the set type has a redacting `Debug`, because `Relay` derives `Debug`; no change to `ffi`, `wasm`, Android or web; no new dependency.
- **Start:** the owner said to implement; overlap check against open PRs for `relay/join.rs`, `hub.rs` and `config/cli.rs` (AGENTS.md §10.3); first command `git fetch && git rebase origin/main`.

## 1. Slice: count per day (same-pairing-connects-five-times, baby-with-two-parent-devices, baby-waits-alone, session-over-midnight, restart-in-the-afternoon-failure, made-up-rooms-reach-the-limit-attack)

- [ ] 1.1 Red: `crates/guardedsleep-relay/src/relay/tests/daily.rs`: the five scenarios through `on_frame`, `on_close` and `roll_day` with an injected day; restart = a new `Relay`. Plus unit cases without a marker: v2 room not counted, a skipped day and a day that goes backwards make the new day incomplete, nothing is held when `roll_day` was never called.
- [ ] 1.2 Green: `relay/daily.rs` (`UtcDay`, `DayTotal`, the set), `Relay::roll_day`, the insert in `seat()` after `add_member` (design D1, D2).
- [ ] 1.3 Red, then green for the limit scenario with a small injected limit; a day that ends exactly at the limit carries no marker; the production limit is the constant 100,000 (design D5).
- [ ] 1.4 Commit with the tests green

## 2. Slice: switch and log line (line-at-midnight, no-identifier-in-the-logs-failure, own-server-without-the-setting, project-server-with-the-switch)

- [ ] 2.1 Red: server tests through `Hub::tick_at(day)`, a new seam that returns the finished count line (`Hub::tick` passes the current day and prints the line; the Hub logs with `eprintln!` today), and for the 0-hits scenario the captured `stderr` of the built server binary or of a child test process: 37 pairings and the exact line; one line for the day with the switch, none without; a known room id and a known client address give 0 hits, with `GS_LOG_EVENTS` on as well. Unit test of the date function with the dates of design D3.
- [ ] 2.2 Green: `--count-pairings` / `GS_COUNT_PAIRINGS` in `config/cli.rs`, `Hub::tick_at` with `roll_day`, the start line `pairing count: on`, the date function and the count line (design D2–D4).
- [ ] 2.3 Commit with the tests green

## 3. Texts and deployment (no scenario; planner)

- [x] 3.1 `docs/legal/privacy-policy.md`: replace "We do NOT collect analytics or usage data" with a sentence that the app sends no usage data; say in the project server section that the server counts active pairings per day, stores only date and number, and holds the random room ids in memory until 00:00 UTC for it; check "No user data is stored on any server", the residual-risk paragraph ("stores none of them") and the Play data table.
- [x] 3.2 `apps/site` privacy page (English only; the other locales fall back to it): the same statement; the FAQ and the landing page stay unless a sentence is no longer true.
- [x] 3.3 `docs/concept/threat-model.md` (data-flow row, attacker entry for room ids in memory until midnight and the inflatable number, and the line "no telemetry"), `AGENTS.md` §7.5 and `openspec/config.yaml` (the sentence of design D6).
- [x] 3.4 `docker/public-server`: variable in `compose.yaml` and `.env.template` (off), README: what the line means, how to read and save it before an update, and "publish the texts first, then switch on"; next to "the per-address limits live in memory only" also name the room ids held until midnight. `docs/contributing/signaling-server-docker.md`: the setting and the room ids in memory.

## 4. Close

- [ ] 4.1 `just spec-check`, `just mutants`, `just lint` and `just test` are green
- [ ] 4.2 Owner: release a new signaling server image and raise `SIGNALING_TAG` in the deployment, publish the German privacy policy, then set `GS_COUNT_PAIRINGS=1` on the project server at the start of the closed test (not a condition for archiving)
