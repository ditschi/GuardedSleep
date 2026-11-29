# Proposal

## Why

Test quality is the main bottleneck of agent-written work here. In the 30 days before 2026-11-29, 166 commits included about 23 test and CI repairs (`test(gate)`, `fix(ci)`, `test(e2e)`, `test(android)`). The specs hold 283 scenarios, but nothing ties a scenario to a test, and nothing shows that the tests catch defects. Agents also tend to build layer by layer, so a core change can turn out not to fit the UI.

The owner decided on 2026-11-29, in a grill session (Q1–Q48), to extend the OpenSpec workflow with standard practices instead of adopting BMAD. These are **Specification by Example** (Adzic), **Example Mapping** (Wynne) for eliciting scenarios, **ATDD** with vertical **tracer-bullet** slices for implementation, Farley's **4-layer acceptance tests**, and **mutation testing** to check the tests. Every scenario of a new change then has a real test before it is archived, and the audit changes that follow extend this to the existing specs, P0 first.

This changes the development process (a core concept of how work is planned and accepted), so the Critical Reviewer role applies (AGENTS.md §6). It changes no product behaviour, architecture, scope or security model. Tier T0.

## What Changes

1. **Schema `spec-by-example`** in `openspec/schemas/spec-by-example/`, forked from `spec-driven`, becomes the project default for new changes.
   - It adds the artifact **`example-map.md`** between proposal and specs: rules, examples with concrete values, open questions, and the agreed seam per rule.
   - Specs require it, open questions block, and only confirmed examples become `#### Scenario` blocks.
   - The schema and its templates are project-agnostic. Project specifics (P0 capabilities, test layers and drivers, commands, mutation tools) live only in `openspec/config.yaml`.
2. **Skill `example-mapping`**: a grill session in Example Mapping form that writes `example-map.md` and sharpens terms in the glossary. It builds on the installed `grilling` skill.
3. **Skill `atdd`**: plans vertical slices and drives them.
   - Each slice runs: red acceptance test (a solid red, no placeholder failures), then all layers needed, then green, then commit. The planner checks red, the `implementer` builds.
   - Expand–contract is the only exception to vertical slicing.
   - It ends with mutation testing and an alignment check (`jabrena/plinth` `059-design-atdd`, pinned).
   - Both own skills are written to `writing-for-agents` and tested with pressure scenarios.
4. **Scenario markers and `just spec-check`**: tests name their scenario with `spec: <capability>/<scenario-slug>`. `just spec-check` (in `just lint-text`) fails when a delta scenario of an active change has no marked test, when a marker names a scenario that does not exist, or when an example map still has open questions.
5. **Kotlin acceptance DSL** over the existing two-device harness `TestPhones` (layer 2 of 4). It uses the shared acceptance vocabulary of `gs-scenario`, kept in one glossary (`openspec/glossary.md`).
6. **Mutation testing, local only** (`just mutants [base]`):
   - Rust runs `cargo-mutants` on the diff. No surviving mutant is allowed in changed `guardedsleep-core` or `guardedsleep-relay` code unless it is listed as equivalent with a reason.
   - Kotlin runs PIT on the `platform` module, plain JUnit tests only, as a report.
7. **Docs:** AGENTS.md §4/§6/§10, `docs/contributing/spec-by-example.md`, the `text-lint` row in `docs/ci-gates.md`, and backlog items.

Out of scope:

- **BMAD, and installing `openspec-plus`:** they are used as sources of ideas only.
- **Later decisions:** a shared `gs-scenario` runner for the sim and `TestPhones` (decided after the first change that uses the DSL), a device runner, Stryker for web logic, and adversarial two-subagent spec review. All are backlog `IDEA`s.
- **Mutation testing in CI** and Kotlin mutation gating.
- **Moving the method to its own repository** (`IDEA` after 2–3 changes).
- **The audit of existing specs:** it follows as `complete-scenarios-<capability>` changes, P0 first, and backfills markers there.

Persona impact (`docs/concept/personas.md`): no end-user persona directly. Parents benefit through tested safety behaviour: the P0 capabilities are pairing, link supervision, parent alerts and audio monitoring. The owner trades some planning time per change (one Example Mapping round) for fewer late gate repairs.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dev-toolchain`: example map before specs, scenario markers and the spec check, vertical slices, acceptance tests at agreed seams, and mutation testing.

## Impact

- **New:**
  - `openspec/schemas/spec-by-example/` (`schema.yaml`, templates)
  - `openspec/glossary.md`
  - `.claude/skills/example-mapping/`, `.claude/skills/atdd/` (each with `evals/` pressure scenarios)
  - `scripts/lib/spec-check.mjs`
  - `tools/mutants/` (equivalent-mutant list, PIT settings)
  - the acceptance DSL in `apps/android/test-fixtures`
  - `docs/contributing/spec-by-example.md`
- **Changed:**
  - `openspec/config.yaml` (`schema`, `context`, `rules`)
  - `justfile` (`spec-check` in `lint-text`, `mutants`)
  - `mise.toml` + `mise.lock` (cargo-mutants)
  - the Gradle version catalog (`pl.droidsonroids.pitest`)
  - `skills-lock.json` + `REUSE.toml` (`059-design-atdd`)
  - `AGENTS.md`, `docs/ci-gates.md`, `docs/backlog.md`, `docs/contributing/testing.md`
- **Supply chain:**
  - cargo-mutants (MIT, a host tool, not in any crate graph)
  - the PIT Gradle plugin (Apache-2.0, test scope)
  - one prompt-only skill (Apache-2.0)
- **Maintenance:** about 1.5 h/month (design §11), within the 12 h ceiling. No new CI job: `spec-check` runs inside `text-lint`, and mutation runs are local.
- **Rollout:** only changes on the new schema, plus this change through `x-spec-check: enforce`, are enforced. The 437 delta scenarios of the 15 existing `spec-driven` changes are reported, so `main` stays green.
- **Existing changes** keep `schema: spec-driven` in their `.openspec.yaml`. Only new changes use the new schema.
