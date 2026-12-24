# dev-toolchain Specification

## Purpose

Give every contributor, human or agent, one way to set up, check, test and build the repository with the same verdict as CI, with pinned tools, guarded secrets and licences, and tests that prove device behaviour before hardware. Migrated from ADR-020 (wave 1), ADR-016, ADR-007 and ADR-019, as built.

## Requirements

### Requirement: One entry point

`just` SHALL be the single entry point with the vocabulary `setup`, `fmt`, `lint`, `test`, `gen`, `build`, `e2e`, `gate` and `ci`, plus sub-recipes. Recipes SHALL call the native tools and not re-implement them, and `just ci` SHALL give the same verdict as CI except for the checks that only CI can run (PR title, emulator gate).

#### Scenario: Before opening a pull request

- **WHEN** a contributor runs `just ci` and it passes
- **THEN** CI's required check passes for the same commit, apart from the PR title

### Requirement: Missing prerequisites

A task that needs Docker, KVM or the Android SDK SHALL print `SKIPPED: <task> needs <x>` and exit 0 when the prerequisite is missing. With `GS_STRICT=1`, as set in CI, a missing prerequisite SHALL fail the task instead.

#### Scenario: Laptop without KVM

- **WHEN** `just gate` runs on a machine without KVM
- **THEN** it prints that it was skipped because KVM is missing, and it fails if `GS_STRICT=1` is set

### Requirement: Pinned tools

Every tool version SHALL be pinned in exactly one place: the Rust toolchain in `rust-toolchain.toml` (exact stable, with a separate nightly only for fuzzing and `cargo public-api`), all other tools in `mise.toml` with checksums in `mise.lock`, and Android build versions in the Gradle version catalog and wrapper. CI SHALL refuse tools that are not in `mise.lock`. Every version-specific setting SHALL carry a comment with a documentation link.

#### Scenario: Tool bump without a lockfile update

- **WHEN** `mise.toml` changes a version but `mise.lock` is not updated
- **THEN** CI fails to install the tools

### Requirement: CI and branch protection

The only required status check on `main` SHALL be `ci-ok`, which aggregates every job of the CI workflow, PR title check included. Actions SHALL be pinned by SHA with default `permissions: {}`. `main` SHALL require `ci-ok` and linear history, without required reviews or signed commits, and SHALL refuse merge commits. The PR title SHALL follow Conventional Commits. The maintainer SHALL rebase-merge only a branch whose every commit is Conventional and green, otherwise squash.

#### Scenario: PR title without a type

- **WHEN** a pull request is titled "update docs"
- **THEN** the PR title check fails

#### Scenario: Merge commit attempted

- **WHEN** someone tries to merge a pull request into `main` with a merge commit
- **THEN** GitHub refuses it because linear history is required

#### Scenario: Red required check

- **WHEN** `ci-ok` fails on a pull request
- **THEN** the pull request cannot be merged into `main`

### Requirement: Supply chain

`cargo-deny` SHALL check Rust advisories, AGPL-compatible licences, crates.io as the only source and wildcard versions, and SHALL ban tokio, mio, getrandom and socket crates from the core graph. A guard SHALL fail when the core's dependency count changes without a reviewed bless. `pnpm audit` and `cargo deny` SHALL also run daily.

#### Scenario: Async runtime pulled into the core

- **WHEN** a change adds a dependency that brings tokio into the core's graph
- **THEN** `just deny` fails

### Requirement: Dependency updates

Renovate SHALL propose updates weekly with a minimum release age of 3 days. libwebrtc and Gradle plugins SHALL use a 7-day minimum release age, and libwebrtc updates SHALL come in their own PR and never be automerged.

#### Scenario: libwebrtc update

- **WHEN** Renovate proposes a new `io.github.webrtc-sdk:android` version
- **THEN** it is its own PR, at least 7 days old, and needs manual review

### Requirement: Licence compliance

`reuse lint` SHALL keep every file licensed: AGPL-3.0-or-later by default, CC0-1.0 for configuration, lockfiles and test vectors, and the upstream licence for vendored or generated third-party files.

#### Scenario: New file type without a licence

- **WHEN** a contributor adds a file that no REUSE annotation covers
- **THEN** `just lint-text` fails

### Requirement: Secret scanning

Betterleaks SHALL scan the full git history in `just lint` and staged changes in the pre-commit hook, with live validation off. A false positive SHALL be allowlisted with a comment naming the fixture; a real hit means rotating the secret first.

#### Scenario: Test PSK in a fixture

- **WHEN** a committed test vector contains a value that looks like a key
- **THEN** the scan reports it until it is allowlisted with a comment naming the fixture

