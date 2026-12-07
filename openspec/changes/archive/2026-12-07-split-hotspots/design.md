# Design

## Context

Layer: test fixtures and docs only. The 80 glossary rows and the device verbs form one file each today.

## 1. How to split the Kotlin DSL

### Option A: one interface per capability, implemented by `AcceptanceDevice`

- Pros: tests are unchanged (no imports per verb); other open PRs only move their verb into one file; the verbs keep their bodies.
- Cons: the shared members (`driver`, `role`, `me`, `link`, per-device counters) become an internal `DeviceContext` interface.
- Recommendation: chosen.

### Option B: extension functions per capability file

- Pros: no interface boilerplate.
- Cons: every test file needs one import per verb it uses, and the private state must become internal anyway.

## 2. How to split the glossary

One file per capability under `openspec/glossary/`, with the rules staying in `openspec/glossary.md`, so the `dev-toolchain` spec text ("defined once, in `openspec/glossary.md`") stays true. The test reads all files of the folder.

## Discarded alternatives

- Keep the files and rely on row-by-row merge resolution (AGENTS.md §10.3 before this change): costs a manual merge per pair of open PRs.
- Generate the glossary from the DSL: the glossary is the owner-facing meaning, not derivable from code.
