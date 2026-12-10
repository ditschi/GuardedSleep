# Proposal

## Why

The owner wants the alert audio to start at a fitting level for where the parent is: louder at a party, quieter in a silent bedroom at night, then rising in steps from there (owner decision record, 2026-12-04). `rework-noise-alerting` makes the transmitted audio the alarm and starts it at a minimum level that is audible in a quiet bedroom. At a party that minimum is too low, so the parent may miss the first seconds. Today the parent can only turn the playback gain up for good, which is too loud in the bedroom.

This change touches the security model and a core concept: the parent unit has never asked for `RECORD_AUDIO`, and "no audio is captured on the parent" has been a quiet guarantee. It also touches the parent foreground-service type that `add-talk-back` deliberately left alone (its Critical Review S15). The Critical Reviewer and the Security Architect roles are therefore mandatory (AGENTS.md section 6); see design "Review".

## Dependency

This change builds on `rework-noise-alerting` (warning tone, then transmitted audio, volume steps from a minimum level). It does not redefine anything from it (its presets and Custom, the safety net of full volume at the latest 90 s after the sound starts, the repeating warning tone): it only chooses the **start step** of the volume steps. It is applied after `rework-noise-alerting` (tasks.md 0.1). Wherever this change says "step", "minimum step" or "maximum step", it means the steps of that change.

## What Changes

- At the start of a new full noise alert, the parent unit measures the loudness around itself for about one second, **before** its own warning tone, and starts the alert audio at a step chosen from that value: the minimum step in a quiet room, higher steps in loud surroundings, never the maximum step.
- The measurement can only raise the start step above the minimum, never lower it.
- If the measurement is off, not allowed, silenced by the system, late or invalid, the alert starts at a fixed start level from the settings (default: the minimum step). No alert waits for a measurement longer than 1 500 ms.
- Privacy: the measured value is one number held in memory; no audio is recorded, stored or sent; the value never appears in a message, log or notification. A setting, off by default, with a plain disclosure, switches the feature on; the microphone permission is asked only when the setting is turned on, never during an alert.
- The measurement is requested when the sound channel is due (at once with "Sound and vibration", at 60 s with "Vibrate first", never with sound off); with a wired (headphones) or Bluetooth route the start is the minimum step without measuring. The adapted start step is the initial step of the sibling's schedule and never delays its 90 s bound.
- Security review (2026-12-04) folded in: at most one measurement per event and per 60 s, a bounded platform request, silence detection beyond zeros, the service type only with setting and permission, and a leak proof beyond the canary (design "Security review").
- The test alert measures too and names the start volume it chose, so the parent can check it before relying on it.
- The web parent does the same with a short microphone stream that is closed at once.
- The mapping from level to start step lives once in the Rust core as a pure function with vectors; the platforms only measure.

Tier: T0 (alpha). Out of scope: continuous ambient sampling, adapting at the baby unit (the higher noise threshold for loud surroundings at the baby is a separate backlog item), adapting tone volume, learning or per-place profiles, time-of-day rules, the volume steps themselves and their timing (`rework-noise-alerting`).

## Capabilities

### New Capabilities

### Modified Capabilities

- `parent-alerts`: ADDED requirements for the adapted start step, the fallback, the measurement order, local-only handling, the setting and disclosure, and the test alert.
- `web-client`: ADDED requirements for the web parent's short measurement stream and the microphone permission asked once, at the switch.

## Impact

- Core: new pure module (level to start step), new input `ambient_frames` / `ambient_unavailable`, new action `measure_ambient`, a 1 500 ms timer; vectors; binding snapshots (`just api-snapshot`).
- Android: `platform` measurer (`AudioRecord`, raw source), permission flow, `MonitorService` foreground-service type on the parent, setting and disclosure in the settings screen, test alert sheet line, catalogue keys.
- Web: measurer in the browser link driver (`getUserMedia`), setting, catalogue keys.
- Specs: `parent-alerts`, `web-client`. Glossary: "ambient level", "start step".

## Persona impact

- **A (event)**: the main beneficiary. At a party or a restaurant the first seconds of audio are heard. Cost: one permission and one switch, to be set before leaving home. With a wired (headphones) or Bluetooth route the start level stays at the minimum (ear safety), so A is not surprised by a loud alert in the ears.
- **B (daily home, default)**: the bedroom is quiet, so the start step equals the minimum and nothing changes. B pays no microphone cost because the setting is off by default and the permission is never asked unless B turns it on.
- **C (hardware recycler)**: not affected; the baby unit measures nothing new.
