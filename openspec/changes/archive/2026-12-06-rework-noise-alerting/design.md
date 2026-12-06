# Design

## Context

The owner's decision record of 2026-12-04, including its revision after the critical, UX and persona reviews (`example-map.md` is its worked form), replaces the alert style, the discreet escalation and the stop actions with a baby-monitor-like sequence, five presets plus one "Custom" setting, one Pause control with a breakthrough rule, and a soft alert window. Today the core already owns a noise event for the escalation timer (`crates/guardedsleep-core/src/link/noise_event.rs`: `NoiseEvent`, `SetSnooze`, `SetNoiseEscalation`, `LinkEvent::NoiseEscalated`), while the Android platform decides what to play (`apps/android/platform/.../alerts/FeedbackPlan.kt` `NoiseFeedbackPlan`, `EscalationPolicy.kt`, `link/SnoozeState.kt`, `AlertController.kt`) and the web client mirrors the models (`apps/web/src/lib/contract`, `lib/ui/parent-view.ts`). The platforms therefore hold some of the timing; this change moves every alert decision into the core (AGENTS.md section 5.1: safety logic once, in the core; platform timers for safety logic are bugs).

The reviews (critical: needs rework; UX: approved with concerns; persona walk-through) drove the revision: a bound on the time to full volume, a breakthrough during a pause, "no data is not quiet", cumulative loud time for the soft phase, a never-folded risky chip, a session-scoped quick switch, and fewer settings.

## Goals / Non-Goals

**Goals:**

- One core state machine decides channel start times, tone repeats, the volume step index, pause state and end, breakthrough and the soft window; platforms render events and play.
- The parent picks a preset or one simple custom setting and sees its effect in words.
- Pause is one tap, ends sensibly and cannot hide a real or worsening noise.
- A noise that nobody reacts to always reaches full volume at the latest 90 s after the sound starts, whatever the setting that has sound on.

**Non-Goals:**

- Adapting the start volume to the surroundings (`adapt-alert-volume-to-surroundings`).
- Detection quality at the baby unit (sensitivity correction, filtering steady background noise): backlog `PLANNED`, separate change.
- Named custom profiles, a pre-warning before a pause ends, touch-to-duck the live audio: backlog `IDEA`.
- Any dimming of the alert screen. The screen stays on at normal brightness; constant loud noise is a detection problem.
- Any change to connection alarms, readiness rules beyond the four new checks, or pairing.

## Decisions

### D1 Where alert decisions live

- A: platform computes timers and steps from core noise events.
  - Pros: little core change.
  - Cons: two clients repeat the timing; a platform timer is what AGENTS.md calls a bug; the 13 s rule, the quiet rule and the 90 s bound would exist twice.
- B: the core owns the alert state machine and emits channel, tone and step events.
  - Pros: one implementation for Android and web; testable with a fake clock and mutation testing; the core already owns the noise event.
  - Cons: larger core and binding change (`api.txt`, vectors).
  - Recommendation: B.

### D2 Channel timing model

- A: one timer per channel started at the event start.
  - Pros: obvious.
  - Cons: a setting switch during an event must cancel and recreate timers.
- B: store only the event start and the setting; at every poll compute which channels are due (`start + delay`), start each once, and gate each on the "still loud" window.
  - Pros: a switch just changes the inputs; no timers to leak; sans-IO friendly.
  - Cons: the core must be polled at least once per second (it already is for escalation).
  - Recommendation: B.

### D3 Volume steps and the 90 s bound

- A: the platform ramps gain continuously.
  - Pros: smooth.
  - Cons: timing in the platform; the bound is hard to test.
- B: the core emits `AlertVolumeStep { index }` (0 to 4) every 20 s and a tone at each step; the platform maps an index to a gain (Q4: 30 / 45 / 60 / 80 / 100 % of the alert playback gain). Step 0 starts after the first 2000 ms tone; step i and tone i (i ≥ 1) start together at i × 20 s from the sound channel start, the tone plays first and the audio continues at the new step. Step 4 comes 80 s after the sound starts, inside the owner's 90 s bound (owner, 2026-12-05: round 20 s marks instead of 22 / 42 / 62 / 82 s).
  - Pros: testable boundary values; a start-level adaptation only changes the platform table; the tone repeat keeps a deep sleeper's chance up.
  - Cons: audible jumps between steps (20 s apart, acceptable).
  - Recommendation: B.

