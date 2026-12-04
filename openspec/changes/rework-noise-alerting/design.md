# Design

## Context

The owner's decision record of 2026-12-04 (`example-map.md` is its worked form) replaces the alert style, the discreet escalation and the stop actions with a baby-monitor-like sequence, per-channel delays, named profiles, one Pause control and a soft re-arm. Today the core already owns a noise event for the escalation timer (`crates/guardedsleep-core/src/link/noise_event.rs`: `NoiseEvent`, `SetSnooze`, `SetNoiseEscalation`, `LinkEvent::NoiseEscalated`), while the Android platform decides what to play (`apps/android/platform/.../alerts/FeedbackPlan.kt` `NoiseFeedbackPlan`, `EscalationPolicy.kt`, `link/SnoozeState.kt`, `AlertController.kt`) and the web client mirrors the models (`apps/web/src/lib/contract`, `lib/ui/parent-view.ts`). The platforms therefore hold some of the timing; this change moves every alert decision into the core (AGENTS.md section 5.1: safety logic once, in the core; platform timers for safety logic are bugs).

## Goals / Non-Goals

**Goals:**

- One core state machine decides channel start times, the volume step index, pause state and end, and the soft re-arm window; platforms render events and play.
- Parents can build, name, save and switch profiles; risky ones warn.
- Pause is one tap and ends sensibly.

**Non-Goals:**

- Adapting the start volume to the surroundings (`adapt-alert-volume-to-surroundings`).
- A higher threshold for loud surroundings at the baby unit (backlog `PLANNED`, separate change).
- An alert during a pause on much louder noise; a pre-warning before a pause ends (backlog `IDEA`).
- Any change to connection alarms, readiness, battery warnings or pairing.

## Decisions

### D1 Where alert decisions live

- A: platform computes timers and steps from core noise events.
  - Pros: little core change.
  - Cons: two clients repeat the timing; a platform timer is the thing AGENTS.md calls a bug; the 13 s rule and the quiet rule would exist twice.
- B: the core owns the alert state machine and emits channel and step events.
  - Pros: one implementation for Android and web; testable with a fake clock and mutation testing; the core already owns the noise event.
  - Cons: larger core and binding change (`api.txt`, vectors).
  - Recommendation: B.

### D2 Channel timing model

- A: one timer per channel started at the event start.
  - Pros: obvious.
  - Cons: a profile switch during an event must cancel and recreate timers.
- B: store only the event start and the profile; at every poll compute which channels are due (`start + delay`), start each once, and gate each on the "still loud" window.
  - Pros: a profile switch just changes the inputs; no timers to leak; sans-IO friendly.
  - Cons: the core must be polled at least once per second (it already is for escalation).
  - Recommendation: B.

### D3 Volume steps

- A: the platform ramps gain continuously.
  - Pros: smooth.
  - Cons: timing in the platform; harder to test.
- B: the core emits `AlertVolumeStep { index }` (0 to 4); the platform maps an index to a gain (Q2: 30 / 45 / 60 / 80 / 100 % of the alert playback gain).
  - Pros: testable boundary values; start level adaptation (`adapt-alert-volume-to-surroundings`) only changes the platform table.
  - Cons: audible jumps between steps (30 s apart, acceptable).
  - Recommendation: B.

### D4 Pause state

- A: keep `SetSnooze { until_ms }` and add quiet-ending in the platform.
  - Pros: smaller diff.
  - Cons: the quiet rule and the 13 s rule would live in the platform.
- B: the core owns a pause with an end time, "noise seen during pause" and a reason on end; platforms persist the end time and restore it with `RestorePause`.
  - Pros: quiet end, duration end and alert-at-once in one place; reasons feed the soft re-arm.
  - Cons: a persisted end time is replayed after restart (as today).
  - Recommendation: B.

### D5 Risk test and profile storage

- A: the risk function in each client.
  - Pros: no core change.
  - Cons: two copies that can disagree on what is risky.
- B: a pure function `AlertProfile::risks()` in the core, exposed through both bindings; profiles themselves are stored by the platform on the parent device only (Android `SettingsRepository`, web memory plus the existing settings store; never in pairing material).
  - Pros: one definition; guardrail 2 untouched.
  - Cons: small binding addition.
  - Recommendation: B.

### D6 Migration of stored settings

- A: drop the old style and escalation delay.
  - Pros: simple.
  - Cons: a parent who chose "Vibrate only" silently gets sound.
