# Tasks

Values and seams: `example-map.md`. Every test that proves a scenario carries `spec: dev-toolchain/<slug>`.

## 1. Slice: marker check starts with the first checked task

- [ ] 1.1 Red: fixtures and tests in `scripts/lib/spec-check.test.mjs` for Proposed change not started, Started change, Change without tasks and Duplicate slug before the start; existing enforced fixtures get a `tasks.md` with a checked task so they keep failing for the old reason.
- [ ] 1.2 Green: `scripts/lib/spec-check.mjs` reads `tasks.md` and skips the missing-marker failure for an enforced change with no checked task; update the spec-check line in `docs/contributing/spec-by-example.md` and the text-lint row in `docs/ci-gates.md` if they describe the rule.
- [ ] 1.3 Verify: `just spec-check` on the branch with the three changes of PR #122 merged in exits 0; `openspec validate --all --strict`; commit.