### D4 Settings model: presets and Custom

- A: free per-channel delays with up to five named profiles (the first draft).
  - Pros: maximal freedom.
  - Cons: the critical review found it too complex for alpha; all-delayed combinations are possible; stored profiles bring migration, limits and naming UI.
- B: five presets plus "Custom" with two controls (Vibration and Sound: Off / Now / after 30 s / after 1 minute), display always on, at least one channel Now, no delay above 1 minute.
  - Pros: every state is easy to name in one sentence; all-delayed is impossible; one risk rule (no sound).
  - Cons: no named profiles (backlog `IDEA`).
  - Recommendation: B (owner decision).

### D5 Pause state

The pause is capped at 30 minutes (`PAUSE_MAX_MS`, 1 800 000 ms in the core): start, change and restore all end it no later than that after the input, so a restored or hand-edited end time cannot silence the parent for longer.

- A: keep `SetSnooze { until_ms }` and add quiet ending in the platform.
  - Pros: smaller diff.
  - Cons: the quiet rule, the 13 s rule, the breakthrough and "no data is not quiet" would live in the platform.
- B: the core owns a pause with an end time, "noise seen during the pause", accumulated loud time for the breakthrough and a reason on end; platforms persist the end time and restore it with `RestorePause`.
  - Pros: quiet end, duration end, breakthrough and link loss in one place; reasons feed the soft window.
  - Cons: a persisted end time is replayed after restart (as today).
  - Recommendation: B.

### D6 Risk rule and storage

- A: the risk function in each client.
  - Pros: no core change.
  - Cons: two copies that can disagree.
- B: a pure function `AlertSetting::risks()` in the core (risky means no sound), exposed through both bindings. The parent device stores the default setting, the custom setting, the acknowledged warnings and the soft alert setting in its own settings (Android `SettingsRepository`; web: the existing settings store without any pairing material); the quick switch is held in memory for the session only.
  - Pros: one definition; guardrail 2 untouched.
  - Cons: small binding addition.
  - Recommendation: B.

### D7 Migration of stored settings

- A: drop the old style and escalation delay.
  - Pros: simple.
  - Cons: a parent who chose "Vibrate only" silently gets sound, or the reverse.
- B: stored "Sound" becomes "Sound and vibration"; stored "Vibrate only" becomes the preset "Vibrate only" and stays the default (the parent chose it), with the risky warning shown once (Q12); the old escalation delay is dropped.
  - Pros: nothing is silently changed.
  - Cons: a parent keeps a risky default until they change it; the chip and the Home line stay visible.
  - Recommendation: B.

Owner (2026-12-06): "Vibrate only" with an escalation delay (1, 2 or 5 minutes) migrates to the preset "Vibrate first, sound after 1 minute"; without a delay it stays "Vibrate only" as in B. The previous mapping of B (drop the delay and keep "Vibrate only" in every case) moves to Discarded alternatives:

- Discarded alternative, B (previous): "Vibrate only" stays the preset "Vibrate only" and the old escalation delay is dropped.
  - Pros: nothing is silently changed.
  - Cons: a parent who relied on the later sound loses it and keeps a risky default.

## Core API sketch (`guardedsleep-core`, `link/`)

Constants (`constants.rs`): `ALERT_TONE_MS = 2000`, `VOLUME_STEPS = 5`, `VOLUME_STEP_MS = 20000`, `FULL_VOLUME_BOUND_MS = 90000` (a compile-time check that the last step starts within it), `STILL_LOUD_MS = 13000` (3000 ms noise-recent window plus the 10 s heartbeat interval), `PAUSE_DEFAULT_MS = 600000`, `PAUSE_UNDO_MS = 8000`, `PAUSE_UNDO_A11Y_MS = 30000`, `BREAKTHROUGH_LOUD_MS = 60000` within `BREAKTHROUGH_SPAN_MS = 120000`, `SOFT_LOUD_MS = 20000` within `SOFT_LOUD_SPAN_MS = 60000`, `SOFT_WINDOW_MS = 600000`, `TEST_COMPRESS_MS = 3000`; `NOISE_EVENT_QUIET_MS = 120000` stays.

