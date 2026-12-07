# Tasks

Briefs for the `implementer` sub-agent. Every slice starts with a red acceptance test at the seam of the example map, carrying the marker `spec: <capability>/<scenario-slug>` (the scenario title in kebab case). The implementer stops after the red test; the planner confirms a solid red before the implementation starts (AGENTS.md section 10). A slice ends with a commit with the test green. Layer rules: UI in `app` renders `ui-contract` models only; no core, relay or protocol change; copy only in `locales/*.json`; no new dependency; never hand-edit screenshot baselines.

## 0. Prerequisites (planner)

- [x] 0.1 `add-talk-back` is on `main` (built); archive this change after it (design 4). Verify: `openspec validate --all --strict` shows no "Archive would refuse" for this change.
- [x] 0.2 The owner confirmed every example on 2026-12-06 (example map).

## 1. Slice: 500 ms hold with ring and tick (Android)

Scenarios: `talk-back/press-shorter-than-the-hold`, `talk-back/press-reaches-the-hold`, `talk-back/ring-during-the-hold`, `talk-back/reduced-motion`, `talk-back/press-that-began-on-listen-failure`.

- [x] 1.1 Red: a Compose/Robolectric test on `TalkTile` with a fake clock and haptic recorder: 400 ms then release sends nothing and shows the hint; 500 ms requests the talk; the ring progress runs from press to activation and one tick is recorded at the press; with reduced motion the ring is static; a press begun on Listen never requests a talk. Verify: fails on the 300 ms constant.
- [x] 1.2 Green: `HOLD_MS = 500` in `TalkTile.kt`, ring and tick, reduced-motion check. New copy: none. Verify: the 1.1 tests, `just test-android app TalkTests`.
- [x] 1.3 Commit with the tests green.

## 2. Slice: 500 ms hold with ring (web)

Scenarios: `web-client/browser-press-shorter-than-the-hold`, `web-client/browser-hold-reaches-500-ms`.

- [x] 2.1 Red: Vitest on `TalkButton.svelte` (`talk.test.ts`): 400 ms release sends nothing and shows the hint; 500 ms or Space held for 500 ms fires `onpress`; the ring attribute is set during the hold and static under `prefers-reduced-motion`.
- [x] 2.2 Green: `TALK_HOLD_MS = 500` in `talk-constants`, ring, reduced motion. Verify: Vitest, `svelte-check --fail-on-warnings`.
- [x] 2.3 Commit with the tests green.

## 3. Slice: screen-reader start and stop

Scenarios: `talk-back/start-and-stop-with-talkback`, `talk-back/screen-reader-talk-reaches-the-cap`, `talk-back/locked-device-with-a-screen-reader-failure`, `ui-appearance/stop-button-size`, `web-client/screen-reader-in-the-browser`.

- [x] 3.1 Red (Android): Compose semantics test: the talk tile exposes the custom actions "Start talking" and "Stop talking"; invoking Start requests the talk without a hold; a Stop button of at least 48 dp shows while talking and ends it; at 5 s left and at the cut haptics are recorded and the talk ends at 30 s; a locked device sends nothing. Red (web): Vitest and a Playwright case with a click without a hold starting the talk and the Stop button ending it.
- [x] 3.2 Green: actions and Stop button in `TalkTile.kt` and `TalkButton.svelte`; new keys `native.ui.talk.startAction`, `stopAction`, `stopButton` and `webScreens.talk.startAction`, `stopAction`, `stopButton` in `locales/en.json` and the other locales (`machineTranslated`). Verify: `just gen`, `just lint-text`, literal lint, tests of 3.1.
- [x] 3.3 Commit with the tests green.

## 4. Guards and close

- [x] 4.1 Guard tests (no red step) marked for `talk-back/release-after-ten-seconds` and `talk-back/finger-slides-off`; existing talk tests keep covering the foreground and lock rules. Screenshots of the talk tile are re-recorded once, batched, in the pinned build image (`just verify-android`), never hand-edited.
- [x] 4.2 (CI judges) `just mutants`, `just spec-check`, the `059-design-atdd` alignment review, `just lint`, `just test`. Report SKIPPED tasks. Done 2026-12-07: the change's code is on `main` with a green `ci-ok`, and `just spec-check` and `openspec validate --all --strict` pass on `origin/main`; `just mutants` diffs against `origin/main`, so it has nothing to check after the merge and was not rerun.
