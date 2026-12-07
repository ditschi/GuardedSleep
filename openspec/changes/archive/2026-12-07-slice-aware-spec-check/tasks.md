# Tasks

Branch `chore/slice-aware-spec-check`. Tooling only.

## 1. Slice-aware check

- [x] 1.1 `scripts/lib/spec-check.mjs` reads `Scenarios:` from tasks and requires markers per ticked task.
      Scenarios: `dev-toolchain/ticked-task-names-its-scenarios`, `dev-toolchain/scenario-of-an-open-task`
- [x] 1.2 All scenarios required when every task is ticked or with `--all`; unknown names fail.
      Scenarios: `dev-toolchain/all-tasks-ticked`, `dev-toolchain/archiving-requires-every-scenario`, `dev-toolchain/task-names-an-unknown-scenario`
- [x] 1.3 Docs, atdd skill, gates row and `multi-parent-pairings/tasks.md` describe or use the format.
