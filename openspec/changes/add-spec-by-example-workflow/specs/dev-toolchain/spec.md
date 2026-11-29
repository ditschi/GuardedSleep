## ADDED Requirements

### Requirement: Example map before specs

A new change SHALL use the `spec-by-example` workflow. Its delta specs SHALL depend on an `example-map.md` in the same change. The map lists, per rule, its examples with concrete values, its open questions and the agreed test seam. Changes created earlier keep their workflow.

#### Scenario: Specs without an example map

- **WHEN** an agent asks for the specs step of a new change whose `example-map.md` is missing
- **THEN** the specs step is reported as blocked by the example map

#### Scenario: Existing change keeps its schema

- **WHEN** a change created before this change is validated
- **THEN** it still validates against `spec-driven`, the schema named in its `.openspec.yaml`

### Requirement: Confirmed examples only

A scenario in a delta spec of a `spec-by-example` change SHALL come from an example the owner confirmed in its example map. It SHALL name concrete values (times, states, visible results), not vague amounts.

#### Scenario: Vague example

- **WHEN** an example map records "after a while the parent is warned"
- **THEN** the example-mapping session asks for the exact time and visible result before the example can become a scenario

### Requirement: Scenario markers

A test that proves a spec scenario SHALL carry the marker `spec: <capability>/<scenario-slug>`. In code it is a comment; in a `gs-scenario` file it is a field. The slug is the scenario title in lowercase, with every run of characters other than `a`–`z` and `0`–`9` replaced by one `-` and no `-` at either end.

#### Scenario: Marked Kotlin test

- **WHEN** a JVM test proves the scenario "Wi-Fi drop shorter than the alarm time" of `link-supervision`
- **THEN** it carries `spec: link-supervision/wi-fi-drop-shorter-than-the-alarm-time`

#### Scenario: Title with punctuation

- **WHEN** a scenario is titled "Escalation off (failure)"
- **THEN** its slug is `escalation-off-failure`

### Requirement: Spec check

`just spec-check` SHALL run inside `just lint-text`. For an enforced change (workflow `spec-by-example`, or `x-spec-check: enforce` in its `.openspec.yaml`), it SHALL fail when an added or modified scenario has no marked test, or when the change adds a slug that already exists in that capability. Other changes and main specs are reported only.

#### Scenario: Scenario without a test

- **WHEN** an enforced change adds a scenario and no test carries its marker
- **THEN** `just spec-check` fails and names the change, capability and scenario

#### Scenario: Legacy change is not enforced

- **WHEN** a `spec-driven` change without `x-spec-check: enforce` has scenarios without markers
- **THEN** `just spec-check` counts them in its report and exits 0

#### Scenario: Duplicate slug added

- **WHEN** an enforced change adds a scenario whose slug already exists in the same capability
- **THEN** `just spec-check` fails and names both scenarios

### Requirement: Marker hygiene

`just spec-check` SHALL fail when a marker names a scenario that is neither in a main spec nor added or modified by an active change, or that an active change removes. It SHALL fail when the example map of an active change has an open question. A slug shared by two scenarios of one main spec is reported, not failed.

#### Scenario: Stale marker

- **WHEN** a scenario is renamed and a test still carries the old slug
- **THEN** `just spec-check` fails and names the file and the unknown marker

#### Scenario: Open question left

- **WHEN** the example map of an active change still lists an open question
- **THEN** `just spec-check` fails and names the question

#### Scenario: Marker of a removed scenario

- **WHEN** an active change removes a requirement and a test still carries the marker of one of its scenarios
- **THEN** `just spec-check` fails and names the file and the marker

#### Scenario: Duplicate slug in a main spec

- **WHEN** two scenarios of one main spec share a slug
- **THEN** `just spec-check` lists both in its report and exits 0

### Requirement: Skill evidence

A scenario about agent behaviour under a skill SHALL be proven by a pressure-scenario eval stored with that skill, carrying the scenario's marker and one line per run, `result: <pass|fail> | <date> | <model>`. `just spec-check` SHALL count an eval marker only when the last such line is a pass. Evals are run by hand, not in CI.

#### Scenario: Eval without a recorded pass

- **WHEN** an eval file carries a marker but its recorded result is missing or a fail
- **THEN** `just spec-check` treats the scenario as untested

### Requirement: Vertical slices

