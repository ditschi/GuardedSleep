# Risky chip in warning colour, dismissible for the session

## Why

`rework-noise-alerting` shows a neutral chip on the monitor while a setting without sound is active ("No sound: you may sleep through it", one tap "Switch to …"). The owner compared a neutral and a warning-coloured mockup (2026-12-06) and chose the warning colour, so the risk stands out at night, with a way to hide the chip once the parent has seen it: a parent who chose "Vibrate only" on purpose should not look at an orange card all night.

## What Changes

- The risky chip takes the warning colours (`SafetyColors.warn` / `--safety-warn`), like other safety chips (AGENTS.md section 5.3).
- The chip gets a dismiss button. Dismissing hides it for the running monitoring session only; it is held in memory, never stored, and shows again at the next monitoring start.
- Android first, then the web client, in the same change.

## Impact

- Specs: `parent-alerts` (MODIFIED "Alert state line and risky chip").
- Code: `AlertSettingViews.kt` (Android), the parent session state in `platform` and `UiContract.kt`, `RiskyChip.svelte` and the web parent store, `locales/en.json` (one new key for the dismiss label).
