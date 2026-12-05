## 0. Coordination

- [ ] 0.1 Archive `redesign-calm-ui` first (recommended), then rebase the MODIFIED blocks of `specs/parent-alerts/spec.md` on the archived main-spec text and re-run `openspec validate --all --strict`.
- [ ] 0.1a Order: apply and archive `complete-scenarios-parent-alerts` first (its core slice 2 adds `NoiseEnded` and `continued`), then `redesign-calm-ui`, then this change. Before archiving, rebase this change's MODIFIED blocks ("Noise event lifecycle", "Alert output and gain", "Silent mode" untouched) on the archived text, keeping the earlier scenarios, and re-run `openspec validate --all --strict`. Verify: after all archives no "Stop sound" sentence remains in `openspec/specs/parent-alerts/spec.md`.
- [x] 0.2 Adjust `redesign-calm-ui`: drop its task 0.3 (MODIFIED "Escalation acknowledgment") and note in its tasks that the items in design.md "Reconciliation with `redesign-calm-ui`" are replaced by this change.
- [x] 0.3 Check `add-talk-back` ("Noise pause is bounded and shown") and `multi-parent-pairings` ("Shared noise acknowledgment") against the pause wording; add a note to each so the talk banner is not mistaken for the pause banner and only Pause and Listen acknowledge.
- [ ] 0.4 Backlog edits in `docs/backlog.md` (PLANNED "Detection quality at the baby unit", IDEAs for the pre-warning, named custom profiles and touch-to-duck) are already done in this change; verify them at archive time and link `adapt-alert-volume-to-surroundings` for the start volume.
- [x] 0.5 Owner answers Q1 to Q12 recorded as `- [x]` in `example-map.md` (2026-12-04).
- [x] 0.6 Owner answers Q13 (expired pause, wall clock); rewrite `- OPEN Q13` as `- [x]` and confirm its two examples.

## 1. Core: sequence, volume steps and the 90 s safety net

- [x] 1.1 Red: core tests in `crates/guardedsleep-core` plus a `gs-scenario` run, markers `spec: parent-alerts/tone-then-the-nursery`, `spec: parent-alerts/volume-rises-every-20-s`, `spec: parent-alerts/never-silent-at-the-start-failure`, `spec: parent-alerts/full-volume-within-90-s-of-the-sound`, `spec: parent-alerts/warning-tone-repeats-at-every-step`, `spec: parent-alerts/opening-the-app-is-no-reaction-failure`. Show solid red.
- [x] 1.2 Green: `ChannelPlan`, `SetAlertSetting`, `AlertChannelDue`, `AlertToneDue`, `AlertVolumeStep`, constants (design.md core API). One tick in `noise_housekeeping` starts due channels, repeats tones and advances steps. Commit.
- [x] 1.3 Red then green: `spec: parent-alerts/phone-locked-in-a-pocket`, `spec: parent-alerts/baby-fusses-again-after-a-minute`, `spec: parent-alerts/delayed-channel-skipped-after-the-noise-stopped-failure`, `spec: parent-alerts/headphones-connected-with-speaker-only`. Commit.
- [x] 1.4 Moved to 6.2 (planner, 2026-12-05): removing `NoiseEscalated` and the old inputs before Android and web consume the new sequence events would break today's escalation; the stored-setting mapping (design D7) lands with the settings store in 4.2 and 6.1.

## 2. Core: presets, Custom, risky settings, Listen

- [x] 2.1 Red then green: presets and Custom validation; `spec: parent-alerts/sound-and-vibration-starts-everything-at-once`, `spec: parent-alerts/vibrate-first-sound-after-1-minute`, `spec: parent-alerts/screen-and-sound-without-vibration`, `spec: parent-alerts/vibrate-only`, `spec: parent-alerts/screen-only`, `spec: parent-alerts/custom-sound-after-30-s`, `spec: parent-alerts/both-delayed-is-refused-failure`, `spec: parent-alerts/no-delay-beyond-1-minute`. Commit.
- [x] 2.2 Red then green: `AlertSetting::risks()` (no sound); `spec: parent-alerts/vibrate-only-warns`, `spec: parent-alerts/custom-with-sound-off-warns`, `spec: parent-alerts/warning-not-repeated-at-the-start-failure`, `spec: parent-alerts/sound-on-shows-nothing`. Commit.
- [x] 2.3 Red then green: Listen acknowledges an event and stops the ramp; `spec: parent-alerts/listen-before-the-delayed-sound`. Commit.

