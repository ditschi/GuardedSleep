## 0. Coordination

- [ ] 0.1 Archive `redesign-calm-ui` first (owner decision pending, Q-order in design.md), then rebase the MODIFIED blocks of `specs/parent-alerts/spec.md` on the archived main-spec text and re-run `openspec validate --all --strict`.
- [ ] 0.2 Adjust `redesign-calm-ui`: drop its task 0.3 (MODIFIED "Escalation acknowledgment"), and note in its tasks that the items listed in design.md "Reconciliation with `redesign-calm-ui`" are replaced by this change.
- [ ] 0.3 Check `add-talk-back` ("Noise pause is bounded and shown") and `multi-parent-pairings` ("Shared noise acknowledgment") against the pause wording; add a note to each so the talk banner is not mistaken for the pause banner and Pause counts as the acknowledgment.
- [ ] 0.4 Backlog: add `PLANNED` "higher noise threshold at the baby unit for loud surroundings" and `IDEA` "alert during a pause on much louder noise" and `IDEA` "pre-warning before a pause ends" in `docs/backlog.md` (capability `parent-alerts`); link `adapt-alert-volume-to-surroundings` for the start volume.
- [ ] 0.5 Owner answers Q1 to Q21 (design.md); rewrite each `- OPEN Qn` line as `- [x]` with the answer in `example-map.md`; turn `proposed` examples the owner accepts into `confirmed`.

## 1. Core: alert sequence, channels and volume steps

- [ ] 1.1 Red: core tests in `crates/guardedsleep-core` plus a `gs-scenario` run, markers `spec: parent-alerts/tone-then-the-nursery`, `spec: parent-alerts/volume-rises-every-30-s`, `spec: parent-alerts/never-silent-at-the-start-failure`, `spec: parent-alerts/default-profile-starts-everything-at-once`. Show solid red.
- [ ] 1.2 Green: `AlertProfile`, `ChannelPlan`, `SetAlertProfile`, `AlertChannelDue`, `AlertVolumeStep`, constants (design.md core API). One tick in `noise_housekeeping` starts due channels and steps. Commit.
- [ ] 1.3 Red then green: `spec: parent-alerts/vibration-only`, `spec: parent-alerts/display-only`, `spec: parent-alerts/vibration-now-sound-after-60-s`, `spec: parent-alerts/delayed-channel-skipped-after-the-noise-stopped-failure`, `spec: parent-alerts/phone-locked-in-a-pocket`, `spec: parent-alerts/baby-fusses-again-after-a-minute`, `spec: parent-alerts/headphones-connected-with-speaker-only`. Commit.
- [ ] 1.4 Migration slice: stored alert style and escalation delay map to profiles (design.md D6), old inputs and `NoiseEscalated` removed (expand, migrate, contract); update vectors and traces by hand-reviewed bless; `just api-snapshot`. Commit.

## 2. Core: risky profiles, Listen

- [ ] 2.1 Red then green: `AlertProfile::risks()`; markers `spec: parent-alerts/display-only-warns-when-saved`, `spec: parent-alerts/everything-delayed-warns`, `spec: parent-alerts/sound-off-warns`, `spec: parent-alerts/safe-profile-shows-nothing`. Commit.
- [ ] 2.2 Red then green: Listen acknowledges an event and stops the ramp; `spec: parent-alerts/listen-before-the-delayed-sound`. Commit.

## 3. Core: pause and soft re-arm

