# Example map

Seam: `scripts/lib/spec-check.test.mjs` with fixtures under `scripts/lib/fixtures/spec-check/`.

## Rule: the missing-marker check starts with the first checked task

### Examples

- confirmed: "Proposed change not started" — an enforced change whose `tasks.md` has only `- [ ]` tasks, with a scenario that no test marks: `just spec-check` reports it and exits 0.
- confirmed: "Started change" — the same change with one task `- [x]`: `just spec-check` fails and names the change, capability and scenario.
- confirmed: "Change without tasks" — an enforced change with no `tasks.md`: reported, exit 0.
- confirmed: "Duplicate slug before the start" — an enforced change with no checked task adds a slug that exists in the capability: still fails.

### Questions

- [x] Q1 Fail on missing markers only once a change has a checked task (option A). Owner (2026-12-03): A.
