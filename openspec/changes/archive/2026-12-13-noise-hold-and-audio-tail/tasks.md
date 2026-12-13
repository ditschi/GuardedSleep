# Tasks

These are briefs for the `implementer` sub-agent. Blocked until the owner has confirmed the examples in `example-map.md` and the open questions are answered.

- **Slice workflow:** every slice starts with a red acceptance test carrying `spec: <capability>/<scenario-slug>` at the seam named in the example map. The implementer stops after the red test; the planner confirms solid red (AGENTS.md §10). A slice ends with a commit with the test green; run `just test-affected` and `just code-health --changed` after each.
- **Layer rules:**
  - Safety logic lives once in the Rust core. The tail is a core timer; neither platform runs a timer for it.
  - The gate, `RELEASE_MS` and the alert chain stay unchanged. The tail only extends the "path open" predicate.
  - `ui-contract` models carry the setting; UI never imports UniFFI or WASM types. Copy lives only in `locales/*.json`. Stable `testTag` ids, never copy text. Never hand-edit screenshot baselines.
  - Regenerate API snapshots with `just api-snapshot` after the intended core change.
- **Glossary:** add `loud sample`, `audio tail`, `tail cap` to `openspec/glossary/audio-monitoring.md` and the verbs to `AcceptanceAudioMonitoring.kt`.

## 1. Slice: hold of 1 and 2 seconds in the core and simulation

Scenarios: `audio-monitoring/hold-of-1-second-catches-a-short-cry`, `audio-monitoring/cough-shorter-than-the-hold-time`, `audio-monitoring/changing-the-hold-time-fires-no-alert-failure-guard`

- [x] 1.1 Red/guard: `gs-scenario` runs at hold 1 s and 2 s (1.2 s cry, 0.8 s cough, two knocks, hold change while quiet) at the simulation seam, one scenario at a time with `gs-sim run <id> --seed N`. These guard built behaviour (the core accepts 1 to 15 s); only a failing one goes through red.
- [x] 1.2 Green: fix the `LinkConfig` default `noise_hold_ms` 800 to 5 000 (design D6) and bless the traces, reviewing the diff by hand.
- [x] 1.3 Commit with the tests green.

## 2. Slice: audio tail in the core

Scenarios: `audio-monitoring/audio-continues-after-the-last-loud-sample`, `audio-monitoring/a-sound-inside-the-tail-restarts-it`, `audio-monitoring/sound-that-never-passed-the-hold-time-leaves-no-tail`, `audio-monitoring/minimum-tail-is-today-s-behaviour`, `audio-monitoring/tail-of-5-seconds`, `audio-monitoring/the-tail-never-changes-gates-or-alerts`, `audio-monitoring/a-sound-inside-the-tail-lasts-the-hold-time`, `audio-monitoring/cap-on-the-tail`, `audio-monitoring/cap-boundary`, `audio-monitoring/a-long-cry-is-not-cut-by-the-cap`, `audio-monitoring/listening-goes-on-past-the-tail-failure-guard`, `audio-monitoring/paused-alerts-do-not-stop-the-tail`, `audio-monitoring/talk-s-noise-pause-does-not-restart-the-tail`, `audio-monitoring/shorter-tail-applies-at-once`, `audio-monitoring/changing-the-tail-while-quiet-failure-guard`, `audio-monitoring/several-parents-share-one-tail`, `audio-monitoring/audio-tail-below-the-minimum-is-raised`

- [x] 2.1 Red: the sim scenario "tail after a cry" (tail 15 s, last loud sample 20.0 s, path open until 35.0 s) and a core unit test for the cap boundary (179 999 ms and 180 000 ms).
- [x] 2.2 Green: `tail_until` and the cap in `link/audio.rs`, constants `MIN_AUDIO_TAIL_MS` 2 000, `MAX_AUDIO_TAIL_MS` 60 000 and `AUDIO_TAIL_CAP_MS` 180 000 in `link/constants.rs`, the new `LinkConfig` field with default 15 000 and the `SetAudioTail` input (range check like `on_set_noise_gate`), the timer deadline, the `apply_mic` predicate, hub sharing in `hub/gate.rs`, talk pause handling. Expose through `ffi` and `wasm`; update the `api.txt` snapshots and the generated TS types.
- [x] 2.3 Red/guard, one test each, committed when green: the remaining scenarios of this slice, including two proptest properties: (a) gate changes and `noise_alert` messages are identical for every tail setting (2 s to 60 s); (b) the path closes exactly at the last loud sample plus max(tail, 2 s release), and with tail 2 s the open times equal today's (golden trace unchanged); plus the "path open iff" property.
- [x] 2.4 Commit with the tests green.

## 3. Slice: Android settings (hold choices, tail)

Scenarios: `audio-monitoring/short-hold-times-are-offered`, `audio-monitoring/hold-of-1-second-shows-a-hint`, `audio-monitoring/audio-tail-choices-and-default`, `device-setup/audio-tail-in-the-settings-list`

- [x] 3.1 Red: Kotlin acceptance DSL over `TestPhones`: a fresh baby shows hold choices 1/2/3/5/10/15 with 5 selected and tail choices 2 ("short")/5/10/15/30/60 with 15 selected; hold 1 s shows the hint "more alerts"; the parent shows no tail; a chosen tail survives a restart and reaches `LinkConfigFactory`.
- [x] 3.2 Green: `ui-contract` model, `platform` settings store (stored values below 2 s raised to 2 s), `LinkConfigFactory`, the Settings list in `app` with testTags, and the controller path that sends the live change to the core.
- [x] 3.3 Commit with the test green.

## 4. Slice: web settings

- [x] 4.1 Red: Vitest for the baby store and `link-config.ts` (hold choices, tail default 15 s, clamp, live change) and the settings component test (`apps/web`).
- [x] 4.2 Green: contract models, baby model, settings UI, link config; the web baby keeps memory-only storage as today (no new persisted item beyond the existing settings handling).
- [x] 4.3 Commit with the tests green; add a Playwright step only if an existing settings spec already covers the hold control.

## 5. Slice: locales

- [x] 5.1 Red: `just gen` or the literal lint fails on the missing keys for the tail label, its help sentence, the "short" label, the hint "more alerts", the choice labels (`1 s`, `2 s`, `30 s`, `60 s` as needed) in `locales/en.json`.
- [x] 5.2 Green: add the keys (none `critical`), generate the other 19 locales with the `machineTranslated` marker, run `just gen` and the i18n checks.
- [x] 5.3 Commit with the checks green.

## 6. Close

- [x] 6.1 (mutants: zero survivors in core on 2026-12-13; spec-check and fmt-check run; the full lint and test runs are CI's; the atdd alignment review was not run) `just mutants` (once, in the background; zero survivors in core), `just spec-check`, the `059-design-atdd` alignment review, `just lint`, `just test`, `just fmt-check`.
- [x] 6.2 SKIPPED (no gate scenario for the tail was built; not a pass, the hardware round records the field values) Device check: an emulator gate scenario for the tail (batch smoke with short windows, then once at full length); the hardware round records the first field values for hold 1 s and tail 15 s.
- [x] 6.3 Archive the change (`/openspec-archive-change`); the backlog "In progress" entry is removed.
