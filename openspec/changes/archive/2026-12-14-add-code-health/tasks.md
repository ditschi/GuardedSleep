# Tasks

Branch `feat/code-health`. Tasks follow design §0 (ai-health); the original plan in §1–§3 is superseded for Rust and TypeScript. Each implementation task is a brief for the `implementer` sub-agent. Layer rule: build tooling only (`scripts/`, `tools/`, `justfile`, hooks, CI, docs, `.claude/`); refactoring tasks (group 6) change product code without changing behaviour. Every version-specific setting carries a comment with a doc link (AGENTS.md §5.2); dependencies are added through pnpm and mise, never with invented versions.

## 1. Tools and pins

- [x] 1.1 **ai-health pin.** Needs the owner's confirmation in this session first (design §0). `tools/code-health/aihealth.lock.txt` from `uv pip compile --generate-hashes` of `git+https://github.com/epatel/ai-health@033d1867fe514867d944d9387ee72db0188eed47`; `just setup` installs it into `target/code-health/venv` with `uv pip sync --require-hashes`. Check whether grammars are downloaded at run time and from where; the gate must work offline after setup. Acceptance: `just setup` on a clean clone; `target/code-health/venv/bin/aihealth --version` prints 0.4.0.
- [x] 1.2 (Kotlin done 2026-11-28: ai-health v0.7.1, `tools/code-health/android.toml`) **Svelte:** ESLint + eslint-plugin-svelte + sonarjs as root devDependencies, a report without score (owner decision). **Kotlin:** via ai-health (design §0); no detekt, no own score aggregator, no tree-sitter check. Not built (owner 2026-12-14): Svelte ESLint moved to the backlog as an IDEA, decision pending, because ai-health and svelte-check cover most of it.

## 2. Profiles

- [x] 2.1 `tools/code-health/{rust,web}.toml` with the "strict" profile (design §0), each value commented, paths per component; `android.toml` (`large_file = 600`, done 2026-11-28 on upstream v0.7.1); test paths via `[[overrides]]`. Acceptance: `aihealth scan crates --config tools/code-health/rust.toml` reproduces the trial (about 4.23).

## 3. Gate

- [x] 3.1 `justfile`: `code-health` recipe, always with `--config` (design §0, usage rules) (scan report per component; `--changed [base]` → `aihealth delta --base`; `--staged`; `--json` → `--format json`); `_lint-code` runs the delta against `git merge-base origin/main HEAD` per component, plus the suppression-reason regex check; CI checkout uses `fetch-depth: 0`. `lefthook.yml`: pre-commit `aihealth delta --staged` per component. `.github/workflows/ci.yml`: cache `~/.cache/tree-sitter-language-pack` if grammars are downloaded. Acceptance: `just lint`, `just lint-workflows`; a scratch commit with a function nested four levels deep fails the hook and `just lint-code`.
- [x] 3.2 CI compares each component score between merge base and head (no drop > 0.01; owner decision, design §0). `docs/ci-gates.md`: name the check in the `lint` row with a runbook. Acceptance: `just lint-text`.

## 4. Docs and agents

- [x] 4.1 `docs/contributing/code-health.md` (score, smells, thresholds, how to fix each smell, suppressions, baseline, the Steckbrief from design §11); AGENTS.md: §4 command row, new §5.5 "Code health" (run `just code-health --changed` before every commit; fix, do not suppress). Acceptance: `just lint-text`.
- [x] 4.2 `.claude/skills/code-health-fix/SKILL.md` (design §6). Acceptance: an agent run on one hotspot follows it end to end. Not built (owner 2026-12-14): moved to the backlog as an IDEA.
- [x] 4.3 Refactor sweep: update `.claude/skills/refactor-sweep/SKILL.md` and `.claude/agents/refactor-scout.md` per design §6; propose the scheduled-task prompt change to the owner (not applied without approval).
- [x] 4.4 Install the skills.sh skills the owner approved, project-locally, and reference them from `code-health-fix`. Not built (owner 2026-12-14): moved to the backlog as an IDEA.

## 5. Final checks of the tooling PR

- [x] 5.1 `just lint` and `just test` green; report any SKIPPED task; `openspec validate --all --strict`. Covered by the CI of the archive PR (owner 2026-12-14).

## 6. Refactoring toward 10 (floor 9.5) (one commit per step, separate PRs per area)

