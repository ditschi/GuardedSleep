# Tasks

Briefs for the `implementer` sub-agent. Every slice starts with a red acceptance test at the seam of the example map, carrying the marker `spec: <capability>/<scenario-slug>`. The implementer stops after the red test, and the planner confirms that it fails for the right reason (AGENTS.md §10). A slice ends with a commit with the tests green. Run `just test-affected` and `just code-health --changed` after each slice.

Layer rules:

- The core decides suppression, the chain cadence, the prompt and the chime. The platform stores the flag, maps the events to tones, notification and prompt, and sends `KeepTrying` or Stop. No platform timer.
- Copy goes only in `locales/*.json`; critical keys also go in `locales/critical.json`.
- Re-bless vectors and traces by hand and review them. After binding changes, run `just api-snapshot`.

## 0. Prerequisites (planner)

- [x] 0.0 Owner answers the open questions 1 to 8 (design "Owner decisions (2026-12-05)") and the planner adds the matching scenarios before slices 1 to 3 start. Slices must not guess them. Verify: every "open (owner question N)" line of example-map.md is answered and rewritten as a confirmed example or a checked question.

- [x] 0.1 Run the Critical Reviewer, Technical Architect and Security Architect reviews on this change and answer every `CRITICAL`/`IMPORTANT` finding in design.md "Review history". Verify: answers recorded.
- [x] 0.2 Archive `redesign-calm-ui` and `add-connection-alarm-tone`, or rebase on their newest texts; the owner signed off the examples marked "round 3" on 2026-12-03. Verify: `openspec validate --all --strict --no-interactive`.

## 1. Slice: quiet until the first connection, with the chain (core)

Scenarios: `link-supervision/baby-device-not-started`, `link-supervision/keep-trying-restarts-the-chain`, `link-supervision/urgent-tone-repeats-until-an-action`, `link-supervision/doze-jump-in-the-chain`, `link-supervision/stale-prompt-after-connecting`, `link-supervision/connected-later`, `link-supervision/mum-loses-the-connection-after-connecting`, `link-supervision/short-outage`, `link-supervision/long-outage`, `link-supervision/grey-zone`, `link-supervision/chime-after-a-loss`.

- [x] 1.1 Red: write core unit tests and `guardedsleep-sim` scenarios:
  - A never-verified link emits level 1 at 20 s and soft chain tones at 15, 30, 45, 60, 75, 90, 105, 120, 150, 180, 210, 240 and 270 s, then the urgent tone and prompt at 300 s, and never level 2 or 3; `outage.max_level` stays 1.
  - `KeepTrying` at 320 s restarts the chain (soft at 335 s and 350 s, urgent and prompt at 620 s) and does not touch the transport or the level timers.
  - A time jump of 30 minutes (Doze) yields one catch-up event, not a burst, and the next one at the next slot after now.
  - `KeepTrying` and Stop after `connected_once` are ignored or end the session as before, never restart a chain.
  - `PersistConnected` comes before the `connected` state, and `ConnectedChime` follows it once, at the moment the pairing is proven and alive.
  - Vectors: resume with `connected_since_start` set escalates fully; resume with it unset is quiet and starts a new chain.
  - The prompt unanswered: the urgent tone repeats at 330 s, 360 s and 390 s, no soft tone.
  - Connecting at 7 minutes ends the chain; a return after a loss emits one `ConnectedChime`.
  - After a first connection, the levels are unchanged.
  - The existing level tests stay green.
  - Verify: the planner confirms the failures.
- [x] 1.2 Green: the `connected_since_start` config input, `connected_once`, the chain with `next_chain_at_ms` and `LinkCommand::KeepTrying`, the events `ChainTone(Soft|Urgent)`, `ChainPrompt` and `ConnectedChime`, and `LinkAction::PersistConnected` (design §1 to §3), through `ffi`/`wasm`, then `just api-snapshot`. Verify: 1.1 green; `just api-check`; the log canary passes.
- [x] 1.3 Commit with the tests green.

## 1b. Slice: the three tone recipes (core)

Scenarios: `connection-status/positive-tone-uses-the-soft-output` (recipe part), `connection-status/urgent-tone-and-prompt-at-5-minutes` (recipe part), `connection-status/urgent-tone-ignores-the-tone-pair`.

- [x] 1b.1 Red: core unit tests next to the `add-connection-alarm-tone` recipe tests:
  - The urgent recipe differs from the soft recipe (pitch contour and rhythm) and from the level 3 alarm recipe, and meets the loudness floor.
  - The positive recipe has exactly 3 notes with rising frequencies, a total duration under 1 s and a peak amplitude of 50 % of the soft recipe within a stated tolerance.
  - Verify: the planner confirms the failures.
- [x] 1b.2 Green: the two recipes and their resolution, through `ffi`/`wasm`, then `just api-snapshot`. Verify: 1b.1 green; `just api-check`.
- [x] 1b.3 Commit with the tests green.

## 2. Slice: survives a restart (platform)

Scenarios: `link-supervision/app-killed-in-the-night-failure-guard`, `link-supervision/new-evening-new-quiet-phase`, `link-supervision/killed-right-after-connecting-failure-guard`, `link-supervision/web-page-reloaded`.

