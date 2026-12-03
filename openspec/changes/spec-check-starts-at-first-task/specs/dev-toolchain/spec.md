## MODIFIED Requirements

### Requirement: Spec check

`just spec-check` SHALL run inside `just lint-text`. For an enforced change (workflow `spec-by-example`, or `x-spec-check: enforce` in its `.openspec.yaml`), it SHALL fail when the change adds a slug that already exists in that capability, and, once at least one task in its `tasks.md` is checked, when an added or modified scenario has no marked test. Other changes, enforced changes with no checked task and main specs are reported only.

#### Scenario: Scenario without a test

- **WHEN** an enforced change with a checked task adds a scenario and no test carries its marker
- **THEN** `just spec-check` fails and names the change, capability and scenario

#### Scenario: Legacy change is not enforced

- **WHEN** a `spec-driven` change without `x-spec-check: enforce` has scenarios without markers
- **THEN** `just spec-check` counts them in its report and exits 0

#### Scenario: Duplicate slug added

- **WHEN** an enforced change adds a scenario whose slug already exists in the same capability
- **THEN** `just spec-check` fails and names both scenarios

#### Scenario: Proposed change not started

- **WHEN** an enforced change has no checked task, or no `tasks.md`, and a scenario that no test marks
- **THEN** `just spec-check` counts it in its report and exits 0