- [x] 6.1 Rust core hotspots (`link.rs`, `protocol.rs`, `envelope.rs`, `conformance.rs`, `session.rs`, `tests/common/mod.rs`): vectors and traces unchanged; `scripts/cargo.sh test`, `just test-affected`, `just code-health --changed --check` per step. Splitting `link.rs` into modules: approved by the owner on 2026-11-29 (public API, vectors and traces unchanged).
  - Measured 2026-12-13 (`just code-health`, crates, with #334 merged): the named files (`link/`, `protocol/`, `envelope/`, `conformance`, `session`, `tests/common/mod.rs`) have no finding and score 10.0; the only file suppressions there are `primitive_obsession` or `low_cohesion` with a stated reason (link `quality`, `quality_flow`, `ambient`, `test_support`, `tests/ambient_scene`, `protocol/device_status`).
- [x] 6.2 Simulation, relay, server, i18n-gen, public-lists: `world/` (21 files, `synth.rs` included) and all other files of these crates score 10.0 (crates score 10.0, measured 2026-12-13); the sole suppression is `sim/canary.rs` (`primitive_obsession`, byte scanner).
  - Measured 2026-12-14 (`just code-health --component rust`, 637 files, project score 10.0): no file is below 9.5; `guardedsleep-core/tests/common/scenario.rs` and `tests/link_pair/room_activity.rs`, once 9.3 and 9.41 for `code_duplication`, score 10.00 with no finding since #338 (shared `baby_level` driver).
- [x] 6.3 Android platform (`LinkController.kt` and the rest of `platform`): JVM tests green.
  - Measured 2026-12-14: every `platform` file scores 10.00 (`LibWebRtcMediaEngine.kt` was 7.43; test duplication in the manager, mailbox and devsound tests removed through shared helpers).
  - Done so far: `LinkController.kt` (578 code lines, score 10.00) and `ParentModel.kt` (484, score 10.00) lost their `large_file` suppressions; split into `RunSlot`, `ControllerRunHost`, `HubInviteMaker`, `RunLifecycle`, `ListenState` and `NoiseEventTracker`.
- [x] 6.4 Android UI screens (`ParentMonitorScreen.kt`, `AlertScreens.kt`, `BabyScreens.kt`, `StatusBar.kt`, `TalkWidgets.kt`): Roborazzi baselines unchanged, `testTag`s unchanged.
  - Measured 2026-12-13: all five named screen files (and every `app/src/main` file) score 10.00 with no finding; Roborazzi baselines and `testTag`s untouched. What was left under 9.5 in `app/` was test-code duplication (acceptance `setUp`, parent-night restart, dominant-colour and text-walk probes, talk-screen setup, journey pairing): moved into `AcceptanceSetup.kt`, `SemanticsProbes.kt`, `ShotSupport.kt` and `Flows.kt`. The shared `show`/`connected` helpers of `MonitorAlertTests.kt` and `MonitorBannerTests.kt` now live in `ShotSupport.kt` (both 10.00). `BabyScreens.kt` and `TalkWidgets.kt` no longer exist; their successors (`BabyKioskScreen`, `BabyMonitorScreen`, `BabyStatus`, `BabyDialogs`, `PairBabyScreen`, `TalkTile`, `TalkStatus`, `TalkInterrupt`) all score 10.00.
- [x] 6.5 Web client and E2E helpers (`web-controller.ts`, `apps/e2e/tests/utils/layout.ts`): Vitest and Playwright green.
  - Measured 2026-12-13: both files already score 10.00 with no finding (`web-controller.ts` 972 code lines, under the 1000 bar; `layout.ts` 141); nothing to split, no suppression in either. The `apps` web component scores 9.94; its remaining findings are test-code duplication (`39-web-qr-scan.spec.ts`, `removed.test.ts`, `site-try-it.spec.ts`), not in 6.5.
- [x] 6.6 When the repo reaches ≥ 9.5: empty the baseline, report before/after scores and remaining smells; archive with `/openspec-archive-change`.
  - Measured 2026-12-14: no baseline file exists (the ratchet of the first design was replaced by the merge-base comparison in `_code-health-gate`, which needs no baseline), so there was nothing to empty; the gate passes. Scores before (2026-11-28) -> after: `crates` 4.74 -> 10.00, `apps` 7.34 -> 9.96, `packages` 9.67 -> 10.00, `apps/android` 7.01 -> 9.99. No file is below 9.5 (lowest 8.27, the e2e spec `21-web-pairing-storage.spec.ts`, which is a warning, not below the project floor of 9.5 per component).
  - Remaining smells: 13 findings in 8 files, all test code. Code Duplication 12 (web 5: `21-web-pairing-storage`/`22-web-remember-browser`/`41-web-connection-row` e2e specs, `utils/web.ts` vs `40-web-local-stack.spec.ts`, `connected-since-start.test.ts` vs `controller-fixtures.ts`, `parent-model-other-parent.test.ts` vs `parent-model-sensitivity.test.ts`; Android 5: `MonitorAlertTests` vs `MonitorBannerTests`, `ParentGateOnBabyAcceptanceTest` vs `ParentSensitivityAcceptanceTest`). Low Cohesion 1 (`ManualScheduler.Job`, Android test fixture). Rust has none.
