# Proposal

## Why

The dev build can collect loud periods with a classifier score and, with "Keep audio snippets", a snippet each (`sound-classification`). Today the only way to learn whether the classifier would have helped is the 24 h export and an analysis on a PC. The owner asked for a way to listen to unclear snippets, mark them, and see on the phone whether the numbers say anything (2026-12-21). A three-role panel (Product Owner, Technical Architect, Critical Reviewer; `sound-consensus-proposal.md` of that session) agreed on a thin, debug-only review screen; the export plus PC analysis stays the evidence route for anything per frame.

Tier: T0 tooling for the alpha spike; it adds nothing to alpha or release builds. Persona impact (`docs/concept/personas.md`): none for parents; it serves the developer who is also the parent of the test child.

## What Changes

- A debug-only "Review" screen on the baby phone, reachable only from the developer settings (never from the monitoring screen). It lists snippets without a label, unclear first (alert sent and the top group is not child), plus every 5th clear snippet as a control sample.
- Playback of one snippet at a time from memory (`AudioTrack`, normal speed, no auto-play, no temp file). The debug implementation refuses to play while monitoring runs or "Classify noise" is on, not only the UI. The screen sets `FLAG_SECURE`.
- Three labels per snippet, stored distinct in the sealed entry (`label`: child, notChild, unsure; `labelledAtMs`), with the entry's 30-day retention, removed by "Delete collected data".
- Four stats lines, each with its caption (see `design.md`), and no percentage below n = 30.
- **Statement of limits (decided):** these numbers can show that the classifier is NOT good enough. They can never approve a use that changes an alert: they cover recorded loud periods only, one child and one labeller. Any alert use needs its own change with the phone bench, a per-frame replay and a multi-home data set.
- Out of scope: parent-reaction correlation, 2x playback speed, share intents, longer export windows, stats without their captions, any change to the Rust core, the wire, the gate or an alert.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `sound-classification`: the closed report entry field list gains the label and its time; a new requirement "Developer reviews and labels snippets".

## Impact

- Android only, debug source sets (`platform/src/debug`, `app/src/debug`), the `DevSettings` contract in `ui-contract` (interface and data classes only; release holds no implementation), `locales/en.json` (`native.dev.*` keys), `scripts/poc/debug-sound-check.sh` and the release-APK assertions (no player class in release).
- No Rust core, wire, gate, web or alert change. No new dependency. No network API in the new files.
- Guardrails of the panel's Critical Reviewer are spec scenarios and tested.