- B: stored "Sound" becomes "Default"; stored "Vibrate only" becomes "Default" as default plus a saved profile "Vibrate only"; the old escalation delay is dropped (Q14).
  - Pros: nothing lost, and the safer profile is the default.
  - Cons: one more saved profile for some parents.
  - Recommendation: B.

## Core API sketch (`guardedsleep-core`, `link/`)

Constants (`constants.rs`): `ALERT_TONE_MS = 2000`, `VOLUME_STEPS = 5`, `VOLUME_STEP_MS = 30000`, `STILL_LOUD_MS = 13000` (= `NOISE_RECENT_MS` 3000 + one heartbeat interval of 10000, the existing "still loud" window), `SOFT_REARM_WINDOW_MS = 300000`, `PAUSE_DEFAULT_MS = 600000`, `PAUSE_UNDO_MS = 8000`; `NOISE_EVENT_QUIET_MS = 120000` stays.

Inputs (`LinkInput`, parent): `SetAlertProfile { display, vibration, sound }` with `ChannelPlan { on, delay_ms }`; `SetSoftRearm { enabled, listen_after_ms }`; `StartPause { duration_ms }` (from alert or monitor), `ChangePause { duration_ms }`, `EndPause`, `UndoPause`; `RestorePause { until_ms, noise_seen }` and `RestoreSoftRearm { until_ms }` after a restart. Kept: `SetListen`, `AcknowledgeNoise`, the poll with the platform clock. Removed: `SetSnooze`, `SetNoiseEscalation`.

Events (`LinkEvent`): `NoiseAlertStarted { event_id, soft }`, `AlertChannelDue { event_id, channel }` (once per channel and event; `Sound` means the warning tone starts), `AlertChannelStopped { event_id, channel }` (profile switch or reaction), `AlertVolumeStep { event_id, index }` (index 0 at tone end), `NoiseAlertEnded { event_id }`, `PauseStarted { until_ms, undo_until_ms }`, `PauseChanged { until_ms }`, `PauseEnded { reason: Quiet | Duration | Manual | Undo }` (a `Duration` end with a loud report within `STILL_LOUD_MS` is followed at once by `NoiseAlertStarted`), `SoftRearmArmed { until_ms }`. Removed: `NoiseEscalated`, the `snoozed` flag of `NoiseAlert`. `AlertProfile::risks()` is a pure function returning the risk kinds (`DisplayOnly`, `AllDelayed`, `SoundOff`).

State (`state.rs`): `NoiseEvent` gains `channels_started`, `audio_started_at`, `step`; `watch` gains `profile`, `pause { until, undoable_until, noise_seen }`, `soft_rearm { enabled, listen_after_ms, until }`. `noise_housekeeping` becomes the one tick that ends quiet events, ends pauses, starts due channels and advances steps. Layers: the core stays sans-IO (no clocks of its own); `ffi` and `wasm` expose the new inputs and events (`just api-snapshot`); platforms render.

## Reconciliation with `redesign-calm-ui` (active, mostly built)

`redesign-calm-ui` renames and restyles the old model; this change replaces the model. When `redesign-calm-ui` is archived first (recommended, see tasks 0.1), its main-spec text is the base of this change's deltas, and this change then replaces:

| `redesign-calm-ui` item                                                                                                                    | Replaced by                                                                                     |
| ------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------- |
| MODIFIED "Noise alert chain" (alert style "Sound" wording)                                                                                 | MODIFIED here (profile wording)                                                                 |
| MODIFIED "Test alert" and its scenario "Test in discreet style" ("Vibrate only")                                                           | MODIFIED here (profile, same scenario title kept)                                               |
| MODIFIED "Pause noise alerts" (10 or 30 minutes), scenarios "Snooze ends during crying", "Paused by mistake", "Pause from a running alert" | MODIFIED here (one control, 10 min per tap, banner 5/10/30, quiet end); the Undo scenarios stay |
| MODIFIED "Alert style" with "Switching to discreet before an event" and "Indicator folded"                                                 | REMOVED here                                                                                    |
| RENAMED/"Vibrate-only noise alert" (3 scenarios), "Vibrate-only escalation to sound", "Escalation off warning"                             | REMOVED here                                                                                    |
| MODIFIED "Alert style affects noise alerts only" (scenario "Connection lost while discreet")                                               | REMOVED here; "Fault alerts stay on" carries the failure scenarios                              |
| ADDED "Vibrate-only reminder at start", "Vibrate-only indicator"                                                                           | REMOVED here; hint and Home line replace them                                                   |
| ADDED "Banner priority on the monitor" (last slot "Vibrate only")                                                                          | MODIFIED here (last slot "risky alert profile")                                                 |
| ADDED "Pause end time and expiry"                                                                                                          | MODIFIED here (quiet end, 13 s rule)                                                            |
| ADDED "Pause scope", "Full-screen alert template", "Readiness on the monitor"                                                              | unchanged                                                                                       |
| `ui-appearance` "Night mode never hides safety signals"                                                                                    | unchanged; the risky hint is a warning banner under it                                          |
| `audio-monitoring` "Listen mode" (tap toggle, 60 minutes)                                                                                  | unchanged; Listen during a pause is a new requirement here                                      |
| Pending task 0.3 (MODIFIED "Escalation acknowledgment")                                                                                    | dropped; the requirement is REMOVED here                                                        |

