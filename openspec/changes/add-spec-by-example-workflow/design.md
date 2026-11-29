# Design

Layer: build tooling and process only (`openspec/`, `.claude/skills/`, `scripts/`, `tools/`, `justfile`, docs), plus test code (`apps/android/test-fixtures`, markers in existing test files). No product code. Privacy guardrails: unaffected. cargo-mutants and PIT run locally, send no telemetry and never touch pairing material. The log-canary tests keep running unchanged.

Decision record: owner grill session of 2026-11-29 (Q1–Q48). The numbers below refer to it.

## 1. Process frame: extend OpenSpec, no BMAD (Q2', Q3', Q7)

Options:

- **A. Adopt BMAD (core v7 + Test Architecture module).** Pros: big community, personas, test architecture. Cons: replaces living specs with planning documents (PRD, tickets) and has no merge-back of built behaviour. About 650 files plus `_bmad/` and uv. Daily module releases. Its test module targets Playwright and is incomplete for Rust, and it has no mutation testing. The 12 specs, 50 archived changes and 68 referencing files have no lossless migration.
- **B. Install `sudokar/openspec-plus`.** Pros: the closest fit (vertical slices, a scenario-to-test rule, strict TDD). Cons: replaces every OpenSpec phase, activates itself as mandatory, has its own config and installs by prompt rather than a lock file. OpenSpec 2.x support is unproven, and it has no Example Mapping, mutation testing or Rust/Kotlin knowledge.
- **C. Own thin layer on OpenSpec: a custom schema and two skills, with ideas taken from A and B.** Pros: OpenSpec stays the single source of truth, the footprint is small, and the layer fills only the real gaps. Cons: we maintain the skills ourselves.

**Recommendation and decision: C.** External skills are installed only when they fit tightly, are pinned and are reviewed in a monthly batch (`grilling`, `writing-for-agents`, `059-design-atdd`).

## 2. Names: standard terms (Q45)

Specification by Example (schema `spec-by-example`), Example Mapping (artifact `example-map.md`, skill `example-mapping`), ATDD (skill `atdd`), tracer bullets, 4-layer acceptance tests. The model and contributors already know these terms (leading words in the sense of `writing-for-agents`). Own names are used only for glue (`just spec-check`, `just mutants`).

## 3. Schema `spec-by-example` (Q17, Q33', Q38)