The tasks of a `spec-by-example` change SHALL be grouped in vertical slices. Each slice covers one or a few scenarios and starts with their red acceptance test. It changes every layer the behaviour needs and ends with that test green and a commit. Only a mechanical refactor across the codebase MAY run as expand, migrate, contract instead.

#### Scenario: Layer-only task group

- **WHEN** a drafted task group implements only the core part of several scenarios
- **THEN** the atdd skill rejects the plan and regroups it into slices that each reach the user-visible result

#### Scenario: Web part of a scenario

- **WHEN** a scenario also changes the web client
- **THEN** the web part is its own slice right after, in the same change

### Requirement: Solid red

A red acceptance test SHALL call the real interface and fail only because the behaviour is missing. A placeholder failure or a skipped or ignored test does not count as red. The planner SHALL see the failure output before the implementation of the slice starts.

#### Scenario: Placeholder failure

- **WHEN** a red test fails through an explicit `fail()`, a `todo!()` in the test or an `@Ignore`
- **THEN** the planner rejects it as red and asks for a test that calls the real interface

### Requirement: Acceptance tests at agreed seams

Each scenario SHALL have at least one acceptance test at the seam agreed in the example map. Core logic is tested in Rust or the host simulation. Platform behaviour is tested in the Kotlin acceptance DSL over the two-device harness. Behaviour that needs a real device, such as Doze or locked-screen alarms, is tested in the emulator gate. Scenarios of `pairing`, `link-supervision`, `parent-alerts` and `audio-monitoring` are P0.

#### Scenario: P0 scenario only in Compose

- **WHEN** a P0 scenario's only test is a Compose UI test
- **THEN** the atdd skill asks for an acceptance test at the core, simulation or DSL seam as well

### Requirement: Shared acceptance vocabulary

The acceptance actions and observations SHALL be defined once, in `openspec/glossary.md`, named after the acceptance subset of `gs-scenario`. The Kotlin acceptance DSL SHALL use only these terms. A Kotlin acceptance test that uses an action its driver does not support SHALL fail as unsupported and never pass.

#### Scenario: New DSL action

- **WHEN** the Kotlin DSL has a public action, such as a per-device network drop, that `openspec/glossary.md` does not define
- **THEN** the vocabulary check fails and names the action

#### Scenario: Unsupported action

- **WHEN** an acceptance test uses an action the driver does not support
- **THEN** the test fails with "unsupported action" and the action's name

### Requirement: Rust mutation testing

`just mutants [base]` SHALL mutation-test the Rust code changed since the merge base with `base` (default `origin/main`). A mutant that survives in changed code of `guardedsleep-core` or `guardedsleep-relay` SHALL either be killed by a new test or listed as equivalent, with a reason, in one committed file. Elsewhere survivors are reported.

#### Scenario: Surviving mutant in the core

- **WHEN** a mutant of changed core code, such as `>` to `>=` in a timeout comparison, survives
- **THEN** `just mutants` fails and names the mutant, file and line until a test kills it or it is listed as equivalent with a reason

#### Scenario: No Rust change

- **WHEN** the diff touches no Rust file
- **THEN** `just mutants` reports that there is nothing to mutate for Rust and exits 0

### Requirement: Kotlin mutation report

`just mutants` SHALL also mutation-test the changed classes of the Android `platform` module with its fast JVM unit tests and report survivors without failing. If this cannot run with the pinned Android build, it SHALL print `SKIPPED: kotlin mutants needs <reason>`.

#### Scenario: Survivor in platform code

- **WHEN** a mutant survives in a changed `platform` class
- **THEN** `just mutants` lists it in the report and still exits 0

#### Scenario: Kotlin mutation tool unavailable

- **WHEN** the Kotlin mutation step cannot run with the pinned Android build
- **THEN** `just mutants` prints `SKIPPED: kotlin mutants needs <reason>` and the Rust result decides the exit code

### Requirement: Project-agnostic workflow

The `spec-by-example` schema, its templates and the `example-mapping` and `atdd` skills SHALL contain no project-specific names, paths or commands. They SHALL read project specifics from the `context` and `rules` of `openspec/config.yaml`.

#### Scenario: Schema copied to another project

- **WHEN** the schema and both skills are copied into another OpenSpec project with its own `config.yaml`
- **THEN** they mention no GuardedSleep path, capability or `just` recipe