### Requirement: Nothing generated is committed

Generated bindings, generated TypeScript and i18n output SHALL NOT be committed; `just gen` and the builds produce them. The one exception is the API-surface snapshots (`crates/guardedsleep-ffi/api.txt`, `crates/guardedsleep-wasm/api.txt` and `packages/core-wasm/api/core.d.ts`): they are the only committed generated files, serve as review artefacts, and are never imported by a build. Screenshot baselines SHALL be recorded only in the pinned build image, never edited by hand.

#### Scenario: Stale generated file

- **WHEN** a contributor tries to commit generated i18n output
- **THEN** it is ignored by git and regenerated by the build

#### Scenario: Snapshot is the only generated file in the tree

- **WHEN** a contributor commits generated Kotlin bindings or the generated wasm package
- **THEN** it is ignored by git, while the API-surface snapshots stay tracked and are checked by `just lint`

### Requirement: Test layers

Behaviour SHALL be proven locally first, then on emulators, then on hardware. The layers are: Rust unit, property and snapshot tests with conformance vectors and traces; seeded host simulation scenarios; Android JVM tests with Roborazzi screenshots and UI journeys through the real controller; Playwright browser E2E against the local stack; and the emulator gate on KVM (AC-1 to AC-4 and AC-10: Doze, foreground service, alerts, link recovery).

#### Scenario: Link recovery change

- **WHEN** a change touches link recovery
- **THEN** the host simulation scenarios pass before the emulator gate runs it on devices

### Requirement: Vectors and flaky tests

A behaviour change SHALL re-bless the affected conformance vectors and traces, and the diff SHALL be reviewed by hand. A test that flakes twice in seven days SHALL be quarantined with an issue instead of retrying the job.

#### Scenario: Changed trace

- **WHEN** a core change alters a recorded trace
- **THEN** the contributor blesses it and the reviewer reads the trace diff

### Requirement: Rust rules

Rust crates SHALL use edition 2024 and inherit the workspace lints (checked by a lint), pass `cargo fmt` and `clippy -D warnings`, forbid `unsafe` outside generated FFI glue, and deny `unwrap`, `expect`, `panic` and unchecked indexing in parser modules. The core, `guardedsleep-relay` and `guardedsleep-ffi` SHALL stay buildable for iOS (`cargo check --target aarch64-apple-ios` in `just lint`).

#### Scenario: New crate without workspace lints

- **WHEN** a new crate does not inherit the workspace lints
- **THEN** the lint check fails

#### Scenario: Core stops compiling for iOS

- **WHEN** a change makes `guardedsleep-ffi` fail to compile for `aarch64-apple-ios`
- **THEN** `just lint` fails

### Requirement: Gate register and budget

Every workflow, and every job of the CI workflow, SHALL have one row in `docs/ci-gates.md` with what it protects, a one-line runbook and a last-catch date; checks inside a job are named in its row. The maintainer owns every gate during alpha. No such job or workflow SHALL be added without a row. Tooling maintenance SHALL stay within 12 hours per month; a gate without a catch in six months SHALL be removed or demoted to nightly.

#### Scenario: New CI check

- **WHEN** a change adds a new CI job
- **THEN** the same change adds its row to `docs/ci-gates.md`

#### Scenario: New check inside an existing job

- **WHEN** a change adds a check to the `lint` job
- **THEN** the same change names it in the `lint` row instead of adding a row

### Requirement: Spec validation

`just lint-text` SHALL run `openspec validate --all --strict`, so every spec and active change is well-formed.

#### Scenario: Requirement without a scenario

- **WHEN** a spec requirement has no scenario
- **THEN** `just lint-text` fails

### Requirement: Binding-free core

Binding attributes (UniFFI, wasm-bindgen) SHALL appear only in the façade crates `guardedsleep-ffi` and `guardedsleep-wasm`, never in `guardedsleep-core`, except for the tsify derive allowed by the requirement "tsify exception in the core". The web client's protocol types (`packages/core-wasm`) SHALL be generated from the core.

#### Scenario: UniFFI attribute in the core

- **WHEN** a change adds a UniFFI attribute to `guardedsleep-core`
- **THEN** the build or lint fails

### Requirement: tsify exception in the core

`guardedsleep-core` SHALL carry no binding attribute except `#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]` behind the non-default `tsify` feature, which only `guardedsleep-wasm` enables.

#### Scenario: wasm-bindgen in the core's default graph

- **WHEN** a change makes `wasm-bindgen`, `js-sys` or `web-sys` part of the default-feature graph of `guardedsleep-core`
- **THEN** the binding-free check in `just deny` fails