Inputs (`LinkInput`, parent): `SetAlertSetting { vibration: ChannelPlan, sound: ChannelPlan }` where `ChannelPlan { on, delay_ms }` exists only for vibration and sound (the display is always on and has no plan); `SetSoftAlert { enabled, window_ms }`; `StartPause { duration_ms, undo_extended }` (from the alert or the monitor; `undo_extended` is set by the platform while a screen reader is active, so the core picks `PAUSE_UNDO_A11Y_MS` instead of `PAUSE_UNDO_MS`; planner, 2026-12-05), `ChangePause { duration_ms }`, `EndPause`, `UndoPause`; `RestorePause { until_ms, noise_seen }` and `RestoreSoftWindow { until_ms }` after a restart; `Listen` (acknowledges); `AcknowledgeNoise` from Pause. Only Pause and Listen are reactions. Removed: `SetSnooze`, `SetNoiseEscalation`. A test event is an ordinary event with the compressed constants.

Events (`LinkEvent`): `NoiseAlertStarted { event_id, soft, test }` (`test` marks the compressed test event; the platform labels it and posts no missed-alert notification for it), `AlertChannelDue { event_id, channel }` (vibration, sound; once per channel and event), `AlertToneDue { event_id, index }` (every volume step until a reaction), `AlertVolumeStep { event_id, index }`, `NoiseEnded { event_id, last_loud_ms, ended_ms, reacted }` (from `complete-scenarios-parent-alerts`; a missing reaction drives the missed alert notification; the platform stops the channels on it and on `PauseStarted`, and Listen only keeps channels that have not started from starting, so there is no per-channel stop event), `PauseStarted { until_ms, undo_until_ms }`, `PauseChanged { until_ms }`, `PauseEnded { reason: Quiet | Duration | Manual | Undo | Breakthrough | LinkLoss }` (Duration with a loud report within `STILL_LOUD_MS`, and Breakthrough, are followed at once by `NoiseAlertStarted { soft: true }`), `SoftWindowOpened { until_ms }`. Removed: `NoiseEscalated`, the `snoozed` flag of `NoiseAlert`. `AlertSetting::risks()` is a pure function (risky when the sound plan is off).

Rules: a channel starts only while the last loud report is at most `STILL_LOUD_MS` old; a report gap never counts as quiet (the quiet end and the breakthrough need reports, and a link level of 1 or more ends the pause); soft alerts start tone and audio when `SOFT_LOUD_MS` of loud time have accumulated within `SOFT_LOUD_SPAN_MS`, never earlier than the setting's own sound delay (the longer applies, delays never add); the breakthrough counts 60 s of loud time within 2 minutes, with the same accumulator as the soft window.

State (`state.rs`): `NoiseEvent` gains `channels_started`, `sound_started_at`, `step`, `loud_accumulator`; `watch` gains `setting`, `pause { until, undoable_until, noise_seen, loud_run }`, `soft_window { enabled, window_ms, until }`. `noise_housekeeping` becomes the one tick that ends quiet events, ends pauses, starts due channels, repeats tones and advances steps. Layers: the core stays sans-IO (no clocks of its own); `ffi` and `wasm` expose the new inputs and events (`just api-snapshot`); platforms render and play.

Platform scope (no safety logic): the output route (named from the Android `AudioDeviceInfo` type only: wired, USB or Bluetooth; never guessed from a device class; the Bluetooth device name is shown on screen and never logged or sent, AGENTS section 7.6; the web client shows no route claim) and the fallback to the phone speaker (Android `AudioManager` route callbacks), the screen-on flag and wake lock, the flash, the notifications, and the readiness facts (silent mode, Do Not Disturb, alarm volume, Bluetooth).

## Reconciliation with `redesign-calm-ui` (active, mostly built)

`redesign-calm-ui` renames and restyles the old model; this change replaces the model. When `redesign-calm-ui` is archived first (recommended, tasks 0.1), its main-spec text is the base of this change's deltas, and this change then replaces:

