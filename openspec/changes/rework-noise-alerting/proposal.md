# Proposal

## Why

The owner (product owner, 2026-12-04, after two UX expert reviews and a persona walk-through) decided that noise alerting works like a classic baby monitor: when the threshold is crossed the screen stays on, one short warning tone sounds, and the live audio from the nursery follows and gets louder in steps. The transmitted audio is the alarm. The alert style "Sound" / "Vibrate only" (formerly "Discreet"), the escalation from vibration to sound after 1, 2 or 5 minutes, the "Stop sound" / "Stop vibration" actions and the 10/30 minute pause no longer fit that model. Parents need to build their own profile (which channels, how long delayed), switch profiles quickly (a party at home, a hotel, the normal night), and pause alerts with one tap while they settle the child.

This change alters a core concept (the alert model, the per-event stop concept, the discreet escalation) and several prior decisions (ADR-005, ADR-011, `add-discreet-alert-profile`, parts of the active `redesign-calm-ui`), so the Critical Reviewer role applies (AGENTS.md section 6). The owner's decision record is the source for every rule; values the owner did not state are marked `proposed` in `example-map.md` and listed as questions in `design.md`.

Wording rule from the owner: the app detects noise (loudness) only, never what it is. No copy, spec or example says "crying"; it says "noise" or "sound from the nursery".

## What Changes

- **Alert sequence:** screen on for the whole alert, one warning tone of about 2 s, then the live audio. The audio starts at an audible minimum step and rises in steps up to the maximum. **Behaviour change** for the sound alert (today the audio plays at the gain at once).
- **Channels and delays:** three channels (display, vibration, sound), each on or off with a start delay after the alert begins; default all three immediately. Replaces the alert style and the escalation to sound (**BREAKING** for the stored `alert_style` and escalation settings; migrated on first start, see design).
- **Risky profiles:** a warning when a profile is configured that may not wake the parent (display only, everything delayed, sound off) and a hint with a one-tap switch to a normal profile while monitoring.
- **Named profiles:** save profiles with a name on the parent device, one default at start, switch during monitoring in 2 taps. Never part of pairing material.
- **Pause:** one control on the alert screen and in the notification, one tap is 10 minutes; the pause banner offers 5 / 10 / 30 minutes and End. A pause turns the alert and the automatic listening off, counts as a reaction, and ends at the first of 2 minutes of quiet or its duration (an alert starts at once if noise is still present). Manual Listen stays available during a pause.
- **Soft re-arm:** for 5 minutes after a pause ended through quiet, a new alert is display and vibration only; tone and audio follow only if the noise lasts 20 s (setting, can be switched off).
- **Always on:** connection loss, baby unit stopped and battery warnings sit outside profiles, pause and soft re-arm.
- **Removed:** alert style, "Vibrate only" escalation, "Stop sound" / "Stop vibration", the stop-for-event choice dialog and its warning, the per-event stop concept.
- **Core (Rust):** alert decisions (channel start times, volume step index, pause state and end, soft re-arm window) live in `guardedsleep-core`; platforms render and play. Input and event names are in `design.md`.
- **Copy:** 38 new keys in 20 locales (13 `critical`), 28 stable test ids shared by Android and web, obsolete discreet / snooze keys removed.

**Tier:** T0 (alpha).

**Out of scope:** adapting the start volume to the parent device's surroundings (`adapt-alert-volume-to-surroundings`, separate change); a higher noise threshold for loud surroundings at the baby unit (wanted by the owner, separate change after these, backlog `PLANNED`); an alert during a pause on much louder noise and a pre-warning before a pause ends (backlog `IDEA`); a smartwatch; changes to connection alarms, readiness or battery warnings.

**Persona impact** (`docs/concept/personas.md`):

- **B (daily home)** is served first: the default profile keeps everything immediate, the sequence matches what parents know from hardware monitors, and one-tap Pause with soft re-arm covers falling asleep next to the child. Trade-off: pause and soft re-arm add states a parent must understand; the pause banner and the explained setting carry that.
- **A (event)** is served by named profiles ("Party": vibration only or delayed sound) with a 2-tap switch and the warning plus hint that protect against forgetting the profile at home. Trade-off: more freedom to build a profile that does not wake the parent; the warnings mitigate it, the owner accepted it.
- **C (hardware recycler)** is not affected: all alert decisions run on the parent device; the baby unit keeps its noise gate and threshold.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `parent-alerts`: noise alert chain, lifecycle, volume steps, channels, profiles, pause and soft re-arm; alert style, discreet escalation and stop actions removed.

## Impact

- **Core:** `crates/guardedsleep-core/src/link/` (`noise_event.rs`, `state.rs`, `event.rs`, `handle.rs`, `constants.rs`): the noise event grows into the alert-decision engine; `SetSnooze` and `SetNoiseEscalation` are replaced; `ffi` and `wasm` binding surfaces change (`just api-snapshot`); vectors and simulation scenarios.
- **Android:** `platform` (`alerts/FeedbackPlan.kt`, `AlertController.kt`, `EscalationPolicy.kt`, `link/SnoozeState.kt`, `link/ParentModel.kt`, `settings/SettingsRepository.kt`, notifications), `ui-contract` models, `app` UI (alert screen, monitor, settings).
- **Web:** `apps/web/src/lib/contract`, `apps/web/src/lib/ui/parent-view.ts`, Svelte components for the same screens.
- **Locales:** `locales/*.json` (en master, 20 locales, `critical.json`), generated output.
- **Docs:** `docs/backlog.md` (PLANNED threshold item, two IDEAs), `redesign-calm-ui` adjusted (tasks 0.x).
- **Privacy:** profiles and the pause end time stay on the parent device; nothing new on the wire to the baby unit or the relay; no telemetry.