### Requirement: API-surface snapshots

The public API of `guardedsleep-ffi` and `guardedsleep-wasm` and the generated `.d.ts` SHALL be committed as snapshots, and CI SHALL fail when they differ from the code. CI SHALL build the core, `guardedsleep-ffi` and `guardedsleep-wasm` twice, the second time after cleaning those three crates, generate the bindings from each build, and fail when the hashes differ.

#### Scenario: Unnoticed API change

- **WHEN** a change renames a function exported to Kotlin without updating the snapshot
- **THEN** CI fails and shows the API diff

### Requirement: Vectors through every binding

Conformance vectors, including negative vectors, SHALL be evaluated through the exported entry point of the Rust core, the Kotlin (UniFFI) bindings and the TypeScript (wasm-bindgen) bindings. Signaling and DataChannel messages from the peer SHALL be parsed only in the core; the bindings pass them through as opaque strings.

#### Scenario: Binding diverges from the core

- **WHEN** the UniFFI or wasm build of the core returns a different result than the Rust core for a vector
- **THEN** that binding's conformance test fails

### Requirement: Trace replay through the binding handles

The committed link traces SHALL replay through each binding's `Link` handle: in Kotlin through the generated UniFFI types (`CoreLink`), comparing action and event kinds, attempt numbers, message texts and SDP with the committed expectation; in TypeScript through `WasmLink` (JSON in, JSON out), comparing the full action JSON.

#### Scenario: Lift bug in a binding

- **WHEN** a binding returns a different action kind, attempt number, text or SDP than the committed trace
- **THEN** that binding's replay test fails

### Requirement: libwebrtc patch policy

A critical or exploited CVE in a used WebRTC path (audio codecs, DTLS/SRTP, SCTP, ICE/STUN, SDP) that the vendor has not patched 30 days after the Chrome fix, or six months without a vendor release, SHALL trigger a change that switches the vendor, builds a patched version or disables the feature.

#### Scenario: Unpatched SRTP CVE

- **WHEN** a critical SRTP CVE is still unpatched by the vendor 30 days after Chrome fixed it
- **THEN** a change is opened to switch vendor, patch-build or disable the affected feature

### Requirement: libwebrtc vendor isolation

Only files in the engine package (`org.guardedsleep.app.media.libwebrtc`) SHALL import `org.webrtc`; the rest of the Android app talks to the `MediaEngine` interface.

#### Scenario: Vendor import outside the engine package

- **WHEN** a file outside `media/libwebrtc` imports `org.webrtc`
- **THEN** the Android unit tests fail

### Requirement: libwebrtc sourcing

The libwebrtc artifact SHALL resolve from Maven Central only (Gradle `exclusiveContent` on `io.github.webrtc-sdk`), and Google Maven SHALL serve only Google and AndroidX groups.

#### Scenario: Same group published on another repository

- **WHEN** another repository serves a component in group `io.github.webrtc-sdk`
- **THEN** Gradle ignores it and resolves from Maven Central

### Requirement: Android module boundaries

The Android app SHALL consist of the modules `app`, `ui-contract`, `platform` and `core-bindings`, plus the test-only module `test-fixtures`. Only `platform` and `test-fixtures` SHALL depend on `core-bindings`, neither SHALL export it, and `app` and its tests SHALL see no binding type, so UI code that imports a binding type does not compile.

#### Scenario: Compose screen imports an FFI type

- **WHEN** a screen in `app` imports a type from `core-bindings`
- **THEN** the build fails

#### Scenario: Journey test imports an FFI type

- **WHEN** a test in `app/src/test` imports a `uniffi` type
- **THEN** the boundary check fails

### Requirement: Kotlin formatting and lint

`just fmt` and `just fmt-check` SHALL format and check Kotlin with the pinned ktfmt, and Android Lint SHALL treat warnings as errors in every module with no baseline file.

#### Scenario: Unformatted Kotlin file

- **WHEN** a Kotlin file is not ktfmt-formatted
- **THEN** `just fmt-check` fails

#### Scenario: Lint warning

- **WHEN** Android Lint reports a warning in any module
- **THEN** the build fails, and no baseline file hides it

### Requirement: Gradle wrapper checksum

The Gradle wrapper SHALL pin `distributionSha256Sum`.

#### Scenario: Tampered distribution

- **WHEN** the downloaded Gradle distribution does not match the pinned checksum
- **THEN** the wrapper refuses to run it

### Requirement: Binding seam guard