## 3. Core: pause, breakthrough, soft window

- [x] 3.1 Red then green: `StartPause`, `ChangePause`, `EndPause`, `UndoPause`, `PauseStarted`, `PauseEnded`; `spec: parent-alerts/one-tap-pauses-for-10-minutes`, `spec: parent-alerts/pause-counts-as-a-reaction`, `spec: parent-alerts/pause-from-a-running-alert`, `spec: parent-alerts/paused-by-mistake`, `spec: parent-alerts/banner-changes-the-duration`, `spec: parent-alerts/banner-ends-the-pause`. Commit.
- [x] 3.2 Red then green: end rules and restore; `spec: parent-alerts/pause-survives-a-restart`, `spec: parent-alerts/expired-pause-after-a-restart-failure`, `spec: parent-alerts/wall-clock-changes-during-a-pause`, `spec: parent-alerts/pause-ends-while-noise-continues`, `spec: parent-alerts/noise-stopped-14-s-before-the-pause-ends`, `spec: parent-alerts/pause-ends-after-2-minutes-of-quiet`, `spec: parent-alerts/duration-ends-in-quiet`, `spec: parent-alerts/quiet-rule-waits-for-noise`. Commit. A restored pause emits `PauseStarted`; a loud heartbeat counts as noise seen; with `noise_seen` the quiet minutes count from the restore. Platform wiring (Android `restorePause` and web send `RestorePause` and persist `noise_seen`) moves to 6.2.
- [x] 3.3 Red then green: breakthrough and missing data; `spec: parent-alerts/loud-for-60-s-ends-the-pause`, `spec: parent-alerts/intermittent-noise-breaks-through`, `spec: parent-alerts/short-noise-keeps-the-pause`, `spec: parent-alerts/no-reports-are-not-quiet-failure`, `spec: parent-alerts/link-loss-ends-the-pause-failure`. Commit. Loud time is the span between loud reports at most `STILL_LOUD_MS` apart (`LoudAccumulator`, reused by 3.4); a quiet end needs a baby report within `STILL_LOUD_MS`; a breakthrough restarts soft.
- [x] 3.4 Red then green: soft window (`SetSoftAlert`, `SoftWindowOpened`, `RestoreSoftWindow`); `spec: parent-alerts/leaving-the-room-after-a-nap`, `spec: parent-alerts/short-noise-stays-gentle`, `spec: parent-alerts/bursts-count-together`, `spec: parent-alerts/window-over`, `spec: parent-alerts/only-a-quiet-end-opens-the-window`, `spec: parent-alerts/delays-never-add-up`, `spec: parent-alerts/window-survives-a-restart`, `spec: parent-alerts/switched-off`, `spec: parent-alerts/window-set-to-5-minutes`. Commit. Only a quiet end opens the window; a value outside 5, 10, 20 and 30 minutes is ignored; a restored pause neither opens nor closes it; every soft alert, also after a duration end or a breakthrough, sounds after 20 s of loud time within 60 s (design "Rules"; the "Snooze ends during crying" wording "screen and vibration only" awaits the owner).
- [x] 3.5 Red then green: fault alerts unaffected by setting and pause; `spec: parent-alerts/connection-lost-during-a-pause-failure`, `spec: parent-alerts/connection-lost-with-a-screen-only-setting-failure`, `spec: parent-alerts/baby-battery-critical-during-a-pause-failure`. Commit. The core tests were green from the start (the fault path never read the setting, a pause ends at level 1); mutations of the level, battery and soft-window paths each turn one red. The platform side (alarm channel, DND bypass, vibration with "Screen only" or a pause) is covered in 5.4.
- [x] 3.6 Expose the new inputs and events through `ffi` and `wasm`; `just api-snapshot`; golden and negative vectors through every binding. Commit. The façades already carried the surface (no snapshot change); golden traces `sim-noise-pause-soft-alert-parent` and `sim-noise-pause-breakthrough-parent` replay through Rust, WASM and the typed Kotlin API; negative vectors for an unoffered window and expired restores; the sketch now names the built `NoiseEnded` and has no per-channel stop event.

## 4. Android: settings, default, quick switch, chip

