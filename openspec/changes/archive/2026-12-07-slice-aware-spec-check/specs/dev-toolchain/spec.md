## MODIFIED Requirements

### Requirement: Spec check

`just spec-check` SHALL run inside `just lint-text` and, for an enforced change, fail on a duplicate added slug and on a required scenario without a marked test once a task outside section 0 is checked. A task MAY name the scenarios it delivers; the required scenarios are then those of ticked tasks, and all once every task is ticked.

#### Scenario: Scenario without a test

- **WHEN** an enforced change with a checked task outside section 0 adds a scenario and no test carries its marker
- **THEN** `just spec-check` fails and names the change, capability and scenario

#### Scenario: Legacy change is not enforced

- **WHEN** a `spec-driven` change without `x-spec-check: enforce` has scenarios without markers
- **THEN** `just spec-check` counts them in its report and exits 0

#### Scenario: Duplicate slug added

- **WHEN** an enforced change adds a scenario whose slug already exists in the same capability
- **THEN** `just spec-check` fails and names both scenarios

#### Scenario: Proposed change not started

- **WHEN** an enforced change has no checked task outside section 0, or no `tasks.md`, and a scenario that no test marks
- **THEN** `just spec-check` counts it in its report and exits 0

#### Scenario: Ticked task names its scenarios

- **WHEN** a ticked task names a scenario and no test carries its marker
- **THEN** `just spec-check` fails and names that scenario, and only scenarios named by ticked tasks

#### Scenario: Scenario of an open task

- **WHEN** an unticked task names a scenario that no test marks
- **THEN** `just spec-check` counts it in its report and exits 0

#### Scenario: All tasks ticked

- **WHEN** every task of an enforced change is ticked and a scenario has no marked test
- **THEN** `just spec-check` fails and names it, whether or not a task named it

#### Scenario: Archiving requires every scenario

- **WHEN** `just spec-check --all` runs on an enforced change with an unmarked scenario
- **THEN** it fails and names the scenario

#### Scenario: Task names an unknown scenario

- **WHEN** a task names a scenario that no delta spec of the change defines
- **THEN** `just spec-check` fails and names the task and the scenario