| `redesign-calm-ui` item                                                                                                                   | Replaced by                                                                                      |
| ----------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| MODIFIED "Noise alert chain" (alert style "Sound" wording)                                                                                | MODIFIED here (setting wording)                                                                  |
| MODIFIED "Test alert" and its scenario "Test in discreet style" ("Vibrate only")                                                          | MODIFIED here (compressed test of the active setting, same scenario title kept)                  |
| MODIFIED "Pause noise alerts" (10 or 30 minutes), scenarios "Snooze ends during noise", "Paused by mistake", "Pause from a running alert" | MODIFIED here (one control, 10 min per tap, banner 5/10/30, quiet end); the Undo scenarios stay  |
| MODIFIED "Alert style" with "Switching to discreet before an event" and "Indicator folded"                                                | REMOVED here                                                                                     |
| "Vibrate-only noise alert" (3 scenarios), "Vibrate-only escalation to sound", "Escalation off warning"                                    | REMOVED here                                                                                     |
| MODIFIED "Alert style affects noise alerts only" (scenario "Connection lost while discreet")                                              | REMOVED here; "Fault alerts stay on" carries the failure scenarios                               |
| ADDED "Vibrate-only reminder at start", "Vibrate-only indicator"                                                                          | REMOVED here; the risky chip, the state line and the warning on the default setting replace them |
| ADDED "Banner priority on the monitor" (last slot "Vibrate only")                                                                         | MODIFIED here (last slot "noise alerts paused"; the risky chip is not a banner)                  |
| ADDED "Pause end time and expiry"                                                                                                         | MODIFIED here (quiet end, 13 s rule, soft alert)                                                 |
| ADDED "Pause scope" (scenario "Connection lost during a pause")                                                                           | REMOVED here; "Fault alerts stay on" keeps the scenario                                          |
| ADDED "Full-screen alert template", "Readiness on the monitor"                                                                            | unchanged                                                                                        |
| `ui-appearance` "Night mode never hides safety signals"                                                                                   | unchanged; the risky chip is shown under it                                                      |
| `audio-monitoring` "Listen mode" (tap toggle, 60 minutes)                                                                                 | unchanged; Listen during a pause is a new requirement here                                       |
| Pending task 0.3 (MODIFIED "Escalation acknowledgment")                                                                                   | dropped; the requirement is REMOVED here                                                         |

Other active changes: `add-talk-back` ("Noise pause is bounded and shown") pauses detection during a talk, a different mechanism from the alert pause; the talk banner must not be confused with the pause banner (task 0.3). `multi-parent-pairings` ("Shared noise acknowledgment") must treat Pause and Listen as the only acknowledgments.

## Coordination with `complete-scenarios-parent-alerts` (merged into main as an active change)

That change keeps the uncontested scenario completion and moved the following "Left out" items here. Apply and archive order: `complete-scenarios-parent-alerts` first (its core slice 2 adds `NoiseEnded` and the `continued` flag in `noise_event.rs`, which this change builds on), then `redesign-calm-ui`, then this change last. At archive time the MODIFIED blocks "Noise event lifecycle", "Alert output and gain" and the others are rebased on the archived text so that the earlier changes' scenarios (for example "A loud heartbeat extends the event", "Noise just before the event ends", "Gain zero", "Gain outside the range") stay, keeping both sides. The lifecycle text here has no "Stop sound" sentence, and "Alert output and gain" carries its gain wording (system alarm volume as the base level, gain 0 to 200 %), so no "Stop sound" or "ceiling" text remains after both archives. The speaker-only setting is renamed "Always on the phone speaker" (label only; the scenario title "Headphones connected with "Speaker only"" stays).