A unit test SHALL fail if a source file outside `platform` and `core-bindings` imports `uniffi.`, or if it finds no sources.

#### Scenario: UI imports a binding type

- **WHEN** a file in `app` imports `uniffi.`
- **THEN** the test fails

### Requirement: Load slots

Medium and heavy recipes SHALL run through a machine-wide slot semaphore shared by all worktrees, with slot counts from documented defaults that the environment can override. The wait for a slot SHALL be bounded, and an optional run deadline SHALL start only once the slot is held; both failures SHALL be distinguishable from a test failure.

#### Scenario: Queued job with a run deadline

- **WHEN** a recipe with a 10-minute run deadline waits 20 minutes for a medium slot and then runs for 5 minutes
- **THEN** it completes with the test verdict and is not cut off by the deadline

#### Scenario: Run exceeds the deadline

- **WHEN** a slot-held run takes longer than its run deadline
- **THEN** it is terminated with a message that names the deadline, not reported as a test failure

### Requirement: Delta tests

`just test-affected [base]` SHALL run the tests of the areas touched since the merge base with `base` (default `origin/main`), including uncommitted and untracked files, using the same path map as CI. A global or unmapped path SHALL run the full `just test`. It SHALL name the heavy checks the change needs in the full sweep.

#### Scenario: Web-only change

- **WHEN** only a file under `apps/web/src/` changed
- **THEN** `just test-affected` runs the affected web tests, skips the Rust and Android tests, and names `just e2e` for the full sweep

#### Scenario: Unmapped path

- **WHEN** a file in a new top-level directory changed
- **THEN** `just test-affected` runs the full `just test` and says why

### Requirement: Web checks

The web client SHALL pass `svelte-check --fail-on-warnings` (a suppression needs an inline reason), Vitest for logic, and Playwright tests with fake media devices, axe and an overflow check. pnpm SHALL run with an install-script allow-list, a minimum release age of 3 days, blocked exotic sub-dependencies and a frozen lockfile in CI.

#### Scenario: Accessibility regression

- **WHEN** a change removes the label of a button on the web parent screen
- **THEN** the Playwright axe check fails

### Requirement: Rust execution mode

Rust commands SHALL run on the host rustup toolchain from `rust-toolchain.toml` by default, and in the pinned build image only for the Android chain (ABI libraries, the core library the JVM tests load, Gradle), the local determinism check and machines without host rustup. Those image builds SHALL NOT write into the host build output directory. The determinism check and release builds SHALL NOT use a compiler cache.

#### Scenario: Switching between a host test and an ABI build

- **WHEN** a contributor runs `just test`, then `just build-android`, then `just test` again without changing sources
- **THEN** the second `just test` reuses the host build output and recompiles no workspace crate

#### Scenario: No host cargo

- **WHEN** a machine has Docker but no host rustup
- **THEN** the Rust recipes run in the build image instead of failing

#### Scenario: Determinism check with a warm cache

- **WHEN** the generate-twice check runs on a machine with a warm compiler cache
- **THEN** both builds compile without the cache, so non-deterministic output still fails the check

### Requirement: Pre-commit hooks

`just setup` SHALL install lefthook pre-commit hooks that format staged files and run typos, whitespace and JSON hygiene, a secret scan of staged changes and the code health check of staged source files. There SHALL be no commit-msg hook; hooks are fast feedback and CI re-runs everything. Outside CI, `just lint` SHALL warn, without failing, when the hooks are not active.

#### Scenario: Unformatted Markdown

- **WHEN** a contributor commits an unformatted Markdown file
- **THEN** the hook formats it and stages the result

#### Scenario: Hooks not active

- **WHEN** the lefthook pre-commit hook is not installed and a contributor runs `just lint` locally
- **THEN** `just lint` prints a warning that names `just setup`, and its verdict is unchanged

#### Scenario: Unhealthy staged file

- **WHEN** a contributor commits a new TypeScript file with a function nested four levels deep
- **THEN** the hook fails and names the file, the line and the smell

### Requirement: Example map before specs

A new change SHALL use the `spec-by-example` workflow. Its delta specs SHALL depend on an `example-map.md` in the same change. The map lists, per rule, its examples with concrete values, its open questions and the agreed test seam. Changes created earlier keep their workflow.

#### Scenario: Specs without an example map

- **WHEN** an agent asks for the specs step of a new change whose `example-map.md` is missing
- **THEN** the specs step is reported as blocked by the example map

#### Scenario: Existing change keeps its schema

- **WHEN** a change created before this change is validated
- **THEN** it still validates against `spec-driven`, the schema named in its `.openspec.yaml`

