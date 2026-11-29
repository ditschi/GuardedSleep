## ADDED Requirements

### Requirement: Example map before specs

A new change SHALL use the `spec-by-example` schema. Its delta specs SHALL depend on an `example-map.md` in the same change. The map lists, per rule, its examples with concrete values, its open questions and the agreed test seam.

#### Scenario: Specs without an example map

- **WHEN** an agent asks OpenSpec for the specs instructions of a new change whose `example-map.md` is missing
- **THEN** OpenSpec reports the specs artifact as blocked by the example map

#### Scenario: Existing change keeps its schema

- **WHEN** a change created before this change is validated
- **THEN** it still validates against `spec-driven`, the schema named in its `.openspec.yaml`

### Requirement: Confirmed examples only

A scenario in a delta spec of a `spec-by-example` change SHALL come from an example that the owner confirmed in its example map. It SHALL name concrete values (times, states, visible results), not vague amounts.

#### Scenario: Vague example

- **WHEN** an example map records "after a while the parent is warned"
- **THEN** the example-mapping session asks for the exact time and visible result before the example can become a scenario

### Requirement: Scenario markers

A test that proves a spec scenario SHALL carry the marker `spec: <capability>/<scenario-slug>`. In Rust, Kotlin and TypeScript the marker is a comment; in a `gs-scenario` file it is a field. The slug is the scenario title in kebab-case.

#### Scenario: Marked Kotlin test

- **WHEN** a JVM test proves the scenario "Wi-Fi drop shorter than the alarm time" of `link-supervision`
- **THEN** it carries `spec: link-supervision/wi-fi-drop-shorter-than-the-alarm-time`

### Requirement: Spec check

`just spec-check` SHALL run inside `just lint-text`. It SHALL fail when a delta scenario of an active change has no marked test. It SHALL also fail when a marker names a scenario that exists in no spec or active change, when two scenarios of one capability share a slug, or when an example map has an open question.

#### Scenario: Scenario without a test

- **WHEN** an active change adds a scenario and no test carries its marker
- **THEN** `just spec-check` fails and names the change, capability and scenario

#### Scenario: Stale marker

- **WHEN** a scenario is renamed and a test still carries the old slug
- **THEN** `just spec-check` fails and names the file and the unknown marker

#### Scenario: Open question left

- **WHEN** an example map still lists an open question
- **THEN** `just spec-check` fails and names the question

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

The acceptance actions and observations SHALL be defined once, in `openspec/glossary.md`. The Kotlin acceptance DSL and the acceptance subset of `gs-scenario` SHALL use these terms. A runner that meets an action it does not support SHALL report it as unsupported and never as passed.

#### Scenario: New DSL action

- **WHEN** a slice adds an action such as a per-device network drop to the Kotlin DSL
- **THEN** the same slice defines the term in the glossary

### Requirement: Rust mutation testing

`just mutants [base]` SHALL run cargo-mutants on the Rust code changed since the merge base with `base` (default `origin/main`). A mutant that survives in changed code of `guardedsleep-core` or `guardedsleep-relay` SHALL either be killed by a new test or listed as equivalent, with a reason, in one committed file. Elsewhere survivors are reported.

#### Scenario: Surviving mutant in the core

- **WHEN** a change makes a link timeout comparison testable only by its happy path and the mutant `>` to `>=` survives
- **THEN** `just mutants` fails and names the mutant, file and line until a test kills it or it is listed as equivalent with a reason

#### Scenario: No Rust change

- **WHEN** the diff touches no Rust file
- **THEN** `just mutants` reports that there is nothing to mutate for Rust and exits 0

### Requirement: Kotlin mutation report

`just mutants` SHALL also run PIT on the changed classes of the Android `platform` module, using its plain JUnit tests only (no Robolectric), and report survivors without failing. If the PIT setup cannot run with the pinned Android build, it SHALL print `SKIPPED: kotlin mutants needs <reason>`.

#### Scenario: Survivor in platform code

- **WHEN** a PIT mutant survives in a changed `platform` class
- **THEN** `just mutants` lists it in the report and still exits 0

### Requirement: Project-agnostic workflow

The `spec-by-example` schema, its templates and the `example-mapping` and `atdd` skills SHALL contain no project-specific names, paths or commands. They SHALL read project specifics from the `context` and `rules` of `openspec/config.yaml`.

#### Scenario: Schema copied to another project

- **WHEN** the schema and both skills are copied into another OpenSpec project with its own `config.yaml`
- **THEN** they mention no GuardedSleep path, capability or `just` recipe