Other active changes: `add-talk-back` ("Noise pause is bounded and shown") pauses detection during a talk, a different mechanism from the alert pause; the talk banner must not be confused with the pause banner (task 0.3). `multi-parent-pairings` ("Shared noise acknowledgment") must treat Pause as the acknowledgment.

## Copy and test ids

New keys in `locales/en.json` under `native.ui` (and the web mirror), 38 in all, 13 tagged `critical` (marked with an asterisk): `alertProfile.chip`, `.sheetTitle`, `.builtInName`, `.newButton`, `.editTitle`, `.nameLabel`, `.channelDisplay`, `.channelVibration`, `.channelSound`, `.delayLabel`, `.delayNow`, `.delaySeconds`, `.makeDefault`, `.delete`, `.save`, `.riskyDisplayOnly*`, `.riskyAllDelayed*`, `.riskySoundOff*`, `.hintTitle*`, `.hintBody*`, `.hintSwitch*`, `.homeRiskyLine`; `pause.button*`, `.bannerTitle*`, `.bannerBody*`, `.duration`, `.end`, `.undo`, `.snackbar`, `.endedQuiet*`, `.endedTime*`, `.noiseIndicator`; `native.notif.actionPause*`; `softRearm.title`, `.description`, `.switch`, `.listenAfter`, `.alertLabel*`. Removed: `native.ui.parent.discreet.*`, `native.ui.settings.alertStyle.*`, `native.ui.settings.discreetEscalation.*`, `native.ui.probe.styleDiscreet`, `native.ui.probe.bodyDiscreet`, `native.ui.alert.discreetHint`, `native.ui.home.vibrateOnly`, `native.ui.parent.soundSnoozed`, `native.notif.actionStopSound`, and `native.ui.snooze.*` (renamed to `pause.*`). No copy names a cause of the noise; German keeps the formal address and "Pausieren" with a full accessibility label.

Stable test ids (snake_case, shared by Android and web, 28): `alert_profile_chip`, `alert_profile_sheet`, `alert_profile_item`, `alert_profile_new`, `alert_profile_editor`, `alert_profile_name_field`, `alert_channel_display_switch`, `alert_channel_display_delay`, `alert_channel_vibration_switch`, `alert_channel_vibration_delay`, `alert_channel_sound_switch`, `alert_channel_sound_delay`, `alert_profile_default_switch`, `alert_profile_save`, `alert_profile_delete`, `alert_risky_warning`, `alert_risky_hint`, `alert_risky_switch_button`, `alert_pause_button`, `pause_banner`, `pause_duration_5`, `pause_duration_10`, `pause_duration_30`, `pause_end_button`, `pause_undo_button`, `soft_rearm_switch`, `soft_rearm_listen_after`, `soft_rearm_explainer`.

## Privacy and security effect

No change to the guardrails of AGENTS.md section 7: profiles, the pause end time and the soft re-arm setting stay on the parent device; nothing about them goes into pairing material, the invite, the relay or the baby unit (scenario "Profiles never leave the device"). No telemetry. Fault alerts stay outside profiles and pause, so a badly set profile cannot silence a lost connection or a dying baby battery. A risky profile is allowed because the owner decided so; the warning, the monitor hint and the Home line are the mitigation. The relevant failure model entry is a missed alarm: the 13 s "still loud" gate and the pause-end rule exist to avoid both a silent miss and a blast into a quiet room.

## Risks / Trade-offs