- [x] 4.1 Red: Kotlin acceptance DSL over `TestPhones` for `spec: parent-alerts/default-chosen-in-settings`, `spec: parent-alerts/risky-default-needs-confirmation`, `spec: parent-alerts/state-line-names-the-effect`, `spec: parent-alerts/hint-on-the-monitor-one-tap-to-switch`, `spec: parent-alerts/chip-is-never-folded-failure`, `spec: parent-alerts/two-taps-to-vibrate-only`, `spec: parent-alerts/switch-lasts-for-the-session-failure`, `spec: parent-alerts/back-to-normal-during-an-event`. Show solid red. Red confirmed 2026-12-05 (8e021a21): 8 new tests fail on missing UI nodes, 331 others pass.
- [ ] 4.2 Green: settings store (parent device only), sheet, chip, monitor hint, Home line; test ids from design.md; copy through new locale keys only. Commit.

## 5. Android: pause, sequence, output, notifications

- [ ] 5.1 Red then green: `spec: parent-alerts/monitor-view-during-a-pause`, `spec: parent-alerts/banner-sentence-names-the-time`, `spec: parent-alerts/pause-from-the-notification`, `spec: parent-alerts/four-notices-at-once`, `spec: parent-alerts/listening-while-paused`, `spec: parent-alerts/undo-stays-longer-with-a-screen-reader`. The platform renders core events; no timers for safety logic; delete the platform `STILL_LOUD_MS`. Commit.
- [ ] 5.2 Red then green: tone then live audio at the step gain; the screen stays on and the wake lock is released at the end; `spec: parent-alerts/screen-stays-on-for-the-whole-alert`, `spec: parent-alerts/wake-lock-released-at-the-alert-end`. Commit.
- [ ] 5.3 Red then green: output routing and readiness; `spec: parent-alerts/headphones-are-the-output`, `spec: parent-alerts/bluetooth-speaker-is-named-not-called-headphones`, `spec: parent-alerts/usb-audio-is-the-output`, `spec: parent-alerts/headphones-disconnect`, `spec: parent-alerts/bluetooth-disconnects`, `spec: parent-alerts/device-name-stays-out-of-logs-and-messages`, `spec: parent-alerts/web-makes-no-route-claim`, `spec: parent-alerts/low-alarm-volume`, `spec: parent-alerts/silent-mode-and-do-not-disturb`. Commit.
- [ ] 5.4 Red then green: `spec: parent-alerts/unreacted-event-leaves-a-notification`, `spec: parent-alerts/reacted-event-leaves-none`, `spec: parent-alerts/flash-on-an-alert`; a JVM test that the level 3 connection alarm and the critical battery alert use the alarm channel with DND bypass, sound and vibration whatever the alert setting, a pause or the soft window (`parent-alerts` "Fault alerts stay on"). Commit.
- [ ] 5.5 Test alert with the active setting: `spec: parent-alerts/test-before-going-to-bed`, `spec: parent-alerts/test-in-discreet-style`, `spec: parent-alerts/test-compresses-the-delays`. Commit.
- [ ] 5.6 Remove the old style, discreet, stop-sound code and keys (list in design.md); the literal lint must stay green. Commit.

## 6. Web client

- [ ] 6.1 Mirror slices 4 and 5 in `apps/web` (stores of the same shape, Vitest for logic, Playwright with axe for the journeys, same test ids; no flash or wake-lock features the browser lacks); the web client keeps settings without any pairing material (guardrail 2). Commit.
- [ ] 6.2 Contract slice (was 1.4): stored alert style and escalation delay map to presets (design D7) on Android and web, old inputs and `NoiseEscalated` removed from core, bindings and platforms; Android and web restore a pause with `RestorePause { until_ms, noise_seen }` instead of `StartPause` with the remaining time; update vectors and traces by hand-reviewed bless; `just api-snapshot`. Commit.

## 7. Copy

- [ ] 7.1 Add the 47 keys to `locales/en.json`, 21 tagged `critical`, with the 19 other locales, the two output fallback hints being `critical` (machineTranslated) and `critical.json`; remove the old keys; `just gen`; no cause of the noise named. Commit.

## 8. Close

- [ ] 8.1 `just spec-check` (every scenario has a marked test), `just mutants` (zero survivors in core), `just lint`, `just test`, `just gate` for the alert and Doze behaviour.
- [ ] 8.2 Record the design-ATDD review per `docs/contributing/spec-by-example.md`; the Critical Reviewer answers every CRITICAL and IMPORTANT finding.
- [ ] 8.3 Update `docs/ci-gates.md` rows if a gate changed; archive the change with `/openspec-archive-change`.
