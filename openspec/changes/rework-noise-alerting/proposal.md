# Proposal

## Why

The owner (product owner, 2026-12-04, after two UX reviews, a critical review and a persona walk-through) decided that noise alerting works like a classic baby monitor: when the threshold is crossed the screen stays on, one short warning tone sounds, and the live audio from the nursery follows and gets louder in steps. The transmitted audio is the alarm. The alert style "Sound" / "Vibrate only", the escalation from vibration to sound, the "Stop sound" / "Stop vibration" actions and the 10/30 minute pause no longer fit that model. Parents need five simple presets plus one custom setting, a quick switch for the evening, and one Pause control for settling the child.

This change alters a core concept (the alert model, the per-event stop concept, the discreet escalation) and several prior decisions (ADR-005, ADR-011, `add-discreet-alert-profile`, parts of the active `redesign-calm-ui`), so the Critical Reviewer role applies (AGENTS.md section 6); its findings are in the owner's revised decision record. The owner confirmed all remaining values and answered questions Q1 to Q12 on 2026-12-04; they are recorded in `example-map.md`.

Wording rule from the owner: the app detects noise (loudness) only, never what it is. No copy, spec or example names a cause; it says "noise" or "sound from the nursery".

## What Changes

- **Alert sequence:** the screen stays on at normal brightness for the whole alert (the wake lock is released at its end; no dimming), one warning tone of about 2 s, then the live audio. Audio rises in 5 steps, one every 20 s, and the tone repeats at every step. **Safety net:** full volume at the latest 90 s after the sound starts. Only Pause or Listen counts as a reaction; opening the app does not. **Behaviour change** for the sound alert.
- **Settings:** five presets (Sound and vibration, default; Vibrate first; Screen and sound; Vibrate only; Screen only) plus "Custom" with two controls, Vibration and Sound, each Off / Now / 30 s / 1 min, at least one Now. The display is always on with no delay. A setting is risky when it has no sound. The parent picks the default in Settings (a risky default needs confirmation); the quick switch lasts for the session only. Replaces the alert style and the escalation to sound (**BREAKING** for the stored `alert_style` and escalation settings; migrated on first start, design D7).
- **Risky settings:** a one-time warning when saving, a state line naming the effect, a never-folded chip with a one-tap switch.
- **Pause:** one control on the alert screen and in the notification, 10 minutes per tap; the banner shows one sentence with a clock time and offers 5 / 10 / 30 minutes and End; Undo (longer with a screen reader). The pause ends at the first of 2 minutes of quiet or its duration. 60 s of loud time within 2 minutes is a **breakthrough**: the pause ends and a soft alert starts. A duration end with noise present also starts soft. Missing reports never count as quiet; link loss ends the pause. Manual Listen stays available.
- **Soft window:** after a pause ended in quiet, for 10 minutes (5 / 10 / 20 / 30, can be switched off) a new alert is display and vibration at once; tone and audio start after 20 s of loud time within 60 s ; delays never add up.
- **Output:** never force the phone speaker; output follows the system route, the state line names a non-phone output by route type (headphones for a wired route, USB audio, or Bluetooth with the device name, never "headphones" for Bluetooth; no claim on the web); a disconnected output falls back to the phone speaker with a hint naming the type; readiness covers silent mode, Do Not Disturb, low alarm volume and Bluetooth.
- **Direct fixes:** a missed-alert notification, a test alert compressed to 3 s, pause and soft window end times kept across restarts, a screen flash option with a one-time risky warning for hearing-impaired parents, and connection, baby-unit and battery alerts on all channels.
- **Removed:** alert style, "Vibrate only" escalation, "Stop sound" / "Stop vibration", the stop-for-event dialog, free per-channel delays and named profiles (the latter now a backlog `IDEA`).
- **Core (Rust):** alert decisions (channel starts, tone repeats, volume step index, pause state and end, breakthrough, soft window) live in `guardedsleep-core`; platforms render and play. Names are in `design.md`.
- **Copy:** 47 new keys in 20 locales (21 `critical`), 29 stable test id families shared by Android and web, obsolete discreet / snooze keys removed.
- **Spec size:** 39 requirements (7 modified, 23 added, 9 removed) with 96 scenarios in `parent-alerts`, plus one removed requirement in `link-supervision`.

**Tier:** T0 (alpha).

**Out of scope:** adapting the start volume to the surroundings (`adapt-alert-volume-to-surroundings`); detection quality at the baby unit (backlog `PLANNED` "Detection quality at the baby unit"); named custom profiles, a pre-warning before a pause ends and touch-to-duck the live audio (backlog `IDEA`); screen dimming (rejected); a smartwatch; changes to connection alarms or battery thresholds.

**Persona impact** (`docs/concept/personas.md`):

- **B (daily home)** is served first: the default preset keeps everything immediate, the sequence matches hardware monitors, and one-tap Pause with the soft window covers falling asleep next to the child. Trade-off: pause and soft window add states a parent must understand; the banner sentence and the explained setting carry that.
- **A (event)** is served by "Vibrate only" or "Vibrate first" with the quick switch and the warning plus chip that protect against forgetting it at home. Trade-off: a setting without sound may not wake the parent; the owner accepted it.
- **C (hardware recycler)** is not affected: all alert decisions run on the parent device; the baby unit keeps its noise gate and threshold.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `parent-alerts`: noise alert chain, lifecycle, volume steps and safety net, presets and Custom, pause with breakthrough, soft window, output routing and readiness, missed-alert notification, screen flash; alert style, discreet escalation and stop actions removed.

## Impact

- **Core:** `crates/guardedsleep-core/src/link/` (`noise_event.rs`, `state.rs`, `event.rs`, `handle.rs`, `constants.rs`): the noise event grows into the alert-decision engine; `SetSnooze` and `SetNoiseEscalation` are replaced; `ffi` and `wasm` binding surfaces change (`just api-snapshot`); vectors and simulation scenarios.
- **Android:** `platform` (`alerts/FeedbackPlan.kt`, `AlertController.kt`, `EscalationPolicy.kt`, `link/SnoozeState.kt`, `link/ParentModel.kt`, `settings/SettingsRepository.kt`, notifications), `ui-contract` models, `app` UI (alert screen, monitor, settings).
- **Web:** `apps/web/src/lib/contract`, `apps/web/src/lib/ui/parent-view.ts`, Svelte components for the same screens.
- **Locales:** `locales/*.json` (en master, 20 locales, `critical.json`), generated output.
- **Docs:** `docs/backlog.md` (PLANNED detection quality, three IDEAs; already edited), `redesign-calm-ui` adjusted (tasks 0.x).
- **Privacy:** settings, the pause end time and the soft window stay on the parent device; nothing new on the wire to the baby unit or the relay; no telemetry.
