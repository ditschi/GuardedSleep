## Why

`just spec-check` requires a test marker for every scenario of a change as soon as one task outside section 0 is ticked. A change built in vertical slices (`atdd`) therefore fails lint after its first slice, and the only ways out are to leave built tasks unticked or to add markers for work that does not exist yet. Both hide progress.

## What Changes

- A task in `tasks.md` may name the scenarios it delivers (`Scenarios: `<capability>/<slug>``, on the task line or a continuation line).
- Markers are required for the scenarios named by ticked tasks. All scenarios are required once every task is ticked, and with `--all` (archive).
- A task that names a scenario no delta spec defines fails.
- Tasks that name no scenarios keep the old rule.
- `openspec/changes/multi-parent-pairings/tasks.md` names its scenarios.

Tooling only: no product behaviour changes.
