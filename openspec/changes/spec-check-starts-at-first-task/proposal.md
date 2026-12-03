# Proposal

## Why

`just spec-check` fails an enforced change as soon as it exists, so a PR that only proposes a `spec-by-example` change can never pass `ci-ok`: PR #122 (three proposed changes, 116 scenarios) is blocked by markers for tests that the change's own slices will write later. The owner decided (2026-12-03, option A) that the marker check starts once implementation has begun, i.e. with the first checked task outside section 0 (coordination).

## What Changes

- "Spec check": the missing-marker failure applies to an enforced change only once a task outside section 0 (coordination, numbered `0.x`) of its `tasks.md` is checked. Before that its unmarked scenarios are reported, not failed.
- Unchanged: a duplicate slug and an open example-map question still fail from the start; stale markers still fail.

Tier: T0. Out of scope: any other spec-check rule.

Persona impact: none (toolchain only).