### Requirement: Confirmed examples only

A scenario in a delta spec of a `spec-by-example` change SHALL come from an example the owner confirmed in its example map. It SHALL name concrete values (times, states, visible results), not vague amounts.

#### Scenario: Vague example

- **WHEN** an example map records "after a while the parent is warned"
- **THEN** the example-mapping session asks for the exact time and visible result before the example can become a scenario

### Requirement: Scenario markers

A test that proves a spec scenario SHALL carry the marker `spec: <capability>/<scenario-slug>`. In code it is a comment; in a `gs-scenario` file it is a field. The slug is the scenario title in lowercase, with every run of characters other than `a`–`z` and `0`–`9` replaced by one `-` and no `-` at either end.

#### Scenario: Marked Kotlin test

- **WHEN** a JVM test proves the scenario "Wi-Fi drop shorter than the alarm time" of `link-supervision`
- **THEN** it carries `spec: link-supervision/wi-fi-drop-shorter-than-the-alarm-time`

#### Scenario: Title with punctuation

- **WHEN** a scenario is titled "Escalation off (failure)"
- **THEN** its slug is `escalation-off-failure`

### Requirement: Spec check

`just spec-check` SHALL run inside `just lint-text` and, for an enforced change, fail on a duplicate added slug and on a required scenario without a marked test once a task outside section 0 is checked. A task MAY name the scenarios it delivers; the required scenarios are then those of ticked tasks, and all once every task is ticked.

#### Scenario: Scenario without a test

- **WHEN** an enforced change with a checked task outside section 0 adds a scenario and no test carries its marker
- **THEN** `just spec-check` fails and names the change, capability and scenario

#### Scenario: Legacy change is not enforced

- **WHEN** a `spec-driven` change without `x-spec-check: enforce` has scenarios without markers
- **THEN** `just spec-check` counts them in its report and exits 0

#### Scenario: Duplicate slug added

- **WHEN** an enforced change adds a scenario whose slug already exists in the same capability
- **THEN** `just spec-check` fails and names both scenarios

#### Scenario: Proposed change not started

- **WHEN** an enforced change has no checked task outside section 0, or no `tasks.md`, and a scenario that no test marks
- **THEN** `just spec-check` counts it in its report and exits 0

#### Scenario: Ticked task names its scenarios

- **WHEN** a ticked task names a scenario and no test carries its marker
- **THEN** `just spec-check` fails and names that scenario, and only scenarios named by ticked tasks

#### Scenario: Scenario of an open task

- **WHEN** an unticked task names a scenario that no test marks
- **THEN** `just spec-check` counts it in its report and exits 0

#### Scenario: All tasks ticked

- **WHEN** every task of an enforced change is ticked and a scenario has no marked test
- **THEN** `just spec-check` fails and names it, whether or not a task named it

#### Scenario: Archiving requires every scenario

- **WHEN** `just spec-check --all` runs on an enforced change with an unmarked scenario
- **THEN** it fails and names the scenario

#### Scenario: Task names an unknown scenario

- **WHEN** a task names a scenario that no delta spec of the change defines
- **THEN** `just spec-check` fails and names the task and the scenario

### Requirement: Marker hygiene

`just spec-check` SHALL fail when a marker names a scenario that is neither in a main spec nor added or modified by an active change, or that an active change removes. It SHALL fail when the example map of an active change has an open question. A slug shared by two scenarios of one main spec is reported, not failed.

#### Scenario: Stale marker

- **WHEN** a scenario is renamed and a test still carries the old slug
- **THEN** `just spec-check` fails and names the file and the unknown marker

#### Scenario: Open question left

- **WHEN** the example map of an active change still lists an open question
- **THEN** `just spec-check` fails and names the question

#### Scenario: Marker of a removed scenario

- **WHEN** an active change removes a requirement and a test still carries the marker of one of its scenarios
- **THEN** `just spec-check` fails and names the file and the marker

#### Scenario: Duplicate slug in a main spec

- **WHEN** two scenarios of one main spec share a slug
- **THEN** `just spec-check` lists both in its report and exits 0

### Requirement: Skill evidence

A scenario about agent behaviour under a skill SHALL be proven by a pressure-scenario eval stored with that skill, carrying the scenario's marker and one line per run, `result: <pass|fail> | <date> | <model>`. `just spec-check` SHALL count an eval marker only when the last such line is a pass. Evals are run by hand, not in CI.

#### Scenario: Eval without a recorded pass

- **WHEN** an eval file carries a marker but its recorded result is missing or a fail
- **THEN** `just spec-check` treats the scenario as untested

### Requirement: Vertical slices

