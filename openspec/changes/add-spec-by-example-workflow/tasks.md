# Tasks

Branch `feat/spec-by-example-workflow` off `main`. This change follows its own method where it can.

- **Groups are vertical slices.** Each one starts with a red test that carries the marker of its scenario and ends green with a commit.
- **Skill scenarios** are proven by the skill's `evals/` pressure scenarios, which carry the markers. `spec-check` scans `.claude/skills/*/evals` for them.
- **Each task is a brief for the `implementer`.** The planner checks solid red before implementation starts.
- **Layer rule:** tooling, docs and test code only, no product code. Versions come from the registries (never invented), and every version-specific setting carries a doc-link comment (AGENTS.md §5.2).

## 1. Prerequisite

- [ ] 1.1 **Alignment-check skill.** Read `jabrena/plinth` `059-design-atdd` in full, then install it project-locally with `npx skills add jabrena/plinth --skill 059-design-atdd -a claude-code -y`. Add the Apache-2.0 annotation in `REUSE.toml`. Acceptance: `skills-lock.json` pins it; `reuse lint` passes.

## 2. Slice: markers and `just spec-check` (design §7)

- [x] 2.1 Red: write the Node tests (`node --test scripts/lib/spec-check.test.mjs`) against fixture trees. There is one test per scenario of "Scenario markers", "Spec check", "Marker hygiene" and "Skill evidence", each carrying its marker:
  - `marked-kotlin-test`, `title-with-punctuation`;
  - `scenario-without-a-test`, `legacy-change-is-not-enforced`, `duplicate-slug-added`;
  - `stale-marker`, `open-question-left`, `marker-of-a-removed-scenario`, `duplicate-slug-in-a-main-spec`;
  - `eval-without-a-recorded-pass`.

  Fixtures also cover a `MODIFIED` scenario overriding the main one, a `REMOVED` scenario's marker counting as stale, and the existing duplicate main-spec slug being reported but not failing. The tests fail because the script is missing.

- [x] 2.2 Green: implement `spec-check.mjs`:
  - scenario collection (main specs and active-change deltas) and slugging;
  - marker scan over the test paths listed in `openspec/config.yaml` (design §7), including `scripts/lib/*.test.mjs` and `.claude/skills/*/evals`;
  - enforcement only for `spec-by-example` changes and `x-spec-check: enforce`, report-only otherwise;
  - the four failure rules;
  - a coverage report of main specs.

  Then the `justfile` recipe `spec-check`, called from `lint-text`, the optional `"spec"` field in the `gs-scenario` schema (sim ignores it), and the `text-lint` row in `docs/ci-gates.md`. Acceptance: tests green; `just lint-text` green on `main` with all 18 active changes present (the 15 legacy ones report-only).

## 3. Slice: schema `spec-by-example` and the example map (design §3, §10)

- [x] 3.1 Red: a script test that runs `openspec status`/`instructions specs` on a fixture change using the new schema without `example-map.md`, and expects specs to be blocked (`spec: dev-toolchain/specs-without-an-example-map`). Plus a test that an existing `spec-driven` change still validates (`spec: dev-toolchain/existing-change-keeps-its-schema`). Plus a grep test that the schema and templates contain no project name, path or recipe (`spec: dev-toolchain/schema-copied-to-another-project`).
- [x] 3.2 Green:
  - `openspec schema fork spec-driven spec-by-example`, then add the `example-map` artifact and template, and give specs `requires: [example-map]`;
  - write the specs and tasks instructions per design §3/§5;
  - `openspec schema validate spec-by-example`;
  - in `openspec/config.yaml`: `schema: spec-by-example`, plus the `context` and `rules` per design §10.

  Acceptance: tests green; `openspec validate --all --strict` green.

## 4. Slice: skill `example-mapping` (design §4, §6)

- [ ] 4.1 Red: in `.claude/skills/example-mapping/evals/`, write 3 pressure scenarios. Each file records its runs (date, model, result) in the format `spec-check` reads:
  - a vague timing example (`spec: dev-toolchain/vague-example`);
  - an unconfirmed example pushed into the spec;
  - "requirement obvious, skip examples".

  Run each with a fresh subagent without the skill and record its rationalizations.

- [ ] 4.2 Green: write `SKILL.md` per `writing-for-agents`:
  - description with trigger branches;
  - steps with completion criteria;
  - red-flag list;
  - glossary handling;
  - spec self-review subagent;
  - nothing project-specific.

  Re-run the evals until compliant, then close loopholes. Acceptance: every eval shows compliance; the grep test of 3.1 also covers this skill.

## 5. Slice: skill `atdd` (design §5, §6, §9 close-out)