| Item moved here from "Left out"                                                                              | Where it lands                                                                                                                                                                                                          |
| ------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Stop sound / Stop vibration choice, cancelling it, the web dialog                                            | Dropped: one Pause control replaces them (Discarded alternatives); no dialog exists                                                                                                                                     |
| "Stop for this event", warning and confirmation, `stop_noise_event`, `stopped` flag, stop after escalation   | Dropped with the stop concept; REMOVED requirements here; no core stop input                                                                                                                                            |
| Pause stops a running alert, lengths 5/10/30, pause during an event or after an escalation, `snooze_for`     | "Pause from a running alert", "One tap pauses for 10 minutes", "Banner changes the duration"; `StartPause` replaces `snooze_for`; escalation no longer exists                                                           |
| Pause end with the 13 s rule, "Pause runs out", `NoiseRestarted`, platform `STILL_LOUD_MS`                   | "Pause ends while noise continues", "Noise stopped 14 s before the pause ends", "Duration ends in quiet"; `PauseEnded` plus a soft `NoiseAlertStarted` replace `NoiseRestarted`; task 5.1 deletes the platform constant |
| Stored pause after a restart, "Expired pause after a restart (failure)", "Wall clock changes during a pause" | "Pause survives a restart", "Expired pause after a restart (failure)", "Wall clock changes during a pause" (Q13)                                                                                                        |
| MODIFIED "Snooze" and its scenarios                                                                          | "Pause noise alerts" and the pause requirements here (via `redesign-calm-ui`'s rename)                                                                                                                                  |
| Escalated sound at the Sound style's volume, alert style, discreet, escalation requirements                  | REMOVED here; the volume steps replace them                                                                                                                                                                             |
| Escalation acknowledgment by a completed stop or pause choice                                                | REMOVED "Escalation acknowledgment"; only Pause or Listen acknowledges ("Reaction to an alert")                                                                                                                         |
| Locale keys `alert.stopChoice.*`, `alert.stopEvent.*` and ids `stop_choice_*`, `stop_event_*`                | Never created; the copy list here has none, and the existing stop keys are removed (task 5.6)                                                                                                                           |

## Copy and test ids

New keys in `locales/en.json` under `native.ui` and `native.notif` (and the web mirror), 47 in all, 21 tagged `critical` (marked with an asterisk):

- Alert setting: `alertSetting.title`, `.presetSoundVibration`, `.presetVibrateFirst`, `.presetScreenSound`, `.presetVibrateOnly`, `.presetScreenOnly`, `.presetCustom`, `.customVibration`, `.customSound`, `.delayOff`, `.delayNow`, `.delayAfter30`, `.delayAfter60`, `.customNeedsNow*`, `.defaultLabel`, `.defaultConfirm*`, `.riskyTitle*`, `.riskyBody*`, `.stateLine*`, `.stateLineDelayed*`, `.chipSwitch*`, `.chipTitle` (22).
- Pause: `pause.button*`, `.minutes`, `.end`, `.tile`, `.tilePaused`, `.snackbar`, `.undo`, `.bannerUntil*`, `.bannerGentle*` ("Gentle alerts until {time}"), `.noiseIndicatorQuiet*`, `.noiseIndicatorNoise*`, `native.notif.actionPause*`. No `.announce` key: the spec names no announcement.
- Soft alert: `softAlert.description`, `.switch`, `.window` (3). There is no `softAlert.title`: the switch label titles the section.
- Output and readiness: `output.lineHeadphones`, `.lineUsb`, `.lineBluetooth` (with the device name placeholder), `.lineBluetoothUnnamed`, `.fallbackHeadphones`, `.fallbackBluetooth` (the two fallback hints are `critical`), `readiness.alarmVolumeZero`, `readiness.dnd` and the other `readiness.*` hints (as built).
- Missed alert and flash: `native.notif.missedAlert` (not `critical` on purpose: the notification is a summary after the event, not an alarm), `flash.title`, `flash.description` (3).

Removed: `native.ui.parent.discreet.*`, `native.ui.settings.alertStyle.*`, `native.ui.settings.discreetEscalation.*`, `native.ui.probe.styleDiscreet`, `native.ui.probe.bodyDiscreet`, `native.ui.alert.discreetHint`, `native.ui.home.vibrateOnly`, `native.ui.parent.soundSnoozed`, `native.notif.actionStopSound`, and `native.ui.snooze.*` (renamed to `pause.*`). No copy names a cause of the noise; German keeps the formal address and "Pausieren" with a full accessibility label. The state line is a sentence, not a name: "Alerts: screen, vibration, sound".

Stable test ids (snake_case, shared by Android and web): `alert_setting_chip`, `alert_setting_sheet`, `alert_setting_option_<preset>` (one per preset: `sound_and_vibration`, `vibrate_first`, `screen_and_sound`, `vibrate_only`, `screen_only`, `custom`), `alert_setting_default_picker`, `alert_setting_default_confirm`, `alert_custom_vibration`, `alert_custom_sound`, `alert_custom_<channel>_<choice>` (channel `vibration` or `sound`, choice `off`, `now`, `after_30`, `after_60`), `alert_custom_save`, `alert_custom_needs_now`, `alert_risky_warning`, `alert_risky_chip`, `alert_risky_switch_button`, `alert_state_line`, `alert_pause_button`, `pause_banner`, `pause_duration_<minutes>` (5, 10, 30), `pause_end_button`, `pause_undo_button`, `soft_alert_switch`, `soft_alert_window`, `soft_alert_explainer`, `alert_flash_switch`, `alert_output_line`, `alert_output_fallback_hint`, `pause_noise_indicator`, `gentle_alerts_banner`. The readiness items and the missed alert notification have no test id of their own: the platform tests assert the `ReadinessIssue` values and the posted notification text.

## Privacy and security effect

No change to the guardrails of AGENTS.md section 7: the settings, the pause end time and the soft alert setting stay on the parent device; nothing about them goes into pairing material, the invite, the relay or the baby unit (the quick switch is memory only). No telemetry. Fault alerts stay outside settings and pause and use all channels, so a badly set setting cannot silence a lost connection or a dying baby battery. A risky setting is allowed because the owner decided so; the once-per-setting warning, the confirmation for a risky default, the never-folded chip and the Home line are the mitigation. The failure model entry is a missed alarm: the 13 s "still loud" gate and the pause-end rule avoid both a silent miss and a blast into a quiet room; the 90 s bound, the repeating tone, the breakthrough and "no data is not quiet" bound the miss.

## Risks / Trade-offs

- A parent chooses a setting without sound and sleeps through the noise: accepted by the owner, mitigated by the warning, the confirmation for a default, and the chip.
- The soft alert delays tone and audio by about 20 s for the window after a nap: display and vibration start at once.
- A pause can hide a quiet but worsening noise until the 60 s breakthrough; that is the owner's bound.
- Moving decisions into the core changes the binding surface and the vectors; an expand, migrate, contract refactor keeps every step green (tasks 1.4).
- Output routing and Bluetooth behave differently on every device; the core knows nothing about routing, and real-device behaviour is for the hardware tests.

## Owner answers

Q1 to Q12 were answered by the owner on 2026-12-04 and are recorded in `example-map.md` as `- [x]`:

1. Q1 The soft phase needs 20 s of loud time accumulated within 60 s.
2. Q2 The output proposal is confirmed. Wired headset or headphones types are called "headphones" ("Alerts on headphones"); USB is "USB audio"; Bluetooth is "Bluetooth: <name>" and never headphones; the web shows no route claim.
3. Q3 The setting stays, named "Always on the phone speaker".
4. Q4 Steps of 30 / 45 / 60 / 80 / 100 %, one every 20 s; full volume after 80 s.
5. Q5 The breakthrough is 60 s of loud time accumulated within 2 minutes, not in a row, with the same accumulator as the soft window.
6. Q6 Window choices 5 / 10 (default) / 20 / 30 minutes.
7. Q7 Link loss ends the pause at connection level 1.
8. Q8 Undo stays at least 30 s with a screen reader.
9. Q9 A low alarm volume is at or below 30 %.
10. Q10 Only a quiet end opens the soft window.
11. Q11 The compressed test alert uses 3 s per step or delay.
12. Q12 A stored "Vibrate only" stays the default; the warning is shown once.
13. Q13 (moved in from `complete-scenarios-parent-alerts`) An expired stored pause is dropped after a restart and a wall clock change never moves a running pause. Owner decision 5 (2026-12-04): yes.

## ATDD alignment review (`059-design-atdd`)

Run on 2026-12-06 over 95 scenarios: changes requested, 8 IMPORTANT and 8 MINOR findings, none CRITICAL. Each finding and its answer:

- F1 "Back to normal during an event" asserted nowhere: a core test now changes the setting mid-event and expects the tone at once (`alert_sequence.rs`).
- F2 risky chip: follows the spec; it offers the default unless that is risky, then Sound and vibration, on a neutral chip.
- F3 output labels: "System default" and "Always on the phone speaker" in every locale, as the owner answered (Q3).
- F4 device name in logs: the route tests drive the real `OutputWatcher` and assert the name is in no log line the platform writes; no test-written log line.
- F5 pause from the notification: `AlertActionReceiver` gets a `controllerProvider` seam (as `AlertActivity` has); a Robolectric test sends the intent and asserts the pause.
- F6 soft alert setting UI: one Compose and one Vitest test toggle the switch, pick 5 minutes and check the explainer.
- F7 lock-screen part of "Phone locked in a pocket": an Android test asserts show-when-locked and turn-screen-on.
- F8 Bluetooth readiness: a scenario for the built behaviour, with its test.
- F9, F11, F13, F14: design constants, key list, test ids and proposal counts aligned to the code; `native.notif.missedAlert` stays non-critical (decision 32).
- F10 partial THENs: the missing assertions are added.
- F12 banner duration and End: the existing web and Android tests carry the markers.
- F15 "Snooze ends during crying": the helper is renamed `pause_for`; the scenario title keeps its MODIFIED name until the owner retitles it.
- F16: a comment explains the 58 s sequence clock.

## Mutation run

`just mutants` on the diff (2026-12-06): 233 Rust mutants, 212 caught, 18 missed, 3 unviable; gate passed (zero survivors in core and relay). All 18 survivors are in the `ffi` and `wasm` façades, which are report only: thin delegations whose values the Kotlin JVM tests and the WASM conformance tests check outside cargo. Kotlin PIT on `:platform` is report only (1217 of 1905 not killed, mostly `LinkRunner` action lambdas without JVM coverage).

## Discarded alternatives

- **Stop-for-event choice dialog** ("Stop sound", "Stop vibration", "Stop for this event" with warning and confirmation): rejected by the owner. Pros: precise control. Cons: three stop concepts at 3 AM, a dialog on an alarm, a stop that outlives the event. One Pause control replaces it.
- **Fixed-time pause only (10 / 30 minutes, no quiet end and no breakthrough)**: rejected. Pros: simple, predictable. Cons: a parent who settles the child in 3 minutes stays unalerted for 7 more; a long pause hides a real event. The pause now ends at the first of quiet or the chosen duration, and a 60 s loud run breaks through.
- **Proximity detection with the parent's microphone** (silence the alert when the parent is near the child): rejected. Pros: no taps. Cons: opens a second microphone on the parent device, fragile in a noisy home, a privacy and trust cost against the "no surprise recording" promise.
- **Automatic escalation from vibration to sound** (the old discreet escalation after 1, 2 or 5 minutes): replaced by the delay in "Vibrate first" and "Custom", which the parent sets knowingly, and by the warning for settings without sound. Pros of the old way: protects a forgotten vibrate-only style. Cons: a hidden timer the parent must understand, an extra "Off" setting with its own warning.
- **Free per-channel delays and up to five named profiles** (the first draft): rejected by the owner after the reviews as too complex for alpha; named custom profiles are a backlog `IDEA`.
- **Dimming the alert screen after a minute** (reviews): rejected by the owner. The screen stays on at normal brightness; a fan or TV that keeps the alert running is a detection problem (backlog `PLANNED`).
- **Forcing the phone speaker**: rejected by the owner. A parent may deliberately use wired or Bluetooth output so that only they hear the nursery.
- **Ramp starting at zero**: rejected by the owner; the first step must be audible in a quiet bedroom.
- **Continuous gain ramp in the platform**: see D3 option A.
- **Soft window for every pause end**: rejected by the owner; only a quiet end means the parent is likely still next to the child.
- **Only two settings, Normal and Quiet, sound never off** (critical review): not taken; the owner keeps settings without sound and relies on the warnings.