The tasks of a `spec-by-example` change SHALL be grouped in vertical slices. Each slice covers one or a few scenarios and starts with their red acceptance test. It changes every layer the behaviour needs and ends with that test green and a commit. Only a mechanical refactor across the codebase MAY run as expand, migrate, contract instead.

#### Scenario: Layer-only task group

- **WHEN** a drafted task group implements only the core part of several scenarios
- **THEN** the atdd skill rejects the plan and regroups it into slices that each reach the user-visible result

#### Scenario: Web part of a scenario

- **WHEN** a scenario also changes the web client
- **THEN** the web part is its own slice right after, in the same change

### Requirement: Solid red

A red acceptance test SHALL call the real interface and fail only because the behaviour is missing. A placeholder failure or a skipped or ignored test does not count as red. The planner SHALL see the failure output before the implementation of the slice starts.

#### Scenario: Placeholder failure

- **WHEN** a red test fails through an explicit `fail()`, a `todo!()` in the test or an `@Ignore`
- **THEN** the planner rejects it as red and asks for a test that calls the real interface

### Requirement: Acceptance tests at agreed seams

Each scenario SHALL have at least one acceptance test at the seam agreed in the example map. Core logic is tested in Rust or the host simulation. Platform behaviour is tested in the Kotlin acceptance DSL over the two-device harness. Behaviour that needs a real device, such as Doze or locked-screen alarms, is tested in the emulator gate. Scenarios of `pairing`, `link-supervision`, `parent-alerts` and `audio-monitoring` are P0.

#### Scenario: P0 scenario only in Compose

- **WHEN** a P0 scenario's only test is a Compose UI test
- **THEN** the atdd skill asks for an acceptance test at the core, simulation or DSL seam as well

### Requirement: Shared acceptance vocabulary

The acceptance actions and observations SHALL be defined once, in `openspec/glossary.md`, named after the acceptance subset of `gs-scenario`. The Kotlin acceptance DSL SHALL use only these terms. A Kotlin acceptance test that uses an action its driver does not support SHALL fail as unsupported and never pass.

#### Scenario: New DSL action

- **WHEN** the Kotlin DSL has a public action, such as a per-device network drop, that `openspec/glossary.md` does not define
- **THEN** the vocabulary check fails and names the action

#### Scenario: Unsupported action

- **WHEN** an acceptance test uses an action the driver does not support
- **THEN** the test fails with "unsupported action" and the action's name

### Requirement: Rust mutation testing

`just mutants [base]` SHALL mutation-test the Rust code changed since the merge base with `base` (default `origin/main`). A mutant that survives in changed code of `guardedsleep-core` or `guardedsleep-relay` SHALL either be killed by a new test or listed as equivalent, with a reason, in one committed file. Elsewhere survivors are reported.

#### Scenario: Surviving mutant in the core

- **WHEN** a mutant of changed core code, such as `>` to `>=` in a timeout comparison, survives
- **THEN** `just mutants` fails and names the mutant, file and line until a test kills it or it is listed as equivalent with a reason

#### Scenario: No Rust change

- **WHEN** the diff touches no Rust file
- **THEN** `just mutants` reports that there is nothing to mutate for Rust and exits 0

### Requirement: Kotlin mutation report

`just mutants` SHALL also mutation-test the changed classes of the Android `platform` module with its fast JVM unit tests and report survivors without failing. If this cannot run with the pinned Android build, it SHALL print `SKIPPED: kotlin mutants needs <reason>`.

#### Scenario: Survivor in platform code

- **WHEN** a mutant survives in a changed `platform` class
- **THEN** `just mutants` lists it in the report and still exits 0

#### Scenario: Kotlin mutation tool unavailable

- **WHEN** the Kotlin mutation step cannot run with the pinned Android build
- **THEN** `just mutants` prints `SKIPPED: kotlin mutants needs <reason>` and the Rust result decides the exit code

### Requirement: Project-agnostic workflow

The `spec-by-example` schema, its templates and the `example-mapping` and `atdd` skills SHALL contain no project-specific names, paths or commands. They SHALL read project specifics from the `context` and `rules` of `openspec/config.yaml`.

#### Scenario: Schema copied to another project

- **WHEN** the schema and both skills are copied into another OpenSpec project with its own `config.yaml`
- **THEN** they mention no GuardedSleep path, capability or `just` recipe

### Requirement: Android UI journeys through the real controller

`just test` SHALL run Android journey tests in which two devices, each a real `LinkController` with its real core and only signaling, media, audio, time and system services replaced, are driven through the standard user flows by stable test tags, including pairing a baby and a parent device end to end. The journeys SHALL be deterministic (virtual time, no sleeps) and SHALL finish within 120 seconds together on the CI runner.