- [ ] 5.1 Red: in `.claude/skills/atdd/evals/`, write pressure scenarios, each recording its runs (date, model, result):
  - layer-only task grouping (`spec: dev-toolchain/layer-only-task-group`);
  - a web part deferred (`spec: dev-toolchain/web-part-of-a-scenario`);
  - a placeholder red (`spec: dev-toolchain/placeholder-failure`);
  - a P0 scenario with only a Compose test (`spec: dev-toolchain/p0-scenario-only-in-compose`);
  - a survivor declared equivalent without a reason.

  Record the baselines.

- [ ] 5.2 Green: write `SKILL.md`:
  - slice planning rules (tracer bullets, blocking edges, expand–contract exception);
  - the per-slice loop with the planner's solid-red check;
  - the close-out (`just mutants`, `just spec-check`, `059-design-atdd`);
  - red flags;
  - project specifics read from `config.yaml` only.

  Acceptance: evals compliant; grep test clean.

## 6. Slice: Kotlin acceptance DSL and glossary (design §8)

- [ ] 6.1 Red: rewrite one existing P0 test in the DSL, for example the parent sees "searching" and no alarm after a 25 s baby Wi-Fi drop. Pick an existing `link-supervision` scenario and add its marker. Add a DSL test for a new-action glossary check (`spec: dev-toolchain/new-dsl-action`) and one for an unsupported action failing with "unsupported action" (`spec: dev-toolchain/unsupported-action`).
- [ ] 6.2 Green:
  - `apps/android/test-fixtures/.../Acceptance.kt` (layer 2) over `TestPhones`, with the per-device network drop added to `FakeNet`;
  - `openspec/glossary.md` with the acceptance vocabulary of design §8;
  - a check (in `spec-check` or a JVM test) that every public DSL verb is a glossary term;
  - an unsupported action reports "unsupported", never pass.

  Acceptance: `just test-affected` green; `:platform` and `:app` JVM tests green.

## 7. Slice: `just mutants` for Rust (design §9)

- [x] 7.1 Red: script tests of the gate and report logic against recorded cargo-mutants output (`mutants.out/outcomes.json` fixtures). One has a surviving core mutant (`spec: dev-toolchain/surviving-mutant-in-the-core`), and one a diff without Rust (`spec: dev-toolchain/no-rust-change`). `just test` never runs cargo-mutants itself (design §9). Record one real run by hand as the fixture.
- [x] 7.2 Green:
  - cargo-mutants pinned in `mise.toml` and `mise.lock`;
  - recipe `just mutants [base]` via `scripts/lib/slot.sh medium`, with `--in-diff` against the merge base;
  - `tools/mutants/equivalent.toml` and its reason lint;
  - the gate for core and relay, a report elsewhere.

  Acceptance: tests green; `just mutants` on this branch exits 0.

## 8. Slice: Kotlin mutation report (design §9)

- [x] 8.1 Red: tests against a recorded PIT XML report: a survivor is listed and the exit code stays 0 (`spec: dev-toolchain/survivor-in-platform-code`). A missing or failing PIT run prints the SKIPPED line, and the Rust result decides the exit code (`spec: dev-toolchain/kotlin-mutation-tool-unavailable`). Neither test runs Gradle.
- [x] 8.2 Green: add `pl.droidsonroids.pitest` to the version catalog and apply it to `:platform` only, with the changed classes and JUnit-only tests. `just mutants` calls it and prints `SKIPPED: kotlin mutants needs <reason>` if the plugin cannot run. If it cannot run at all, record the reason and add a backlog `IDEA` instead. Acceptance: test green, or the SKIPPED path documented.

## 9. Docs

- [ ] 9.1 `docs/contributing/spec-by-example.md`: the flow, example map, markers, slices, solid red, 4 layers, mutation rules. `docs/contributing/testing.md`: the seams per layer. AGENTS.md:
  - §4 rows for `spec-check` and `mutants`;
  - §6 on the schema and skills;
  - §10 on the planner's red check and the skill evals.

  `docs/backlog.md` `IDEA`s:
  - shared gs-scenario runner, including aligning `gs-scenario` action names with the glossary (decision after the first DSL change, Q49);
  - device runner;
  - Stryker for web;
  - adversarial two-subagent spec review;
  - moving the method to its own repository;
  - backfilling markers outside the P0 audits.

  Acceptance: `just lint-text`.

## 10. Final checks

- [ ] 10.1 Run the cleanup pass with `refactor-scout` in diff mode.
- [ ] 10.2 Add `x-spec-check: enforce` to this change's `.openspec.yaml` (design §7, rollout) and update the `openspec/config.yaml` header comment, which still names `spec-driven`. Then `just lint` and `just test` green, `just spec-check` green including this change's 24 scenarios, a manual `just mutants` run, `openspec validate --all --strict`. Report any SKIPPED task.
- [ ] 10.3 Archive with `/openspec-archive-change`. Next: the spec audit (`complete-scenarios-<capability>`, P0 first).
