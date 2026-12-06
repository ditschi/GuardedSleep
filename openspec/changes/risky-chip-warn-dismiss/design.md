# Design

## D1 Where the dismiss lives

Options:

- A: a flag in the parent session state in `platform`, exposed through `ParentMonitorState` (`riskyChipDismissed`), reset when the monitoring session starts. Pros: testable at the DSL seam, one place, the web store mirrors the shape. Cons: one more contract field.
- B: `remember` state in the Compose screen. Pros: tiny. Cons: lost on rotation or navigation, not testable at the DSL seam, the web would differ.

Recommendation: A. Memory only, never DataStore or saved state (the setting is safety relevant, a stored dismiss could outlive the session).

## D2 Colours

`SafetyColors.warnContainer` and `SafetyColors.warn` on Android, `data-level="warn"` (the `--safety-*` tokens) on the web, so night mode cannot tint it (`ui-appearance`). The dismiss button is an icon button with a catalogue label and test id `alert_risky_dismiss_button`.

## Discarded alternatives

- Neutral chip (the `rework-noise-alerting` spec): calm, but the owner wants the risk to stand out (2026-12-06).
- Warning chip without dismiss: an orange card all night for a parent who chose vibration on purpose.
- Dismiss stored until the setting changes: outlives the session; the owner wants it back at every start.
