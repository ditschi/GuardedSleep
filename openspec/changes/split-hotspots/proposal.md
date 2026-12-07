# Proposal

## Why

Parallel PRs keep conflicting in two append-only files: `openspec/glossary.md` (one row per acceptance term) and the Android acceptance DSL `Acceptance.kt` (one verb per term). Every change that adds a scenario appends to both, so the merge of two open changes always needs a manual resolution.

Tooling only: no product behaviour, architecture, scope or security model changes (`skip_specs: true`). Tier T0.

## What Changes

- The glossary rows move to `openspec/glossary/<capability>.md`; `openspec/glossary.md` keeps the rules. `dev-toolchain.md` holds the verbs every test uses.
- The device verbs of `Acceptance.kt` move, unchanged, into one interface per capability (`AcceptanceLinkSupervision.kt`, `AcceptanceConnectionStatus.kt`, `AcceptanceParentAlerts.kt`, `AcceptanceAudioMonitoring.kt`). `AcceptanceDevice` implements them, so tests keep calling `parent.sees(...)` with no new imports.
- `AcceptanceTest.everyPublicDslActionIsDefinedInTheGlossary` reads every file of `openspec/glossary/` and checks all public verbs of the device.
- AGENTS.md §10.3 "Merge hotspots" and `docs/contributing/spec-by-example.md` name the new layout.

Behaviour-preserving: same terms, same verbs, same bodies.

Persona impact: none (contributors only).
