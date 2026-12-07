# Proposal

## Why

Field test 2026-12-05: the level froze while the status read "listening". `fix-field-test-audio` fixes the baby core: after 3 s without capture buffers the heartbeat carries no `rms`, after 30 s `mic_silent` is raised. The parent still maps a missing `rms` to 0.0 and draws flat, calm bars, and drops a heartbeat older than 12 s to 0 silently. A parent sees "quiet" where the monitor knows nothing.

This was group 2 and 3 of `fix-field-test-audio`; it was split out on 2026-12-06 unchanged, because it edits `ParentModel.kt`, `UiContract.kt` and `parent-model.ts`, which `rework-noise-alerting` rewrites, and the rest of that change should not wait for it.

## What Changes

- **Parent: unknown is not zero.** A heartbeat without `rms`, or no heartbeat for 12 s while no audio streams, makes the level "unknown": the sound strip shows the existing no-sound look instead of flat bars (Android and web). The strip is unchanged during the parent's own talk. "All quiet since" is hidden while unknown.

## Capabilities

### New Capabilities

### Modified Capabilities

- `audio-monitoring`: the parent shows an unknown level apart from silence.

## Impact

`apps/android` (`platform` `ParentModel.kt`, `ui-contract` `UiContract.kt`, `app` `SoundStrip.kt`), `apps/web` (`parent-model.ts`, `SoundStrip.svelte`), `locales/*.json` (no new key; reuses the no-sound text), JVM, Compose and Vitest tests. No core or protocol change. Tier T0, after `rework-noise-alerting`.
