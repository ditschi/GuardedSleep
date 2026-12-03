# Design

## Decision

A change counts as started when its `tasks.md` contains at least one checked task line (`- [x]`). No `tasks.md` means not started. The missing-marker check runs only for started enforced changes; the duplicate-slug and open-question checks keep running for every enforced change, because both are cheap to fix while proposing.

## Discarded alternatives

- **B: proposals use the `spec-driven` schema.** Pros: no tooling change. Cons: loses the example map and ATDD discipline for exactly the changes that need it. Rejected by the owner.
- **C: merge a proposal only together with its implementation.** Pros: no tooling change. Cons: long-lived PRs and merge conflicts. Rejected by the owner.
- **A status field in `.openspec.yaml`.** Pros: explicit. Cons: a second source of truth next to `tasks.md` that someone must remember to flip; the first checked task already says the same.
