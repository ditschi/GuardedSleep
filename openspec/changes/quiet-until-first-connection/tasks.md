# Tasks

Briefs for the `implementer` sub-agent. Every slice starts with a red acceptance test at the seam of the example map, carrying the marker `spec: <capability>/<scenario-slug>`. The implementer stops after the red test, and the planner confirms that it fails for the right reason (AGENTS.md §10). A slice ends with a commit with the tests green. Run `just test-affected` and `just code-health --changed` after each slice.

Layer rules:

- The core decides suppression and the reminder cadence. The platform stores the flag and maps the event.
- Copy goes only in `locales/*.json`; critical keys also go in `locales/critical.json`.
- Re-bless vectors and traces by hand and review them. After binding changes, run `just api-snapshot`.

## 0. Prerequisites (planner)

- [x] 0.1 Run the Critical Reviewer, Technical Architect and Security Architect reviews on this change and answer every `CRITICAL`/`IMPORTANT` finding in design.md "Review history". Verify: answers recorded.
- [ ] 0.2 Archive `redesign-calm-ui` and `add-connection-alarm-tone`, or rebase on their newest texts; the owner signed off the examples marked "round 3" on 2026-12-03. Verify: `openspec validate --all --strict --no-interactive`.

## 1. Slice: quiet until the first connection (core)

Scenarios: `link-supervision/baby-device-not-started`, `link-supervision/connected-later`, `link-supervision/mum-loses-the-connection-after-connecting`, `link-supervision/short-outage`, `link-supervision/long-outage`, `link-supervision/grey-zone`.

- [ ] 1.1 Red: write core unit tests and `guardedsleep-sim` scenarios:
  - A never-verified link emits level 1 at 20 s and reminders at 60 s, 360 s and 660 s, and never level 2 or 3; `outage.max_level` stays 1.
  - A time jump of 30 minutes (Doze) yields one reminder, not a burst, and the next one 5 minutes later.
  - `PersistConnected` comes before the `connected` state, at the moment the pairing is proven and alive.
  - Vectors: resume with `connected_since_start` set escalates fully; resume with it unset is quiet.
  - Connecting at 7 minutes ends the reminders.
  - After a first connection, the levels are unchanged.
  - The existing level tests stay green.
  - Verify: the planner confirms the failures.
- [ ] 1.2 Green: the `connected_since_start` config input, `connected_once`, the `NotConnectedReminder` event with its own timer, `NOT_CONNECTED_REMINDER_MS` and `LinkAction::PersistConnected` (design §1), through `ffi`/`wasm`, then `just api-snapshot`. Verify: 1.1 green; `just api-check`; the log canary passes.
- [ ] 1.3 Commit with the tests green.

## 2. Slice: survives a restart (platform)

Scenarios: `link-supervision/app-killed-in-the-night-failure-guard`, `link-supervision/new-evening-new-quiet-phase`, `link-supervision/killed-right-after-connecting-failure-guard`, `link-supervision/web-page-reloaded`.

- [ ] 2.1 Red: a Kotlin acceptance DSL test over TestPhones:
  - Mum connects, the process dies and resumes, and the baby device is unreachable. The link reaches level 3.
  - Stop at 07:00 and start at 20:00. The new run is quiet until it connects.
  - Kill the process one second after "Connected". The resumed run escalates fully.
  - A failing sealed write is retried at most 3 times within 10 s, writes one fixed-string log line, and "Connected" is still shown.
  - Web (Vitest): after a page load the flag is `false`; nothing is written to any browser storage.
  - Verify: the planner confirms the failures.
- [ ] 2.2 Green: execute `PersistConnected` off the core thread into the sealed pairing record, show "Connected" after the write, clear the flag on stop and on forget, pass it to `LinkConfig` on resume and `false` on a user start; the web keeps it in memory (design §1, §2). Verify: 2.1 green.
- [ ] 2.3 Commit with the tests green.

## 3. Slice: feedback before the first connection (Android, then web)

Scenarios: `connection-status/dad-forgot-the-baby-device`, `connection-status/help-before-the-first-connection`, `connection-status/reminders-end-on-connect`, `connection-status/reminders-end-on-stop`.

- [ ] 3.1 Red: a DSL test.
  - Dad starts at 20:00 and the baby device never starts. Check:
    - one soft tone and a short vibration at 20:01:00, again at 20:06:00;
    - the persistent notification;
    - no full-screen alert, no alarm stream, no DND bypass.
  - When the baby device starts at 20:07, the notification goes away.
  - A stop at 20:09 ends the reminders.
  - Tapping the orange state at 20:02 opens the troubleshooter with the `peer_absent` cause.
  - Verify: the planner confirms the failures.
- [ ] 3.2 Green: map `NotConnectedReminder` to the soft tone, vibration and notification (design §2); add critical keys in all locales. Verify: 3.1 green.
- [ ] 3.3 Web: the same mapping, with a Vitest for the reminder and the notification copy. Verify: tests green.
- [ ] 3.4 Commit with the tests green.

## 4. Final checks

- [ ] 4.1 `just spec-check`, `just mutants`, then `GS_SLOT_WAIT=60 GS_RUN_TIMEOUT=480 just lint` and `just test`. Report every SKIPPED task.
- [ ] 4.2 `just gate`: on the emulator, start the parent without a baby device. Check that no level 2/3 alarm sounds within 12 minutes and that two reminders arrive, also with the emulator in Doze between them. Then do the AC run with a connected parent and verify the level 2 timing is unchanged. Verify: gate log.
- [ ] 4.3 Run `refactor-scout` in diff mode against `origin/main`.