- [ ] 3.1 Red then green: `StartPause`, `ChangePause`, `EndPause`, `UndoPause`, `PauseStarted`, `PauseEnded`; markers `spec: parent-alerts/one-tap-pauses-for-10-minutes`, `spec: parent-alerts/pause-counts-as-a-reaction`, `spec: parent-alerts/pause-from-a-running-alert`, `spec: parent-alerts/paused-by-mistake`, `spec: parent-alerts/banner-changes-the-duration`, `spec: parent-alerts/banner-ends-the-pause`. Commit.
- [ ] 3.2 Red then green: end rules and restore; `spec: parent-alerts/pause-survives-a-restart`, `spec: parent-alerts/pause-ends-while-noise-continues`, `spec: parent-alerts/noise-stopped-14-s-before-the-pause-ends`, `spec: parent-alerts/pause-ends-after-2-minutes-of-quiet`, `spec: parent-alerts/duration-ends-in-quiet`, `spec: parent-alerts/quiet-rule-waits-for-noise`. Commit.
- [ ] 3.3 Red then green: soft re-arm (`SetSoftRearm`, `SoftRearmArmed`, `RestoreSoftRearm`); `spec: parent-alerts/leaving-the-room-after-a-nap`, `spec: parent-alerts/short-noise-stays-gentle`, `spec: parent-alerts/window-over`, `spec: parent-alerts/only-a-quiet-end-arms-it`, `spec: parent-alerts/switched-off`, `spec: parent-alerts/soft-delay-set-to-30-s`. Commit.
- [ ] 3.4 Red then green: fault alerts unaffected by profile and pause; `spec: parent-alerts/connection-lost-during-a-pause-failure`, `spec: parent-alerts/connection-lost-with-a-display-only-profile-failure`, `spec: parent-alerts/baby-battery-critical-during-a-pause-failure`. Commit.
- [ ] 3.5 Expose the new inputs and events through `ffi` and `wasm`; `just api-snapshot`; golden and negative vectors through every binding. Commit.

## 4. Android: profiles, switch, hint

- [ ] 4.1 Red: Kotlin acceptance DSL over `TestPhones` for `spec: parent-alerts/profile-saved-default-chosen`, `spec: parent-alerts/profiles-never-leave-the-device-failure`, `spec: parent-alerts/two-taps-to-party`, `spec: parent-alerts/back-to-normal-during-an-event`, `spec: parent-alerts/hint-on-the-monitor-one-tap-to-switch`. Show solid red.
- [ ] 4.2 Green: profile store (parent device only), editor sheet, chip, monitor hint, Home line; test ids from design.md; copy through new locale keys only. Commit.

## 5. Android: pause banner and sequence rendering

- [ ] 5.1 Red then green: `spec: parent-alerts/monitor-view-during-a-pause`, `spec: parent-alerts/pause-from-the-notification`, `spec: parent-alerts/four-notices-at-once`, `spec: parent-alerts/listening-while-paused`. The platform renders core events; no timers for safety logic. Commit.
- [ ] 5.2 Red then green: playback of tone, then live audio at the step gain; screen stays on; `spec: parent-alerts/screen-stays-on-for-the-whole-alert`, `spec: parent-alerts/display-channel-off-keeps-the-notification`. Commit.
- [ ] 5.3 Test alert with a profile: `spec: parent-alerts/test-before-going-to-bed`, `spec: parent-alerts/test-in-discreet-style`. Commit.
- [ ] 5.4 Remove the old style, discreet, stop-sound code and keys (list in design.md); the literal lint must stay green. Commit.

## 6. Web client

- [ ] 6.1 Mirror slices 4 and 5 in `apps/web` (stores of the same shape, Vitest for logic, Playwright with axe for the journeys, same test ids); web keeps the profile in memory only (guardrail 2). Commit.

## 7. Copy

- [ ] 7.1 Add the 38 keys to `locales/en.json`, 13 tagged `critical`, with all 19 other locales (machineTranslated) and `critical.json`; remove the old keys; `just gen`; no cause of the noise named. Commit.

## 8. Close

- [ ] 8.1 `just spec-check` (every scenario has a marked test), `just mutants` (zero survivors in core), `just lint`, `just test`, `just gate` for the alert and Doze behaviour.
- [ ] 8.2 Record the `059-design-atdd` review per `docs/contributing/spec-by-example.md`; Critical Reviewer answers every CRITICAL and IMPORTANT finding.
- [ ] 8.3 Update `docs/ci-gates.md` rows if a gate changed; archive the change with `/openspec-archive-change`.