#### Scenario: A button that does nothing

- **WHEN** a contract method behind a button returns without effect in the real controller
- **THEN** the journey that taps the button fails on the next PR

### Requirement: Complete UI contract

The Kotlin `AppController` SHALL declare no default method bodies. Every leaf field of the parent, baby and app UI state SHALL reach a non-default value in at least one journey, unless an allowlist entry gives the reason.

#### Scenario: Forgotten override

- **WHEN** a new contract method is added without an implementation in `LinkController`
- **THEN** the build fails

#### Scenario: State nobody writes

- **WHEN** a new UI state field is added that the platform never sets
- **THEN** the journey suite fails until the platform writes it or an allowlist entry explains why

### Requirement: UI journeys on two emulators

The emulator gate SHALL run a pinned Maestro UI journey in which two emulators complete onboarding, use the gate's own signaling server and TURN set through the Settings UI, pair by pasting the baby's code into the parent, and run a test alert and a stop. No pairing code SHALL reach the gate's published output, and the log canary SHALL check it. The journey SHALL run wherever the gate runs and on the release commit; under `GS_STRICT=1` a missing Maestro SHALL fail the gate.

#### Scenario: Release

- **WHEN** a release tag is prepared
- **THEN** a strict gate run on that commit, including the UI journey, is green

#### Scenario: Gate without Maestro in CI

- **WHEN** the gate runs with `GS_STRICT=1` and Maestro is not available
- **THEN** the gate fails instead of skipping the UI checks

### Requirement: Gate trusts the test CA as a system CA

In every gate mode, the emulator gate SHALL trust the test CA of its wss test servers only as a system CA of the emulators, installed before the app starts. The APK under test SHALL NOT need to embed the test CA. A failed install SHALL fail the gate; the gate SHALL NOT skip the install or fall back to an embedded CA.

#### Scenario: Android PR runs the gate on a CA-free APK

- **WHEN** a PR touches `apps/android/**`
- **THEN** the gate job builds the debug APK without `GS_TEST_CA`, the gate's strict APK check passes on `guardedsleep-debug.apk`, the gate installs the test CA as a system CA on both emulators before the app starts, and AC-1 passes over `wss://localhost`

#### Scenario: System CA install fails

- **WHEN** the system CA install fails on emulator `emulator-5556`
- **THEN** the gate fails at step `install` with "could not install the test CA as a system CA on emulator-5556" and runs no scenario

### Requirement: Gate APK without an embedded test CA

Under `GS_STRICT=1`, the emulator gate SHALL refuse a debug APK that embeds the test CA (`res/raw/gs_test_ca`) before any emulator starts. Without `GS_STRICT`, it SHALL run such an APK and print a NOTE that this run does not prove the system CA path.

#### Scenario: Embedded CA in CI

- **WHEN** the gate runs with `GS_STRICT=1` and the debug APK contains `res/raw/gs_test_ca`
- **THEN** the gate fails before any emulator starts, and its message names `res/raw/gs_test_ca`

#### Scenario: Embedded CA in a local gate

- **WHEN** someone runs `just gate` without `GS_STRICT` with an APK built by `GS_TEST_CA=1 just build-android`
- **THEN** the gate runs and prints a NOTE that the APK embeds the test CA and that this run does not prove the system CA path

### Requirement: Android CI build and tests run in parallel

CI SHALL run the Android checks in two parallel jobs: `android-build` runs `just build-android` (ABI libraries, debug and release APKs and their checks), and `android-test` runs `just check-android` (host core, lint, JVM tests, Roborazzi) without the ABI libraries. `ci-ok` SHALL need both. No workflow SHALL set `GS_TEST_CA`.

#### Scenario: Android PR runs build and tests in parallel

- **WHEN** a PR touches `apps/android/**`
- **THEN** `android-build` and `android-test` both start after `changes`, only `android-build` runs `just build-android`, and `ci-ok` needs both

#### Scenario: A workflow sets GS_TEST_CA

- **WHEN** a workflow under `.github/workflows/` sets `GS_TEST_CA`
- **THEN** the workflow layout test fails and names the file

### Requirement: Test CA opt-in for local builds only

Embedding the test CA in a debug APK SHALL stay available as a local opt-in (`GS_TEST_CA=1`), so a real phone can test against `just dev` without a user CA. A published dev APK SHALL NOT embed it, and the publish SHALL fail if it does.

#### Scenario: Phone test build against just dev