- [x] 2.1 Red: a Kotlin acceptance DSL test over TestPhones:
  - Mum connects, the process dies and resumes, and the baby device is unreachable. The link reaches level 3.
  - Stop at 07:00 and start at 20:00. The new run is quiet until it connects.
  - Kill the process one second after "Connected". The resumed run escalates fully.
  - A failing sealed write is retried at most 3 times within 10 s, writes one fixed-string log line, and "Connected" is still shown.
  - Web (Vitest): after a page load the flag is `false`; nothing is written to any browser storage.
  - Verify: the planner confirms the failures.
- [x] 2.2 Green: execute `PersistConnected` off the core thread into the sealed pairing record, show "Connected" after the write, clear the flag on stop and on forget, pass it to `LinkConfig` on resume and `false` on a user start; the web keeps it in memory (design §1, §2). Verify: 2.1 green.
- [x] 2.3 Commit with the tests green.

## 3. Slice: feedback before the first connection and the chime (Android, then web)

Scenarios: `connection-status/dad-forgot-the-baby-device`, `connection-status/urgent-tone-and-prompt-at-5-minutes`, `connection-status/keep-trying-restarts-the-chain`, `connection-status/stop-monitoring-from-the-prompt`, `connection-status/help-before-the-first-connection`, `connection-status/chain-ends-on-connect`, `connection-status/chain-ends-on-stop`, `connection-status/baby-device-started-later`, `connection-status/calm-start`, `connection-status/baby-device-never-plays-it`, `connection-status/prompt-as-heads-up-and-card`, `connection-status/urgent-tone-repeats-until-an-action`, `connection-status/no-do-not-disturb-bypass`, `connection-status/vibration-with-the-urgent-tone-only`, `connection-status/keep-trying-keeps-the-orange-state`, `connection-status/all-clear-after-a-loss`, `connection-status/positive-tone-uses-the-soft-output`.

- [x] 3.1 Red: a DSL test.
  - Dad starts at 20:00:00 and the baby device never starts. Check:
    - a soft tone at 20:00:15 and the following slots up to 20:04:30;
    - the persistent notification from the first tone;
    - no level 2 or 3 alert, no alarm stream, no DND bypass.
  - The vibration seam is `ChainOutputTest` (the real `AlertController` on Robolectric): two urgent tones give two vibrations, soft tones and the chime none.
  - At 20:05:00 the urgent tone plays and the prompt shows "Keep trying" and "Stop monitoring" as a heads-up notification and a monitor-screen card, repeating the urgent tone every 30 s until an action, with no DND bypass, one short vibration per urgent tone and none for soft tones.
  - "Keep trying" restarts the chain: soft tones at 20:05:35 and 20:05:50, the prompt again at 20:10:20. "Stop monitoring" ends the session and removes the notification.
  - When the baby device starts at 20:07, the notification goes away, the chain ends and the positive tone plays once.
  - A start with an already running baby device plays the positive tone with no warning before it.
  - The baby device plays nothing.
  - Tapping the orange state at 20:02 opens the troubleshooter with the `peer_absent` cause.
  - Verify: the planner confirms the failures.
- [x] 3.2 Green: map the chain events, the prompt actions (`KeepTrying`, Stop) and `ConnectedChime` to the tones, the prompt and the persistent notification (design §2 to §4); add the critical keys to `locales/en.json` and `locales/critical.json` (notification, prompt headline, "Keep trying", "Stop monitoring") and generate all locales. Verify: 3.1 green; `just gen`; the literal lint passes.
- [x] 3.3 Web: the same mapping through `AlertPlayer` and a prompt card on the monitor screen, with a Vitest for the chain, the prompt copy and the chime. Verify: tests green.
- [x] 3.4 Commit with the tests green.

## 4. Final checks

- [x] 4.1 `just spec-check`, `just mutants`, then `GS_SLOT_WAIT=60 GS_RUN_TIMEOUT=480 just lint` and `just test`. Report every SKIPPED task. Evidence: cargo-mutants on the #162 Rust files, 133 tested, 105 caught, 17 missed, 11 unviable; zero survivors in this change's core code (the one core survivor, `Link::join_hub`, is from #179 and handed to multi-parent); ffi/wasm survivors are report-only.
- [x] 4.2 `just gate`: on the emulator, start the parent without a baby device. Check that no level 2/3 alarm sounds within 12 minutes, that the soft tones, the urgent tone with the prompt at 5 minutes and, after "Keep trying", the restarted chain arrive, also with the emulator in Doze between tones, and that the positive tone plays once on connect. Then do the AC run with a connected parent and verify the level 2 timing is unchanged. Verify: gate log. Evidence: gate on f4db3bdf: AC-1, AC-2, AC-3, AC-4, AC-10a, AC-10b, AC-11 PASS; AC-12 died on the Maestro device server and was re-run alone (`GATE_ONLY=ui`): AC-12 and AC-12b PASS.
- [x] 4.3 Run `refactor-scout` in diff mode against `origin/main`. Done through #190 (cleanup after quiet-until-first-connection).