- A parent builds a profile with every channel delayed and sleeps through the noise: accepted by the owner, mitigated by the warning and the hint.
- Soft re-arm delays tone and audio by 20 s after a nap pause: a real noise event is heard 20 s later than normal for 5 minutes; display and vibration start at once.
- Moving decisions into the core changes the binding surface and the vectors; a staged expand, migrate, contract refactor keeps every step green (tasks, slice 9).

## Open questions for the owner

Each question is also in `example-map.md` under its rule. Recommended answers accept the planner's values; "yes" accepts them. See "Lint form" below the list for how the map marks them.

1. Q1 Warning tone exactly 2000 ms. Recommended: yes.
2. Q2 Five volume steps at 30 / 45 / 60 / 80 / 100 % of the alert playback gain. Recommended: yes.
3. Q3 Step interval 30 s; ramp restarts per event; a continued event keeps its step. Recommended: yes.
4. Q4 Listen ends the ramp (listen level, counts as a reaction). Recommended: yes.
5. Q5 Delay choices 0, 15, 30, 60, 120, 300 s. Recommended: yes.
6. Q6 A channel starts only while a loud report is at most 13 s old. Recommended: yes.
7. Q7 Display off still posts the notification with the Pause action. Recommended: yes.
8. Q8 Delays count from the event start. Recommended: yes.
9. Q9 "Sound off" is a risky profile. Recommended: yes.
10. Q10 The hint switches to the default profile if not risky, else built-in "Default". Recommended: yes.
11. Q11 Home shows a one-line reminder while the default profile is risky. Recommended: yes.
12. Q12 At most 5 profiles, 20 characters, "Default" not deletable. Recommended: yes.
13. Q13 A switch lasts until monitoring stops and applies to the running event at once; Start uses the default. Recommended: yes.
14. Q14 Migration of "Sound" and "Vibrate only"; escalation delay dropped. Recommended: yes.
15. Q15 Undo available up to and including 8 s. Recommended: yes.
16. Q16 Pause from the notification needs no unlock. Recommended: yes.
17. Q17 A duration chosen in the banner counts from the tap. Recommended: yes.
18. Q18 Only a quiet end arms soft re-arm (End, Undo and duration end do not). Recommended: yes, as decided.
19. Q19 "Noise lasts 20 s": event at least 20 s old and a loud report at most 13 s old; sound start is the later of profile delay and soft delay. Recommended: yes.
20. Q20 Soft re-arm window fixed at 5 minutes; the 20 s setting offers 10, 20, 30, 60 s. Recommended: yes.
21. Q21 Listen during a pause neither ends the pause nor resets the quiet timer. Recommended: yes.

Lint form: `just spec-check` fails an active change while its example map has `- [ ]` lines under a Questions heading. While the owner has not answered, the map therefore writes each question as `- OPEN Qn ...` (not matched by the lint). When the owner answers, rewrite the line as `- [x] Qn ... Answer: ...` and fold the answer into the example or requirement. Task 0.5 holds this step; no `OPEN` line may remain at archive time.

## Discarded alternatives

- **Stop-for-event choice dialog** ("Stop sound", "Stop vibration", "Stop for this event" with warning and confirmation): rejected by the owner. Pros: precise control. Cons: three stop concepts at 3 AM, a dialog on an alarm, a stop that outlives the event. One Pause control replaces it.
- **Fixed-time pause only (10 / 30 minutes, no quiet end)**: rejected. Pros: simple, predictable. Cons: a parent who settles the child in 3 minutes stays unalerted for 7 more; a long pause hides a real event. The pause now ends at the first of quiet or the chosen duration, and the duration end checks for noise.
- **Proximity detection with the parent's microphone** (silence the alert when the parent is near the child): rejected. Pros: no taps. Cons: opens a second microphone on the parent device, fragile in a noisy home, a privacy and trust cost against the "no surprise recording" promise.
- **Automatic escalation from vibration to sound** (the old discreet escalation after 1, 2 or 5 minutes): replaced by per-channel start delays that the parent sets knowingly, plus warnings for risky combinations. Pros of the old way: protects a forgotten vibrate-only style. Cons: one hidden timer the parent must understand, an extra "Off" setting with its own warning.
- **Ramp starting at zero**: rejected by the owner; the first step must be audible in a quiet bedroom.
- **Continuous gain ramp in the platform**: see D3 option A.
- **Soft re-arm for every pause end**: rejected by the owner; only a quiet end means the parent is likely still next to the child.