- **WHEN** someone runs `GS_TEST_CA=1 just build-android` locally
- **THEN** the debug APK contains `res/raw/gs_test_ca`, so a real phone trusts the `just dev` TLS front without a user CA

#### Scenario: Embedded CA reaches the publish job

- **WHEN** a dev APK that contains `res/raw/gs_test_ca` reaches the `dev-apk` job
- **THEN** `no-test-ca-check` fails the publish

### Requirement: Code health score

`just code-health` SHALL score every tracked Rust, Kotlin, TypeScript and Svelte source file from 10.0 down to 1.0 by one scoring rule configured in one versioned, commented file. Each file SHALL belong to one component (`rust`, `android`, `web`) with its own analyzer and score: ai-health with a pinned version and a per-component profile for Rust, Kotlin and TypeScript; each smell SHALL have exactly one source.

#### Scenario: Complex function

- **WHEN** a Kotlin function has a cyclomatic complexity of 12
- **THEN** the report lists a Complex Method finding with its line, and the file score is below 10.0

#### Scenario: One component only

- **WHEN** a contributor runs `just code-health --component android`
- **THEN** only the Android pipeline runs and the report shows the Android score and its files

#### Scenario: Missing analyzer prerequisite

- **WHEN** uv or the ai-health environment is missing and `just code-health` runs locally
- **THEN** it prints `SKIPPED: code-health needs …` naming the missing piece and its fix (`just setup`), and under `GS_STRICT=1` it fails

### Requirement: Code health per component

Each component SHALL reach a score of 9.5 on its own. A repo total, if reported, SHALL be the mean of all file scores weighted by code lines and SHALL NOT be a gate.

#### Scenario: Healthy component hides nothing

- **WHEN** the `web` component scores 9.8 and the `rust` component 9.1
- **THEN** the report shows both, and `rust` stays below target regardless of the repo total

### Requirement: Code health report

The report SHALL list each file with score and smells (smell, line, value, threshold), the component scores, the repo score and the worst file, as a table by default and as JSON with `--json`; `--changed [base]` and `--staged` SHALL limit it to changed files.

#### Scenario: Agent reads findings

- **WHEN** an agent runs `just code-health --changed --json`
- **THEN** it gets each changed file with score and findings as JSON, plus the component scores and the repo total

### Requirement: Code health gate

`just code-health --check` SHALL fail when a new or changed file not in the ratchet baseline scores below 9.5, when a baseline file scores lower than its entry, or when a component score drops more than 0.01 below its baseline value. It SHALL run in the CI `lint` job.

#### Scenario: New unhealthy file

- **WHEN** a pull request adds a file that scores 9.2
- **THEN** the `lint` job fails and names the file and its findings

#### Scenario: Hotspot gets worse

- **WHEN** a change lowers the score of a baseline file from 4.10 to 3.90
- **THEN** `just code-health --check` fails

### Requirement: Code health ratchet baseline

While a component scores below 9.5, `tools/code-health/baseline.json` SHALL record its file and component scores. Entries SHALL only move up; CI SHALL fail when a pull request lowers an entry.

#### Scenario: Hotspot improves

- **WHEN** a change raises a baseline file from 4.10 to 6.00 without updating the baseline
- **THEN** the check fails and asks for `just code-health --update-baseline`, which raises the entry to 6.00

#### Scenario: Baseline loosened by hand

- **WHEN** a pull request edits `baseline.json` to lower an entry
- **THEN** the `lint` job fails

### Requirement: Code health suppressions

A smell SHALL be suppressed only by the analyzer's suppression comment carrying a reason of at least 10 characters; for ai-health that is `aihealth: disable=<smell> -- <reason>`. A suppression without a reason SHALL fail the lint check.

#### Scenario: Suppression without reason

- **WHEN** a Rust file carries `// aihealth: disable=large_file` without `--` and a reason
- **THEN** `just lint-code` fails and names the file and line

### Requirement: Log canary

Simulation and emulator-gate runs SHALL pair with a known PSK, and CI SHALL fail if that PSK appears in any log in any encoding.

#### Scenario: PSK logged in base64

- **WHEN** a code path logs the PSK encoded as base64
- **THEN** the log canary fails the run

### Requirement: Fuzzing and size budgets

Two cargo-fuzz targets (signaling envelope decode, invite parse) SHALL run nightly, and size budgets SHALL fail CI when the WASM bundle or the APK grows past its limit.

#### Scenario: Parser panic found nightly

- **WHEN** the nightly fuzz run finds an input that panics the envelope decoder
- **THEN** the nightly job fails and the input becomes a regression test
