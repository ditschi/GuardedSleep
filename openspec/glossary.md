# Acceptance glossary

The acceptance vocabulary, defined once (`dev-toolchain` "Shared acceptance vocabulary"; design of the archived change `2026-11-29-add-spec-by-example-workflow` §8). It is the subset of actions and observations that the host simulation, `TestPhones` and the emulator gate can all observe. The Kotlin acceptance DSL (`Acceptance.kt` plus one `Acceptance<Capability>.kt` per capability in `apps/android/test-fixtures`) uses only these terms; a JVM test (`AcceptanceTest`, `spec: dev-toolchain/new-dsl-action`) fails when a public DSL action is missing here. Each term names its DSL verb in backticks.

**The rows live per capability** in `openspec/glossary/<capability>.md` (`dev-toolchain.md` holds the verbs every test uses: start, stop, restart, kill, time, end of test), so a change that adds a term touches only its capability's file. Add a row to the file of the capability whose `Acceptance<Capability>.kt` gets the verb; a new capability gets a new pair of files. Run `npx prettier --write` over the file (tables are aligned). Aligning `gs-scenario` action names with this list comes with the shared-runner decision.

An action the driver does not support fails as "unsupported action: <name>" and never passes.
