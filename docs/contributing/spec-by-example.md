# Spec by example: from examples to tested specs

New OpenSpec changes use the schema `spec-by-example` (`openspec/schemas/spec-by-example`; behaviour in [`dev-toolchain`](../../openspec/specs/dev-toolchain/spec.md), decisions in the [archived change](../../openspec/changes/archive/2026-11-29-add-spec-by-example-workflow/design.md)). The method is standard: **Specification by Example** (Adzic) with **Example Mapping** (Wynne) to find the scenarios, **ATDD** in vertical **tracer-bullet** slices to build them, Farley's **4-layer acceptance tests**, and **mutation testing** to check the tests. Every scenario of such a change has a real test before the change is archived.

## The flow

1. **Proposal** as before.
2. **Example map** (`example-map.md`, skill `example-mapping`). One section per rule with four cards: the rule, examples with exact values (`- proposed:` until the owner agrees, then `- confirmed:`), questions (`- [ ]` open, `- [x]` answered) and the seam the acceptance test runs at. The specs artifact stays blocked until the map exists, and `just spec-check` fails while a question is open. "Looks good" or "pick something sensible" confirm nothing.
3. **Specs:** one `#### Scenario` per confirmed example, with its exact values.
4. **Design** as before.
5. **Tasks** (skill `atdd`): vertical slices. Each slice covers one or a few scenarios, starts with its own red acceptance test, changes every layer it needs, and ends green with a commit. The next slice's test is written only after the previous slice is green. A web part of a scenario is its own slice right after, in the same change. A wide mechanical refactor runs as expand → migrate → contract.
6. **Apply:** per slice, the implementer writes the red test, the planner reads the failure output (solid red: the real interface, failing on the missing behaviour; `fail()`, `todo!()`, skipped tests and throwing stubs are placeholders), then the implementer makes it green. A **guard test**, one that backfills a scenario for behaviour already built, needs no red check: it is committed when it passes, and only a failing guard test goes through red → green. Nobody waits on a check that only confirms green (owner, 2026-12-06).
7. **Close:** `just mutants`, `just spec-check`, the `059-design-atdd` alignment review, `just lint`, `just test`.

## Markers and `just spec-check`

A test that proves a scenario carries `spec: <capability>/<scenario-slug>`: a comment in code, a `"spec"` field in a `gs-scenario` file. The slug is the scenario title in lowercase, every run of other characters than `a`–`z` and `0`–`9` replaced by one `-` ("Escalation off (failure)" → `escalation-off-failure`). The scan paths are listed in `openspec/config.yaml` (`test paths:`).

`just spec-check` (in `just lint-text`) enforces markers (once a task outside section 0 of `tasks.md` is checked; before that the scenarios are only counted). A slice names the scenarios it delivers with `Scenarios: \`<capability>/<slug>\`, …` on its task line, on a continuation line, or under its heading before the first task (the slice counts when all its tasks are ticked): then only the scenarios of ticked tasks need a marker until every task is ticked, when all do (`just spec-check --all`demands all of them, for an archive). A named slug that no delta spec defines fails. Tasks that name no scenarios keep the plain rule for changes on the new schema and for changes with`x-spec-check: enforce`in their`.openspec.yaml`; older changes and the main specs are only counted until the audit changes (`complete-scenarios-<capability>`) backfill them. A marker that names no scenario fails everywhere; a marker of a scenario an active change removes fails only once every task of that change outside section 0 is ticked (or with `--all`), before that it is one report line per change, so a change can propose its removals in its own PR, and so does an open question in an active change's example map.

## Seams: where an acceptance test lives

| Behaviour                                         | Seam (layer 3 driver)                                         |
| ------------------------------------------------- | ------------------------------------------------------------- |
| Core decisions: pairing, link, escalation, noise  | Rust unit tests, the host simulation (`gs-scenario`)          |
| Platform behaviour: what the contract models show | the Kotlin acceptance DSL over `TestPhones` (`Acceptance.kt`) |
| Needs a real device: Doze, locked-screen alarms   | the emulator gate                                             |
| Web client                                        | Vitest, Playwright                                            |

**Efficient testing.** Logic seams keep one red test per vertical slice; nothing changes there, and a red step at the simulation seam runs one scenario with `gs-sim run <id> --seed N` ([`crates/guardedsleep-sim/README.md`](../../crates/guardedsleep-sim/README.md)). At the device seam a red test per slice is too slow (the emulator gate runs for an hour): write the batch of device scenarios first, run them as a smoke (`KEEP_ENV=1`, `GS_GATE_TURN_LIFETIME=0`, short `MULTI_*` windows, `GATE_MULTI_STEPS` to re-run the red steps), fix everything in one pass, then confirm once with the full windows. See [Fast gate iteration](development.md#fast-gate-iteration).

Scenarios of the P0 capabilities `pairing`, `link-supervision`, `parent-alerts` and `audio-monitoring` need a test at the core, simulation or DSL seam; a Compose test with a faked model is extra evidence only.

The Kotlin DSL speaks the vocabulary of [`openspec/glossary.md`](../../openspec/glossary.md), whose rows live per capability in `openspec/glossary/<capability>.md` next to one `Acceptance<Capability>.kt` of verbs; a public DSL action without a glossary entry fails a test, and an action the JVM driver does not support fails as "unsupported action", never passes.

## Mutation testing (`just mutants [base]`)

Run it locally once, at the end of a change, in the background, and close the gaps in one pass; not per slice (a run takes about an hour). It is not part of `just test` or CI.

The unmutated baseline runs without a time limit (only `GS_RUN_TIMEOUT` bounds the recipe), so a slow but passing baseline never aborts the run; each mutant then gets max(120 s, 3 × the baseline test time) before it counts as a timeout.

- **Rust:** cargo-mutants on the functions changed since the merge base. A survivor in changed `guardedsleep-core` or `guardedsleep-relay` code fails the gate until a test kills it (boundary values first) or it is listed in `tools/mutants/equivalent.toml` with a proof that no input tells it apart, at least 10 characters. "Surely equivalent" is not a proof. Survivors elsewhere are reported.
- **Kotlin:** PIT on the changed classes of `:platform` with the plain JUnit tests, report only; `SKIPPED: kotlin mutants needs <reason>` when it cannot run.

## The skills are tested too

`example-mapping` and `atdd` each keep pressure scenarios in `evals/`. When a skill is created or changed, run every eval with a fresh subagent: once without the skill (baseline, noted in the file) and once with it, and append `result: <pass|fail> | <date> | <model>`. A skill change is done when every eval passes. Only the last `result:` line counts for `just spec-check`.
