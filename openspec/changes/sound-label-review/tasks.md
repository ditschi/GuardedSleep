# Tasks

Briefs for the `implementer`. Debug builds only; shadow mode; no change to the Rust core, the wire, the gate or an alert.

- **Slice workflow:** each slice starts with a red acceptance test marked `spec: sound-classification/<slug>` and ends green with a commit.
- **Layer rules:** UI renders contract models only; the debug implementation lives in `platform/src/debug`, the screen in `app/src/debug`; release gets the interface and data classes of `ui-contract` and a stub, no implementation. Copy only in `locales/en.json` under `native.dev.*`. Stable snake_case `testTag` ids. Never hand-edit screenshot baselines.

## 0. Gate

- [x] 0.1 Examples decided by the panel (owner review pending), specs and tasks match.
- [x] 0.2 Critical review: the Critical Reviewer's guardrails are scenarios (`design.md`, "Review answers").

## 1. Slice: store, queue and stats

Scenarios: `sound-classification/entry-holds-a-label-after-review`, `sound-classification/a-label-survives-the-retention-sweep`, `sound-classification/labelled-entries-stay-ciphertext`, `sound-classification/interrupted-relabel-keeps-the-old-entry-failure`, `sound-classification/review-queue-puts-unclear-snippets-first`, `sound-classification/every-fifth-clear-snippet-is-a-control-sample`, `sound-classification/unsure-is-stored-apart-and-counted-as-child`, `sound-classification/fewer-than-30-labels-show-counts-only-failure`

- [x] 1.1 Red: store tests (label round trip, survives the sweep, ciphertext, interrupted relabel) and pure queue and stats tests.
- [x] 1.2 Green: `DevSoundStore.setLabel` (sealed tmp file, rename, tmp sweep), entry reads without the snippet, `ReviewQueue.kt`, contract data classes.

## 2. Slice: contract, debug implementation, player, block

Scenarios: `sound-classification/playback-is-refused-while-monitoring-failure`, `sound-classification/playback-is-refused-while-classify-is-on-failure`, `sound-classification/playback-starts-only-on-a-tap-and-writes-no-file`, `sound-classification/leaving-the-review-stops-playback`, `sound-classification/labels-are-deleted-with-the-collected-data`, `sound-classification/review-sends-nothing-over-the-network`

- [x] 2.1 Red: `DevSound` tests with a fake `PcmPlayer` for the playback block, leaving, delete and the source grep.
- [x] 2.2 Green: `DevSettings` review members, `PcmPlayer` and the `AudioTrack` implementation, the monitoring-stop hook, `native.dev.review*` keys.

## 3. Slice: Compose screen and release check

Scenarios: `sound-classification/stats-show-missed-children-first`, `sound-classification/stats-without-labels-carry-the-no-truth-caption`, `sound-classification/review-screen-states-its-limit`, `sound-classification/review-screen-blocks-screenshots`, `sound-classification/release-build-has-no-review-screen`

- [x] 3.1 Red: screen tests by tag (queue, lines, caption, secure flag) and the release test.
- [x] 3.2 Green: `DevReviewScreen` in `app/src/debug`, release stub, export README line, `debug-sound-check.sh` and release check: no player class in release.

## 4. Close

- [x] 4.1 Targeted tests, `just lint-code`, `just fmt-check`, `just spec-check`, `just code-health --changed`.