- Created with `openspec schema fork spec-driven spec-by-example` in `openspec/schemas/spec-by-example/`.
- Artifacts: `proposal → example-map → specs → design → tasks`. The schema gives `specs` the setting `requires: [example-map]`, and `apply` still tracks `tasks.md`.
- `example-map.md` template, one section per rule (Wynne's cards):
  - **Rule:** one short SHALL-ready statement.
  - **Examples:** concrete values, at least one failure case for safety rules, each marked `confirmed` by the owner.
  - **Questions:** an open item blocks; the answered form is recorded.
  - **Seam:** the agreed test seam and what it does not catch (Q42).
- The specs instruction: write scenarios only from confirmed examples, with concrete values (Q19).
- The tasks instruction: vertical slices only (§5).
- Generic: the schema and templates carry no project names. `openspec/config.yaml` `context` and `rules` supply the P0 capabilities, layers, drivers, commands and tools (Q38). OpenSpec injects `context` into every artifact and `rules.<artifact>` into the matching one.
- `schema` commands are still marked experimental in OpenSpec. If an update breaks the schema, the fallback is `rules.specs` and `rules.tasks` text in `config.yaml` with the same content, as advice only, until fixed.
- Existing changes keep `schema: spec-driven` in their `.openspec.yaml`, so nothing in flight is re-planned.

Discarded alternative: **rules only, no schema.** It is cheaper, but OpenSpec documents rules as advice, so the example step could be skipped silently.

## 4. Skill `example-mapping` (Q17, Q18, Q44, Q46)

A model-invoked skill (it must fire when specs are drafted), written to `writing-for-agents`.

1. Read the proposal, the affected specs, `openspec/glossary.md` and the code paths named in the proposal (facts are the agent's job).
2. Run `grilling` rounds in Example Mapping form: per rule, propose examples with concrete values, including edge and failure cases, plus the seam. One rule per round keeps rounds small (an idea from `openspec-plus`: questions one at a time, not as a table to fill in).
3. Challenge vague terms against the glossary and fix the glossary inline (`domain-modeling` style).
4. Write `example-map.md`. Done when every rule has confirmed examples and a seam, and no question is open.
5. A fresh-context subagent reviews the drafted specs against the map, so that every scenario maps to a confirmed example and nothing was invented.

The skill includes a red-flag list of rationalizations (from `openspec-plus`), for example "the requirement is obvious, no example needed" or "I'll pick a reasonable timeout".

## 5. Skill `atdd`: vertical slices (Q8', Q27, Q28, Q36, Q43, Q47)

A model-invoked skill used by the tasks artifact and during apply.

- **Plan:** group the scenarios into tracer-bullet slices.
  - Each slice reaches the user-visible result through every layer, is verifiable on its own and fits one fresh context window.
  - A web part becomes its own next slice.
  - Blocking edges are explicit.
  - Expand–contract applies only to a wide mechanical refactor.
- **Per slice:**
  1. The `implementer` writes the red acceptance test.
  2. The planner checks solid red: the real interface is called, and the failure output shows the missing behaviour, not a placeholder or a compile error.
  3. The `implementer` makes it green through all layers, adds unit tests where they give faster feedback, and commits.
- **Close:** `just mutants`, `just spec-check`, then `059-design-atdd` for goal, scenario and task alignment.
- Red-flag list, for example "all tests first, then implement", "test passed first run, must be right", "this mutant is surely equivalent".

Discarded alternatives:

- **One skill for both phases.** The grill is interactive work with the owner, the slices are mostly agent work. Splitting by sequence keeps each document focused (`writing-for-agents`, "When to split").
- **All red tests up front (the original Q8).** That is horizontal slicing: it tests imagined behaviour (Matt Pocock `tdd`). Replaced by Q8'.

## 6. Skills are tested (Q41)

Each own skill gets 2–3 pressure scenarios in `evals/` next to it:

- the agent wants to write all tests first;
- the agent declares a survivor equivalent without a reason;
- the agent turns an unconfirmed example into a scenario.

Method (obra `writing-skills`, `skill-creator` evals): run a subagent without the skill and record its rationalizations (red). Write the skill until a subagent with it complies (green), then close loopholes. This runs once when a skill is created and after big edits, not in CI.

## 7. Markers and `just spec-check` (Q9, Q21, Q34)

- **Marker:** `spec: <capability>/<scenario-slug>`. It is a comment in Rust, Kotlin and TypeScript and a `"spec"` field in `gs-scenario` JSON (a new optional field; the sim ignores it).
- **Slug:** the scenario title in lowercase, with every run of characters other than `a`–`z` and `0`–`9` replaced by one `-`, trimmed at both ends. Real titles contain `(failure)`, commas, backticks and URLs, so the rule must be exact: "Escalation off (failure)" becomes `escalation-off-failure`.
- **Scan paths** come from one list in `openspec/config.yaml` (`context`, "test paths"), so the script and skills stay generic. For this repo the list is `crates/**/tests`, `crates/**/src` test modules, `crates/guardedsleep-sim/scenarios`, `apps/android/**/src/test`, `apps/web/src/**/*.test.ts`, `apps/e2e/tests`, `apps/android/maestro`, `scripts/lib/*.test.mjs` and `.claude/skills/*/evals`.
- **`scripts/lib/spec-check.mjs`** (Node, already in the toolchain; no new dependency):
  1. Collect the scenarios of `openspec/specs/**` and of every active change's delta specs. A scenario under `MODIFIED` overrides the main-spec scenario of the same requirement.
  2. Collect the markers from the scan paths. An eval marker counts only if the last `result: <pass|fail> | <date> | <model>` line of its file is a pass.
  3. **Enforced changes** have `schema: spec-by-example` in their `.openspec.yaml`, or `x-spec-check: enforce` (OpenSpec 2 ignores `x-` keys without a warning). Only these fail:
     - an `ADDED` or `MODIFIED` scenario without a marker;
     - a slug added by the change that already exists in the same capability.
  4. **Everywhere:**
     - fail on a marker whose scenario is not in a main spec or an `ADDED`/`MODIFIED` delta, or that an active change `REMOVED`;
     - fail on an open question (`- [ ]` in the Questions section) in the `example-map.md` of an active change;
     - report a slug shared by two scenarios of one main spec, for example the two "Parent process restarts while the baby is verified" in `link-supervision`. It is fixed in the audit changes, not here.
  5. **Report only:** the scenarios of `spec-driven` changes (437 delta scenarios in 15 changes on 2026-11-29) and of main specs without markers, until the audit changes backfill them (Q31, Q32).
- **Rollout:** this change is `spec-driven` because the new schema does not exist until it lands. It sets `x-spec-check: enforce` in its last task, once every slice has its marked tests, so that its own 24 scenarios are enforced before it is archived. Setting it earlier would turn the branch red from slice 2 on. Existing changes stay report-only, so `just lint-text` stays green on `main` the day it lands.
- It runs in `just lint-text`, so the `text-lint` job covers it. Its `docs/ci-gates.md` row names the check with a runbook ("a marker is missing: add the test or the marker; stale: rename the marker"), and a catch is recorded as the row's last-catch date. No new job is added.
- **Evidence:** CI checks markers and `just test` runs every marked test except the evals. The evals in `.claude/skills/*/evals` are LLM pressure scenarios. Results vary from run to run, so they are run by hand when a skill is created or changed. Their recorded result is review evidence, not a CI test (spec "Skill evidence").

Discarded alternatives:

- **A Claude Code hook before archive:** tool-specific, and humans bypass it.
- **An OpenSpec archive hook:** none exists (checked against the 2.x docs).

## 8. 4-layer acceptance tests (Q29, Q30, Q37)

| Layer        | Rust                    | Kotlin                                  |
| ------------ | ----------------------- | --------------------------------------- |
| 1 Test cases | `gs-scenario` JSON      | JUnit tests written in the DSL          |
| 2 DSL        | the scenario vocabulary | new: `Acceptance.kt` in `test-fixtures` |
| 3 Driver     | the sim world           | `TestPhones` (exists)                   |
| 4 System     | core                    | core, bindings, platform, contract      |

- The Kotlin DSL wraps `TestPhones` with domain verbs and observations such as `baby.losesNetwork(25.seconds)`, `parent.acknowledgesAlarm()` and `parent.sees(LinkPhase.Searching)`.
- Driver gaps are added in the slice that first needs them, for example a per-device network drop or a process kill.
- The vocabulary is the acceptance subset that the 2026-11-29 feasibility analysis found observable by sim, `TestPhones` and gate alike:
  - actions: start/stop, acknowledge, listen, talk, noise levels, network down/up per device, kill/restart;
  - observations: link phase and level, link-lost alarm, link restored, noise alert, pairing verified, failure or security warning, talk state, peer stopped.
- These terms live in `openspec/glossary.md`. In this change only the Kotlin DSL is bound to them (Q49, from the 059 alignment review). Aligning `gs-scenario` action names with the glossary, and unsupported-action handling in the sim, come with the shared-runner decision.
- A shared runner that executes `gs-scenario` files on `TestPhones` (size M) is decided after the first change that uses the DSL. A device runner (size M–L) stays an `IDEA`.
- Attacks, forged messages, clock jumps and relay internals stay sim-only by nature.

## 9. Mutation testing (Q6, Q10, Q11', Q12, Q26)

**Rust.**

- cargo-mutants is pinned in `mise.toml` (a version from the registry, with a doc-link comment).
- `just mutants [base]` runs `cargo mutants --in-diff <(git diff <merge-base>)` per affected package, through `scripts/lib/slot.sh medium`. The recipe needs a bash shebang for the process substitution.
- Gate: zero survivors in changed `guardedsleep-core` and `guardedsleep-relay` code. Equivalent mutants go in `tools/mutants/equivalent.toml`, one entry each: file, function, mutation, reason of at least 10 characters. They are applied as cargo-mutants `exclude_re`, and a lint checks the reasons. Risk: a regex built from file, function and mutation can match more than one mutant. The lint therefore counts the matches in the last run and fails when an entry hides more than one.
- No `mutants` crate attribute in the core, so the dependency-count guard is unaffected.
- Other crates: survivors are reported only.

**Kotlin.**

- `pl.droidsonroids.pitest` on `:platform`, with `targetClasses` limited to the changed classes and the Robolectric tests excluded. JUnit 4 runs natively.
- Conservative default mutators, report only.
- If the plugin cannot run with AGP 9.5 / Gradle 9.8 / Kotlin 2.4, the step prints `SKIPPED: kotlin mutants needs <reason>`, and Kotlin mutation becomes an `IDEA`.
- No Arcmutate (commercial).

**Tests of the tooling** use recorded outputs (`mutants.out/outcomes.json`, the PIT XML report) as fixtures, so `just test` never runs cargo-mutants or PIT. Real runs stay manual.

**Not in CI** (budget, Q12). A later job would need its own `docs/ci-gates.md` row.

The ideas (an equivalent-mutant catalogue with a verification procedure, survivor severity) are taken from trailofbits `mutation-testing` as inspiration only, since it is CC-BY-SA, so its text is not copied.

## 10. Project config (Q38)

`openspec/config.yaml` gets:

- `schema: spec-by-example`;
- `context` additions: P0 capabilities, seams per layer, drivers, commands;
- `rules.example-map`, `rules.specs` (scenarios only from confirmed examples) and `rules.tasks` (vertical slices, red per slice, end with `just spec-check`, `just mutants`, `just lint`, `just test`).

## 11. Risks and budget

- **Maintenance estimate:** about 1.5 h/month, within the 12 h ceiling. It covers rerunning the skill evals after skill edits (about 0.5 h), following OpenSpec schema API changes on updates (about 0.5 h), and cargo-mutants and PIT updates through Renovate plus the equivalent list (about 0.5 h). Setup is a one-off.

- **Planning time per change grows** by one Example Mapping session. Mitigation: one rule per round, and the agent proposes the examples.
- **Experimental OpenSpec schema API.** Mitigation: the `rules` fallback (§3) and a pinned OpenSpec.
- **Marker drift on renames.** `spec-check` catches stale markers.
- **Mutation runtime.** Diff-only, local, slot-bound.
- **Kotlin junk mutants.** Report only.

## 12. Discarded alternatives (summary)

- BMAD (§1 A)
- installing openspec-plus (§1 B)
- rules without a schema (§3)
- one combined skill, and all tests up front (§5)
- a hook-based archive gate (§7)
- a shared runner or device runner now (§8)
- an own mutation tool, as swingerman `atdd-mutate` suggests (Q6: wrap an external tool instead)
- Arcmutate (§9)
- mutation testing in CI now (§9)
- the name `example-driven` (§2: an invented term)
