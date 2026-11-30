# Code health

GuardedSleep measures code structure with [ai-health](https://github.com/epatel/ai-health) (MIT, deterministic, no AI in the scoring), pinned to v0.7.2 = commit `1c233dd5bed0fd26c6ab0c8b8eecd34c23f247b7`. A score runs from 0 to 10; **the goal is 10 (no finding), 9.5 is only the floor per component** on the way there. Design and decisions: `openspec/changes/add-code-health/design.md` §0.

## What is measured

| Component | Path (profile)              | Score today | Notes                                                                                                                      |
| --------- | --------------------------- | ----------- | -------------------------------------------------------------------------------------------------------------------------- |
| `rust`    | `crates/` (`rust`)          | 4.74        | Incl. integration tests and inline `#[cfg(test)]` modules (`score_test_modules = true`)                                    |
| `web`     | `apps/` (`web`)             | 7.34        | `apps/web` and `apps/e2e`, TypeScript and JavaScript incl. tests; Svelte not scored; `android/*`, `pkg/`, `dist/` excluded |
| `web`     | `packages/` (`web`)         | 9.67        | Incl. tests                                                                                                                |
| `android` | `apps/android/` (`android`) | 7.01        | Kotlin (ai-health v0.6.0+ Kotlin adapter); `build/` excluded; `.kts` build scripts not scored by ai-health yet             |

Test code: Primitive Obsession is off in test code (owner decision 2026-11-24), everything else applies. Each profile switches it off with an `[[overrides]]` table for its test paths (Rust: the integration test folders `crates/<crate>/tests/`, one entry per crate; web: `e2e/*`, `*.test.ts`, `*.spec.ts`, `src/test/*`, test fakes; Android: `src/test/*`, `src/androidTest/*`, `test-fixtures/*`). Rust test code under `src/` keeps Primitive Obsession, inline `#[cfg(test)]` modules and `src/<module>/tests/*.rs` files alike (owner decisions 2026-11-24 and 2026-11-30): moving a test module into its own file does not switch the check off.

ai-health matches `exclude` and override patterns against every suffix of a path, not only from the scanned root, so a pattern such as `*/tests/*` can catch directories it was not meant for. The patterns were checked against `git ls-files` and the `scan --format json` file list (2026-11-29): excludes drop only `apps/android` from the `apps` scan, `gradlew`, one generated file in `public-lists` and `.d.ts` files; the overrides catch only test code. Accepted side effects: `apps/e2e/playwright.config.ts` and `apps/e2e/scripts/generate-fixtures.mjs` count as test code (test tooling); `packages/core-wasm/vitest.config.ts` counts as production code. Re-check after adding a test directory or helper outside these patterns. Generated output, `target/`, `node_modules/` and shell scripts are out of scope.

## Profile "strict"

One file per component in `tools/code-health/` (`rust.toml`, `web.toml`, `android.toml`), each value commented there; an `[[overrides]]` table sets `primitive_obsession = 0` for test paths. `aihealth config --file <file> --config <profile>` shows the values one file is scored with. Every call passes `--config`; without it ai-health silently reads `<path>/.aihealth.toml` or its defaults.

| Key                              | Value  | Meaning                                                               |
| -------------------------------- | ------ | --------------------------------------------------------------------- |
| `thresholds.large_file`          | 1000   | Code lines per file before Large File (CodeScene default; Kotlin 600) |
| `thresholds.primitive_obsession` | 0.3    | Share of primitive-typed parameters per file (CodeScene default)      |
| `score.decay`                    | 8      | Score falls faster with severity than the default 15                  |
| `score.symbol_cap`               | 4      | ai-health default, kept explicit                                      |
| `score.density_loc`              | 100000 | No relief for large files through finding density                     |
| `delta.tolerance`                | 0.0    | Any score drop of a changed file fails the delta                      |
| `rust.score_test_modules`        | true   | `rust` only: `#[cfg(test)]` modules are scored                        |

All other thresholds are ai-health's defaults, which follow CodeScene: cyclomatic complexity 9, cognitive complexity 15, Large Method 70 lines, 4 arguments, nesting depth 3, Bumpy Road, Complex Conditional, duplication across files.

## Commands

| Command                             | Effect                                                                                                                                                             |
| ----------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `just setup`                        | Builds the venv `target/code-health/venv` (hash-locked `uv pip sync --require-hashes`, ai-health from its commit pin) and pre-loads the grammars; skips without uv |
| `just code-health`                  | ai-health score per scanned path (`crates`, `apps`, `packages`, `apps/android`, each with the tool's own project score)                                            |
| `just code-health --component rust` | One component (`rust` = `crates`, `web` = `apps` and `packages`, `android` = `apps/android`)                                                                       |
| `just code-health --json`           | `aihealth scan --format json`, one JSON object per path (a single object with `--component rust`)                                                                  |
| `just code-health --changed [base]` | `aihealth delta` since the merge base with `base` (default `origin/main`), uncommitted files included; exits non-zero on degradation                               |
| `just code-health --staged`         | `aihealth delta --staged` (what the hook runs)                                                                                                                     |

The gate is `just lint-code` (recipe `_code-health-gate`): `aihealth delta` per path against `git merge-base origin/main HEAD` (tolerance 0 from the profiles), then the project score of each path must not fall more than 0.01 below its score at the merge base (`delta` reports file scores only, so the base tree is extracted with `git archive` and scanned), then the suppression check. The lefthook jobs `code-health` (staged delta, skips quietly before `just setup`) and `code-health-suppressions` run the same pieces. CI needs `fetch-depth: 0` for the merge base and caches `~/.cache/tree-sitter-language-pack`; the grammars are downloaded once at setup (tree-sitter-language-pack checks their SHA-256) and everything runs offline afterwards.

Updating ai-health is a manual step (Renovate cannot bump a git commit): change the commit in `tools/code-health/aihealth.in`, recompile the lock with `uv pip compile --generate-hashes`, read the upstream changelog, because scores move between releases.

## Suppressions

Only file-wide, with a reason, as a comment in the file:

```
// aihealth: disable=<smell> -- <reason of at least 10 characters>
```

Without the `--` separator ai-health silently does not apply the suppression, so the check in `just lint-code` and lefthook fails on any marker without a reason of 10 characters or more. Since v0.7.0 ai-health lists unknown or malformed markers in its report, but it does not fail on them and does not require a reason, so the check stays. Prefer fixing the smell; a suppression is for generated tables and the like, never for "too much work".

## Fixing each smell

- **Large File:** split by responsibility into modules (a directory with `mod.rs` or `index.ts`); keep public paths stable with re-exports.
- **Large Method, Brain Method:** extract named steps; a method that is large, complex and nested needs a split first, then the rest.
- **Complex Method, High Cognitive Complexity:** early returns and guard clauses, table-driven `match`, one decision per function.
- **Deep Nesting, Bumpy Road:** flatten with guard clauses, move the inner block into a function; a bumpy road is several nested chunks in one function, so one function per chunk.
- **Complex Conditional:** name the condition (`fn is_...`), one operator pair per expression.
- **Excess Arguments:** group related parameters into a struct or object.
- **Primitive Obsession:** newtypes or small structs for ids, durations, keys; typed enums instead of strings.
- **Code Duplication:** extract the shared logic; in tests a helper or builder, also across crates and files.
- **Low Cohesion:** split the type into parts that share state.

Never dodge a finding without fixing its cause: do not remove or weaken type annotations (no `any`, no dropped types), add purely cosmetic type aliases, or move code into other files or modules only to fall below a check's minimum (for example fewer than 10 typed parameters so Primitive Obsession is skipped). A real fix is a parameter object, newtype or struct that improves the code; otherwise the finding stays for now, with a reasoned file-wide suppression.

Behaviour stays unchanged in refactorings: conformance vectors and traces must not change, and the tests of the area run per step.

## Steckbrief Code Health

Fixed outline for the later comparison across the owner's six repositories.

### 1. Messumfang

Tracked `.rs`, `.kt`, `.ts` and the `<script>` part of `.svelte` files, test code included (with the test smells). Not counted: generated bindings, `*.d.ts`, `build/`, `target/`, `node_modules/`, generated i18n output, shell and `.mjs` tooling scripts (small, their own lint covers them), Svelte templates (no suitable analyzer). Split into three components with their own score and gate: `rust` (`crates/`, `fuzz/`), `android` (`apps/android/`), `web` (`apps/web`, `apps/e2e`, `packages/`). Target ≥ 9.5 per component; the repo total is informational.

### 2. Tools und Versionen, je Sprache

Rust, TypeScript and Kotlin: ai-health v0.7.2 (commit `1c233dd5bed0fd26c6ab0c8b8eecd34c23f247b7`; the Kotlin adapter was contributed upstream in epatel/ai-health#5 and released in v0.6.0), hash-locked dependencies (`tools/code-health/aihealth.lock.txt`); clippy, ESLint and Android Lint stay linters only, detekt is not used. Svelte: ESLint + sonarjs as a report (open). Grammars: tree-sitter-language-pack 1.25.2, downloaded once at setup.

### 3. Abgebildete Smells

Complex Method, Cognitive Complexity, Large Method, Brain Method, Excess Function Arguments, Primitive Obsession, Deep Nesting, Bumpy Road, Complex Conditional, Code Duplication (across files), Large File, Low Cohesion; assertion smells of test code are not separate findings. Not mapped: Svelte template complexity, CodeScene's behavioural metrics (change coupling, knowledge distribution).

### 4. Schwellen, Gewichte und Score-Formel

Profile "strict" (see above) on ai-health's CodeScene-aligned defaults; weights and score curve are ai-health's (`aihealth/config.py`), with `decay = 8`, `symbol_cap = 4` and no density relief. Score is LoC-weighted per file and per component.

### 5. Bedienung

`just code-health [--component c] [--json] [--changed [base] | --staged]`. Text by default, JSON for agents. A full scan takes about 25 s, the delta a few seconds.

### 6. Gate

`just lint-code` (CI job `lint`): delta against the merge base per component, project score per path no lower than 0.01 below the merge base, suppression check; lefthook runs the staged delta. Suppressions only file-wide with a reason.

### 7. Ergebnis

Before: prototype rust 5.30, android 7.55, web 8.89, total 6.97; ai-health trial rust 6.52 (default curve) / 4.23 (strict), TS in `apps/` 8.57, `packages/` 9.82. Rust before 4.04, after 4.65 after the `world.rs` refactor: `guardedsleep-sim/src/world/` is 21 files that all score 10.0 except `synth.rs` (9.06, one cross-crate duplicate with `guardedsleep-core/tests/common/mod.rs` `colon_fp`). Web: `apps` 7.30, `packages` 9.67 (all files). After splitting test code into its own profiles (Primitive Obsession off): `crates` 4.90 + `crates` tests 4.12, `apps` 7.45, `apps/e2e` 8.01, `packages` 9.39. ai-health v0.7.1 with one profile per component and test overrides (2026-11-28): `crates` 4.74, `apps` 7.34, `packages` 9.67, `apps/android` 7.01. Remaining hotspots are listed by `just code-health` (`link.rs` is the worst file at 1.02).

### 8. Skills

Reviewed: see the design (§9) and the owner shortlist. Adopted: open (owner decision pending).

### 9. Erfahrungen

ai-health replaced the own structure pass before it was built; its young age and unneeded web/MCP dependencies are the price. Always pass `--config` (a missing profile falls back to defaults silently). Before v0.7.0 a suppression without `--` was ignored silently; v0.7.0 reports it. Earlier: rust-code-analysis is unmaintained (2023) and clippy's `excessive_nesting` counts `mod`/`impl` blocks; lizard counts Compose lambdas as nesting. Transferable: component split, suppression only with a reason, score comparison against the merge base. Project-specific: three ecosystems in one repo, safety-core traces as the refactoring safety net.
