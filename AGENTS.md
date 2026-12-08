# AGENTS.md — GuardedSleep

> **What is this file?** A tool-agnostic briefing for AI coding agents (Claude Code, Codex, Cline, Aider, Copilot, …) working in this repository. It holds **rules, conventions and links**, not prose. Human onboarding lives in [`README.md`](README.md) and [`CONTRIBUTING.md`](CONTRIBUTING.md).
>
> **Source of truth precedence** (highest first):
>
> 1. [`openspec/specs/`](openspec/specs/) — what the product and toolchain do today (built behaviour, `SHALL` requirements with scenarios). Binding.
> 2. Active changes in [`openspec/changes/`](openspec/changes/) — decided work that is not built yet (prepared wave changes, Android release). Binding for that work once applied.
> 3. This file, then [`docs/backlog.md`](docs/backlog.md) (`PLANNED`, `IDEA`, `DEFERRED`, `REJECTED`).
> 4. [`docs/concept/`](docs/concept/vision.md) and [`docs/technical/`](docs/technical/sw-architecture.md) — non-normative background (vision, personas, failure model, architecture overview, screens).
>
> History: the 21 former ADRs and every archived change are in the [decision archive](openspec/changes/archive/README.md); references such as "ADR-017 §6" resolve there. **If this file disagrees with a spec, the spec wins. File a `chore(docs): sync AGENTS.md` change.**

---

## 1. Project snapshot

- **Product:** GuardedSleep – Privacy Baby Monitor. Open-source, privacy-first, **fully local-capable** (no cloud dependency for media).
- **Names:** npm scope `@guardedsleep/*`, Android app id `org.guardedsleep.app` (alpha: `org.guardedsleep.app.alpha`, dev/debug builds: `org.guardedsleep.app.dev`), Docker images `guardedsleep-*`.
- **Phase:** alpha build-out ([ADR-018](openspec/changes/archive/2026-10-20-adr-018-alpha-milestone-scope-and-trust-features/design.md)). The tooling is **in transition** to ADR-020, implemented in three waves: **wave 1** guardrails and cleanup (done), **wave 2** structure (crates, server, Android modules), **wave 3** web client and quality gates. Items marked "(planned, wave N)" do not exist yet: do not look for them or invent them.
- **Platforms:** native Android (Kotlin + Compose) and a web client (Svelte 5 on the WASM core), both on one Rust core ([ADR-015](openspec/changes/archive/2026-10-21-adr-015-native-clients-with-shared-rust-core/design.md), [ADR-019](openspec/changes/archive/2026-10-20-adr-019-language-repository-and-client-policy/design.md)). iOS, desktop apps and video are deferred (§9).
- **License:** AGPL-3.0-or-later ([`LICENSE`](LICENSE), [ADR-014](openspec/changes/archive/2026-07-07-adr-014-open-source-license-agpl-and-trademark/design.md)); trademark policy in [`docs/legal/trademark.md`](docs/legal/trademark.md).

## 2. Tech stack (target per ADR-020; see §3 for what exists today)

| Area             | Choice                                                                                                                                        |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| Shared core      | **Rust**, sans-IO, edition 2024, `forbid(unsafe_code)`, RustCrypto only. Façades: `ffi` (UniFFI, exact pin) and `wasm` (wasm-bindgen + tsify) |
| Android          | Kotlin + Jetpack Compose, latest stable AGP/Kotlin/Compose, `io.github.webrtc-sdk:android` behind a `MediaEngine` interface                   |
| Web client       | `apps/web`: **Vite 8 + Svelte 5 + vite-plugin-pwa**, TypeScript strict, on the WASM core. **No SvelteKit.** Full client for both roles        |
| Signaling server | **Rust axum** on the sans-IO `relay` crate; built-in STUN; can serve the static web UI (offline PC mode)                                      |
| Protocol types   | Rust core is the source of truth; TypeScript types are generated into `packages/core-wasm`                                                    |
| Tooling          | `just` (entry point), mise (tool pins), lefthook (hooks), Renovate, cargo-deny; Rust tooling where it shares protocol logic                   |
| Tests            | nextest, proptest, insta, golden + negative vectors through every binding; Robolectric/Roborazzi; Vitest; Playwright; emulator gate           |
| Crypto / media   | WebRTC DTLS-SRTP + DataChannel; direction-bound pairing proof (ADR-004 amendment). No custom transport crypto                                 |

**Gone:** the legacy SvelteKit + Capacitor web client, `docker/android-build` (the Capacitor image) and the hand-written `packages/protocol`; do not look for them or recreate them.

## 3. Repository map

```
crates/
  guardedsleep-core/    Rust sans-IO core (protocol v3, pairing, Link/Attempt); vectors + traces      [exists; short name `core`]
  guardedsleep-sim/     Host simulation (gs-scenario), trace recording                                [exists; short name `sim`]
  i18n-gen/ , uniffi-bindgen/                                                                         [exist]
  public-lists/         Validator and generator for data/*.json (the STUN allowlist and the project server) -> web module, Kotlin [exists]
  guardedsleep-ffi/     UniFFI façade (libguardedsleep_ffi.so, Kotlin bindings); api.txt snapshot      [exists; short name `ffi`]
  guardedsleep-wasm/    wasm-bindgen + tsify façade for the web client; api.txt snapshot                [exists; short name `wasm`]
  guardedsleep-relay/   Sans-IO signaling relay: rooms, limits, LAN admission                          [exists]
  guardedsleep-server/  Rust signaling server (axum), built-in STUN, optional local web UI            [exists]
apps/
  android/              Native client (Kotlin + Compose); modules app, ui-contract, platform, core-bindings [exists; build-logic holds the Gradle conventions]
  web/                  Vite 8 + Svelte 5 web client (PWA)                                             [exists]
  site/                 Project website (Astro + Starlight, static, no third-party requests); copy in `src`, not `locales/` [exists]
  e2e/                  Playwright browser E2E
packages/
  core-wasm/            WASM build of the core + generated TS types
data/                   Curated STUN servers (stun-servers.json) and the project server (project-server.json); `just lint` checks them
locales/                UI copy catalogue (en master), 20 locales plus critical.json and endonyms.json (§5.2a)
docker/                 signaling-server, web, stack, android-native-build, android-emulator
scripts/                core-build.sh, cargo.sh, poc/ (emulator gate), lint-ui-literals.sh, …
docs/                   backlog.md, ci-gates.md, concept, technical (reference only), roles, reviews, contributing, legal
openspec/               OpenSpec: config.yaml, specs/ (current behaviour), changes/ (prepared work), changes/archive/ (history incl. ADRs), §6
                        docs/ci-gates.md (one row per CI job, runbooks, last-catch dates)
mise.toml, mise.lock, rust-toolchain.toml, lefthook.yml, renovate.json, justfile
```

Per-package `AGENTS.md` files may exist later; they inherit this file and document only deltas.

## 4. Commands

**`just` is the single entry point**, with the fixed vocabulary `setup fmt lint test gen build e2e gate ci` (sub-recipes such as `fmt-check`, `lint-text`, `build-android` are allowed). Recipes call the native tools and never re-implement them; `just ci` gives the same verdict as CI (lint + test + build + e2e; the PR title check and the emulator gate are CI-only). Check `just --list`.

- Tasks needing Docker, KVM, the Android SDK or Playwright browsers print `SKIPPED: <task> needs <x>` and exit 0. A SKIPPED is not a pass. CI sets `GS_STRICT=1`, which turns every skip into a failure.
- `just test` builds no Android ABI (host Rust, wasm, Vitest, Android JVM tests against the host build of the core). Cross-compiled ABIs belong to `just build-android`, `just gate` and release builds.
- The core graph checks (`just deny`, dependency count) run on the all-features graph of `guardedsleep-core`. `just lint` also diffs the binding surface (`just api-check`; regenerate with `just api-snapshot` after an intended change): `crates/guardedsleep-{ffi,wasm}/api.txt` and `packages/core-wasm/api/core.d.ts`, using the nightly pinned in `tools/nightly/rust-toolchain.toml`. Only the façades may allow `unsafe`; the core forbids it and carries no binding attributes (its optional `tsify` feature is enabled by `guardedsleep-wasm` alone).

| Task                       | Command                                                                                                                                                                                                  |
| -------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Setup (tools, deps, hooks) | `just setup` (mise, rustup toolchain, `pnpm install --frozen-lockfile`, lefthook)                                                                                                                        |
| Format                     | `just fmt` · `just fmt-check`                                                                                                                                                                            |
| Lint                       | `just lint` (= `lint-text` + `lint-workflows` + `lint-code`; clippy runs with `--all-features`, plus `cargo check` for `aarch64-apple-ios`)                                                              |
| Test                       | `just test` (cargo workspace, WASM conformance, Vitest, Android JVM tests) · `just test-android [module Class…]` · `scripts/cargo.sh test -p guardedsleep-sim` (host simulation)                         |
| Generate                   | `just gen` (i18n output) · `scripts/core-build.sh host` (host core library + Kotlin bindings) · `scripts/core-build.sh wasm`                                                                             |
| Build                      | `just build` (web + Android) · `just build-web` · `just build-site` (website, `apps/site/dist`) · `just build-android` · `just verify-android` (adds JVM tests and Roborazzi)                            |
| Install on phones          | `just install-android` (local debug APK on all USB/Wi-Fi adb phones; `GS_DEVICES`, `--build`, `--no-launch`)                                                                                             |
| Browser E2E                | `just e2e` (Playwright; starts `just dev`)                                                                                                                                                               |
| Emulator gate (KVM)        | `just gate` (`DOZE_MINUTES=2 just gate` for a quick run; run `just build-android` first; Maestro asserts the UI in AC-1/3/4 and drives the AC-12 pairing journey; `GATE_ONLY=ui` runs the journey alone) |
| Local dev                  | `just dev` (Vite 5173 + Rust signaling server 8787 + TLS front 8788) · `just dev-site` (website, 4321)                                                                                                   |
| Docker stack               | `just stack-lan` · `just stack-up`                                                                                                                                                                       |
| Supply chain, secrets      | `just deny` · `just secrets` · `just audit`                                                                                                                                                              |
| Code health                | `just code-health [--component c] [--json] [--changed [base] \| --staged]` (ai-health score per scanned path; the gate runs inside `just lint-code`)                                                     |
| Server smoke test          | `just smoke` (built `guardedsleep-server` binary, hello + signal relay over a WebSocket)                                                                                                                 |
| Check prerequisites        | `just doctor` (informational: mise tools, rustup, Docker, uv, Playwright, KVM, hooks, with a fix per missing item) · `just ci` ends with the list of SKIPPED tasks                                       |
| Delta tests                | `just test-affected [base]` (tests for the changed paths only; `node scripts/lib/affected.mjs --dry-run` shows the plan)                                                                                 |
| Spec check                 | `just spec-check` (every scenario of a `spec-by-example` change has a test marked `spec: <capability>/<slug>`; runs in `just lint-text`)                                                                 |
| Mutation testing           | `just mutants [base]` (local only: cargo-mutants on the changed Rust, zero survivors in core/relay unless listed in `tools/mutants/equivalent.toml`; PIT report for `:platform`)                         |

Before a commit lefthook runs Prettier, cargo fmt, typos, hygiene and Betterleaks on staged files; CI re-runs everything. Never bypass hooks; re-run `just lint` manually before declaring "done".

## 5. Coding conventions

### 5.1 Layers (DECIDED, ADR-015, ADR-019, ADR-020)

Imports flow **only downward**:

```
UI         Compose (apps/android …/ui) · Svelte components (apps/web)
  ↓
State      StateFlow models (UiContract.kt) · Svelte stores of the same shape
  ↓
Platform   Kotlin service/media/signaling · browser link driver — all I/O lives here
  ↓
Bindings   UniFFI (ffi) · wasm-bindgen (wasm)
  ↓
Core       Rust, sans-IO (core, relay): no I/O, threads or clocks; emits message keys, never prose
```

- **Android:** `ui-contract` is the port between State and Platform: `platform` implements `AppController` and emits contract models, `app` only consumes them; `ui-contract` depends on neither.
- **Safety logic lives once, in the Rust core** (pairing, link supervision, escalation, noise gate, validation). Platform reconnect loops or timer-based alarms are bugs.
- **Protocol shapes come from the Rust core.** Never hand-edit a second schema.
- **UI renders contract models only** (`UiContract.kt`; web stores mirror it). UI code never imports UniFFI/WASM types. In Android only `platform` may depend on `core-bindings`; `app` reaches platform components through `ui-contract` models and the wiring interfaces.
- **`relay` is shared** by the server and the Android LAN listener; the platform owns the sockets.
- **cargo-deny** bans tokio, mio, getrandom and socket crates from the `core` and `relay` graphs. This keeps them sans-IO: do not work around it. Binding attributes never appear in `core`.
- **No SvelteKit:** `$app/*` and `+page` files do not exist in `apps/web`. Capacitor was removed in wave 1.
- Cross-cutting new modules → propose an OpenSpec change first (`/openspec-propose`).

### 5.2 Style and tooling rules

- `.editorconfig`: LF, UTF-8, 2 spaces. Prettier `printWidth: 100`, `proseWrap: preserve`; no per-file overrides. Filenames `kebab-case.ts`/`.svelte` for modules, `PascalCase.svelte` for components. Named exports (default only for Svelte components). Comments explain **why**, not what.
- **Pins live in one place each:** `rust-toolchain.toml` (exact stable), `mise.toml` + `mise.lock` (node, pnpm 11, java, just, lefthook, typos, ktfmt, …), Gradle version catalog + wrapper. **Do not align the nightly** (`tools/nightly/rust-toolchain.toml`, the one pin for cargo-fuzz and `cargo public-api`) **with the main pin.** pnpm comes from mise; no corepack.
- **Every version-specific config setting carries a comment with a doc link** (settings go stale, e.g. pnpm 11 `allowBuilds`).
- **Commit nothing generated** (bindings, generated TS, i18n output). API-surface snapshots (`cargo public-api` on `ffi`/`wasm`, the generated `.d.ts`) are committed instead; CI generates twice and compares hashes.
- **Never hand-edit screenshot baselines.** They are recorded only in the pinned build image.
- `svelte-ignore` and `@ts-expect-error` need an inline reason. No `@ts-ignore`, no `any` in production code, no ESLint/Biome (Prettier + `svelte-check --fail-on-warnings`).
- **Commit messages:** Conventional Commits are checked on the **PR title only**, in CI. There is no local commit-msg hook. Commits that reach `main` by rebase (§8) carry Conventional subjects too.
- **Dependencies:** Renovate (weekly, grouped, `minimumReleaseAge` 3 days; UniFFI and wasm-bindgen get own PRs; no automerge for runtime/crypto deps). Never invent versions; add via the package manager. Justify new dependencies in the PR. Do not silence audit findings.
- **Tooling pause until 2027-01-04:** add no new CI jobs, gates, skills or process rules; fixing existing tooling and finishing `speed-up-ci` are fine.
- **CI jobs:** every CI job has a row with runbook and last-catch date in `docs/ci-gates.md`; do not add a job without one (a check inside a job is named in that job's row).

### 5.2a Human language and i18n (ADR-021)

- Repository language is **English**: docs, comments, identifiers, hard-coded strings in source.
- **All user-visible copy lives only in `locales/*.json`** (en master) and is generated by `crates/i18n-gen` into Android resources and a typed web module. Never write literals in UI code or paste translations into source; the literal lint enforces it.
- **Project website copy** lives in `apps/site` (landing fragments, MDX, `src/i18n`), not in `locales/*.json`, and the UI-literal lint does not scan `apps/site` (`add-project-website` design D4). Site translations are AI-generated and marked as such on the page.
- **Locale set:** about 20 AI-translated locales (en, de, fr, es, it, pt, nl, pl, sv, da, cs, ro, zh-Hans, ja, ko, hi, ar, tr, uk, id). **Adding locales is allowed** the same way, without a policy change.
- **Critical-key completeness:** a locale is generated only if every key tagged `critical` (alerts, link loss, connection, safety) is present, so alarms are never mixed-language. Other keys may fall back to English.
- Each non-English value carries a `machineTranslated` or `reviewed` marker. Review improves a locale; it does not gate shipping. Keep placeholders and plural categories intact; the generator validates them.
- Spellcheck: `typos` (English), CSpell for non-English catalogues. Maestro flows (`apps/android/maestro`, run by the gate; Maestro is pinned in `mise.toml` and runs in CI in the gate job only: T0, owner 2026-11-14, `gate-ui-journeys`) and Playwright select by stable ids, never by copy text.

### 5.3 Language rules

- **Rust:** `cargo fmt`, `clippy -D warnings`; `unwrap_used`, `expect_used`, `panic`, `indexing_slicing` are denied in parser modules; no `unsafe` outside generated FFI glue; every module has unit tests; behaviour changes update vectors/traces (bless, review the diff by hand).
- **Kotlin:** official style (ktfmt), no `!!` in production code, I/O off the main thread, stable `testTag` ids (snake_case, shared with the web), manual constructor DI.
- **TypeScript:** strict mode; Svelte 5 runes; focus moves to the screen heading on route change.
- **Safety colours (Kotlin and TypeScript):** alerts, connection stages from level 1, warning banners and safety chips take colours only from `SafetyColors` / `--safety-*`, never from the colour scheme or night mode (`ui-appearance`).

### 5.4 Tests

- Next to the code: cargo test/nextest (+ proptest, insta, `guardedsleep-sim` scenarios), JUnit/Robolectric/Roborazzi, Vitest (logic only), Playwright with axe.
- Device behaviour (Doze, FGS, alerts, recovery) is proven by the emulator gate before hardware tests. A test that flakes twice in seven days is quarantined with an issue.

### 5.5 Code health

- Run `just code-health --changed` before every commit; `just lint-code` fails on any degraded file or on a project score that drops by more than 0.01 against the merge base. **Fix the smell instead of suppressing it.**
- Suppressions only file-wide, `aihealth: disable=<smell> -- <reason>` (at least 10 characters; without the `--` ai-health ignores them silently). Never remove or weaken type annotations (no `any`, no dropped types), add cosmetic type aliases or move code into other files only to get under a check's minimum (for example fewer than 10 typed parameters); fix it with a parameter object, newtype or struct, or keep the finding with a reasoned file-wide suppression. Goal is score 10, the floor per component is 9.5. Details and fixes per smell: [`docs/contributing/code-health.md`](docs/contributing/code-health.md).

## 6. Documentation and decision conventions

- **Specs and changes (OpenSpec):** every behaviour, scope, security-model or architecture change is an OpenSpec change: `/openspec-propose` (proposal, design, delta specs, tasks) → review → `/openspec-apply-change` → `/openspec-archive-change`, which merges the deltas into `openspec/specs/`. Specs describe what is **built**; decided but unbuilt work lives in a change. Tooling-only changes set `skip_specs: true`. **Light track:** a bug fix, UX or copy fix or small UI change that leaves the core safety logic (§5.1), the security model and the architecture alone goes straight to a PR with a test: no change, no example map, no role review; edit a spec scenario that describes the old behaviour in the same PR. New changes use the schema `spec-by-example`: an `example-map.md` of owner-confirmed examples (skill `example-mapping`) comes before the specs, and the tasks are vertical slices driven red → green (skill `atdd`); details in [`docs/contributing/spec-by-example.md`](docs/contributing/spec-by-example.md). `openspec validate --all --strict` runs in `just lint-text`. Files under `.agents/skills/openspec*` (linked from `.claude/skills/openspec*`) are generated by `openspec update`, never hand-edited; OpenSpec 2 ships skills only (no `/opsx:*` command files), and `/openspec` routes a plain-words request to the right skill. OpenSpec detects tools by their existing skill directories, so with no `.cursor/` (or other tool dir) only the Claude links are generated.
- **Design and rejected options:** a change's `design.md` lists options as Pros / Cons / Recommendation and keeps rejected options under "Discarded alternatives"; never delete them (archived changes keep them).
- **WIP limit:** at most three changes are in progress at once; the user picks them, listed under "In progress" in [`docs/backlog.md`](docs/backlog.md). A new idea goes to the backlog as `IDEA`; it becomes a change when the user picks it up or one of the three is archived.
- **Backlog and STATUS tags:** [`docs/backlog.md`](docs/backlog.md) holds `PLANNED` (decided, not started, with a target), `IDEA`, `DEFERRED` (reason + target phase) and `REJECTED` (reason) items by capability. User ideas go there as `IDEA`; assign no phase unless the user decides one. Picking an item up means proposing a change and deleting the item. `docs/concept/` and `docs/technical/` keep their STATUS tags but are reference only.
- **Decide, then report:** apply your recommendation and say what you decided and why. Ask the user only on a genuine trade-off, where the answer depends on their preference (priority, scope, UX taste, security model, cost); then use a checklist with Pros / Cons / Recommendation ([details](docs/contributing/decisions-and-roles.md)).
- **Role coordination** ([`docs/roles/`](docs/roles/README.md), [details](docs/contributing/decisions-and-roles.md)): for non-trivial work act as Coordinator. New feature: Product Owner + Technical Architect (+ Security/Privacy for security, + UX for user-facing). Architecture decision: Technical Architect + Security Architect. MVP scoping: Product Owner + Critical Reviewer. **Critical Review Gate:** if a role's output changes architecture, scope, security model, a prior decision or a core concept, the Critical Reviewer is mandatory and the originator answers every `CRITICAL`/`IMPORTANT` finding. One review round per change; a second only while a `CRITICAL` finding is open. Unresolved disagreements go to the user as an options checklist ([format](docs/contributing/decisions-and-roles.md#presenting-options)); the user has final authority. Agents without sub-agents list the role perspectives they applied in the PR description.

## 7. Privacy and security guardrails (NON-NEGOTIABLE)

1. **No third-party services in the media or alert path.** Media, alerts and heartbeats never transit a third party. They may transit only an encrypted TURN: one the user entered, or the TURN that a signaling server of the pairing hands out on its own host (by default the project server `gs.mydata.rocks`), with short-lived credentials. Signaling goes only to the pairing's own mailboxes (the project server, own relays, the LAN listener), only as sealed envelopes, so operators see only the items in "Relay-visible data"; each device discloses the project server and has an off switch for it. STUN goes only to those signaling hosts or to hosts in `data/stun-servers.json`, enforced by lint. The project server logs no client IP addresses (signaling server, reverse proxy and TURN). (Owner, 2026-11-02; being built in `alpha-connection-model`.)
2. **No cleartext PSKs or pairing material on disk.** Native: hardware-backed key (Android Keystore/StrongBox). Web: memory only, never `localStorage`, `sessionStorage`, IndexedDB or the Cache API (enforced by the storage tests in `apps/web/src/lib/platform/web-controller.test.ts` and `apps/e2e/tests/21-web-pairing-storage.spec.ts`). Never in Intents, Bundles, URLs or logs.
3. **No custom transport crypto:** media and DataChannel use DTLS-SRTP/DTLS. HKDF-SHA256 with one info string per purpose derives every key from the PSK (the pin subkeys from the parent secret), except the v3 pairing proof, which keys HMAC with the PSK itself (`specs/pairing`). HMAC-SHA256 only for the pairing, parent and baby proofs, the pin tags and admission. XChaCha20-Poly1305 only for the signaling envelope, with 192-bit nonces from the in-core CSPRNG seeded freshly by the platform at every start; a nonce never repeats under a key. HMAC-SHA1 only in the signaling server, to issue coturn REST credentials (coturn's format), never in the core or the clients. Secret types use `secrecy`/`zeroize`.
4. **Validate all signaling payloads**; the server treats every message as untrusted. Room ids are HKDF-derived, never reversible to the PSK.
5. **No telemetry, crash reporting or analytics** without an OpenSpec change and an opt-in UX.
6. **No raw PII in logs** (IPs, device names, fingerprints). The server logs no IPs by default. The **log-canary test** (simulation and gate runs pair with a known PSK; CI fails if it appears in any log in any encoding) must pass: `crates/guardedsleep-sim/src/canary.rs` in every simulation scenario, `scripts/poc/canary-scan.sh` in the emulator gate.
7. **No new `*.key`, `*.pem`, `.env`, `credentials.json`**; never commit signing keys. The direct-distribution APK key is generated offline and never stored in CI.
8. **LAN listener rules (ADR-021 §1, phone and PC):** bind only while a session is active; the browser talks only to its own local binary over loopback (UI and loopback API bind to `127.0.0.1`/`::1`, `Origin` and `Host` are checked), only the LAN signaling port binds to the LAN; admit a joiner only after a nonce challenge (relay sends a fresh nonce, joiner answers `HMAC(HKDF(PSK, "guardedsleep relay admission v1"), nonce ‖ direction ‖ room id)`, built in `guardedsleep-relay`; `add-offline-lan` drops the room id on LAN relays, `gs-relay-admit/2`); close unauthenticated sockets within 5 s; never advertise anything derived from the PSK; Android cleartext: the network security config is permissive in every build type, because it cannot express address ranges, and every socket and HTTP client comes from one guarded connection factory (`GuardedConnections`) whose check admits `ws://` only toward RFC 1918 and ULA literal addresses (`ConnectionFactoryGuardTest` fails on direct construction). LAN signaling is an untrusted relay: end-to-end security comes from the pairing proof and DTLS fingerprint binding. **Loopback bridge** (`ws://localhost/lan-bridge`, local mode, loopback listener only, behind the same `Host`/`Origin` checks and the per-run page token (`add-offline-lan`, owner 2026-12-07: a `SameSite=Strict; HttpOnly` cookie handed out once to the first UI navigation; the whole loopback API answers 403 without it); the PC parent's way to a LAN listener): the first frame `{"type":"target","host","port"}` names the one target; only RFC 1918 or ULA IP literals (no names, link-local, loopback or IPv4-mapped forms) on the configured LAN port or the phone's fallback port 8789; it holds no key (admission runs end to end in WASM), closes unless the target sends a valid `challenge` within 3 s, closes on a second `target` frame, allows at most 4 sockets and the relay's frame limit, and logs no address.
9. **Supply chain:** cargo-deny (advisories, AGPL-compatible licences, crates.io only), dependency-count guard on `core`, `pnpm audit`, SHA-pinned Actions with `permissions: {}`. Release-APK assertions: no trackers, expected permissions, backup exclusion, `debuggable=false`.

## 8. Git, PRs and releases

- **Conventional Commits** are enforced on the **PR title** in CI (types: `build`, `chore`, `ci`, `docs`, `feat`, `fix`, `perf`, `refactor`, `revert`, `security`, `style`, `test`). Breaking changes: `<type>!:` plus a `BREAKING CHANGE: <description>` footer in the PR description.
- **Integration into `main`:** a branch arrives either with a **clean history** (linear, no merge commits, every commit Conventional, self-contained and green on its own, no fixup noise; tidy it with a rebase first) through **Rebase and merge**, or through **Squash and merge** (the PR title becomes the subject). No merge commits on `main`; the one exception was the wave 1–3 integration (owner, 2026-11-02), which kept its history unchanged.
- **Branch protection on `main`** is configured (ruleset): required `ci-ok` status check, linear history, force pushes and deletion blocked, and merge commits are disabled in the repository settings. Agents still read `ci-ok` before they ask to merge. **No required reviews, no signed-commit requirement, no separate agent identity** (ADR-020 §9). Target `main`; never push to it directly, never force-push, never `--no-verify`, never `git config` in an agent run.
- **Releases (ADR-020 §10):** at alpha, a **manual `android-v*` tag**; `versionCode` of release builds is derived from `versionName` in `version.properties`, never edited by hand; dev (debug) builds derive version and code from the commit (committer time and hash) and are published to the dev F-Droid repository (`add-dev-fdroid-repo`). The `pages` workflow owns the whole GitHub Pages site and assembles the dev F-Droid repository (the artifact `dev-fdroid-repo` that `android-native` uploads) and the project website into every deploy; no other workflow deploys Pages. Release Please is **T1** (beta) with components `app` (one product version for Android and web), `server` and `core`. Do not edit released sections of `CHANGELOG.md`; only `## [Unreleased]`. The old npm-centric components (protocol, signaling-server, mobile) are gone.
- **Images** ([ADR-008](openspec/changes/archive/2026-05-13-adr-008-container-image-build-and-distribution/design.md), amended by ADR-020): `guardedsleep-signaling` and `guardedsleep-web` on GHCR, built on native amd64 and arm64 runners (no QEMU); `:dev` for every `main` push.
- **PR checklist:** Conventional title; lint/test green via `just ci`; `openspec validate` green; behaviour, architecture, scope or security changes go through an OpenSpec change (link it in the PR).

## 9. Not-yet-implemented features — agent guardrails

Off-limits unless the task explicitly references the matching OpenSpec change or backlog item:

| Feature                                        | Status                                                                                                      | Agent rule                                                                                                                                                                                                                                                                                                                        |
| ---------------------------------------------- | ----------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| In-app App-Lock (PIN / biometrics)             | `DEFERRED` Phase 2 (ADR-001)                                                                                | MVP relies on OS screen lock.                                                                                                                                                                                                                                                                                                     |
| iOS build                                      | `DEFERRED` Phase 2                                                                                          | No Swift/Xcode code until the iOS gate; only the `cargo check --target aarch64-apple-ios` CI check.                                                                                                                                                                                                                               |
| Talk-back (parent → baby audio)                | `DECIDED`, alpha (`add-talk-back`, owner 2026-11-11)                                                        | Half duplex push-to-talk over a trusted, pinned link only; the core decides and the baby enforces limits (30 s, cooldown, budget, lease, loudness cap). No full duplex, no parent-side volume, no recording.                                                                                                                      |
| Multi-parent (>1 parent device)                | `DECIDED`, alpha (`multi-parent-pairings` and follow-ups, owner 2026-12-06)                                 | Built: an Android baby serves 2 connected parent links through separate pairings (one per parent device, at most 2 stored), one core `BabyHub` with shared noise gate, claim and grace rules; the web baby stays single. The saved count (5) and the places rules come in `manage-saved-connections` and `baby-hub-five-parents`. |
| Application-level E2E layer (HKDF)             | `DEFERRED` Phase 2 (ADR-004)                                                                                | DTLS + fingerprint binding is the baseline.                                                                                                                                                                                                                                                                                       |
| Key rotation                                   | `DEFERRED` Phase 2                                                                                          | Pairing key valid until manual re-pair.                                                                                                                                                                                                                                                                                           |
| Offline LAN                                    | Built, alpha (`specs/offline-lan`; `add-offline-lan` archived 2026-12-08; device proof in hardware Round 6) | Topologies: Android↔Android (embedded listener) and Android↔PC via local PC mode (server binary on `http://localhost`). PC↔PC offline (second-PC forwarding) is `IDEA`. HTTPS web ↔ phone listener is `REJECTED`; Chrome Local Network Access is `IDEA`.                                                                          |
| LAN ↔ Internet automatic handoff               | `DECIDED`, alpha (`alpha-connection-model`)                                                                 | No mode switch: the core uses all mailboxes in parallel. Do not build platform-side failover.                                                                                                                                                                                                                                     |
| Project signaling server and TURN              | `DECIDED`, alpha (`alpha-connection-model`, owner 2026-11-02)                                               | One project server (`gs.mydata.rocks`) is the default mailbox; its TURN only on the signaling host, credentials ≤ 10 min issued by the server into two-member rooms; never a static TURN credential in a binary.                                                                                                                  |
| Nostr / public relay mailboxes                 | `REJECTED` (owner, 2026-11-02)                                                                              | Removed by `alpha-connection-model` group 8; do not re-add. A user-entered Nostr relay is an `IDEA` in the backlog.                                                                                                                                                                                                               |
| Remote pairing (invite code)                   | `DEFERRED` Phase 2                                                                                          | MVP requires a physical QR scan.                                                                                                                                                                                                                                                                                                  |
| i18n                                           | `DECIDED` (ADR-021): about 20 AI-translated locales, en master                                              | See §5.2a. Adding locales is allowed through the catalogue and generator only.                                                                                                                                                                                                                                                    |
| Distribution                                   | Play + GitHub APK at alpha; IzzyOnDroid at beta; **F-Droid main `DEFERRED`**                                | No promise of F-Droid main (prebuilt libwebrtc and JNA); say "via IzzyOnDroid".                                                                                                                                                                                                                                                   |
| cargo-vet, SBOM/attest/cosign, CodeQL, Weblate | T1 (beta)                                                                                                   | Not before beta. (Project TURN: see the row above.)                                                                                                                                                                                                                                                                               |
| Style Dictionary, OSS-Fuzz, sccache in CI      | T2 (local sccache is T0)                                                                                    | Not before 1.0.                                                                                                                                                                                                                                                                                                                   |
| Video monitoring                               | Continuous feed `REJECTED`; video on alert `IDEA`, later (owner, 2026-12-05)                                | Audio only today (`docs/concept/why-guardedsleep.md`). Never a continuous picture; video only as part of an alert, if decided. Local camera motion sensing is an `IDEA`. No camera code before a change decides it.                                                                                                               |
| On-device AI / sound categorization            | `IDEA` Phase 3+; dev-build spike `spike-sound-classification` (owner 2026-12-05)                            | Only in that spike: `tract` models in `guardedsleep-sound`, debug builds only, shadow mode, never changes an alert; no TFLite; nothing in alpha/release.                                                                                                                                                                          |
| Desktop installable client (Tauri/Electron)    | `IDEA`                                                                                                      | PWA + local PC mode is the desktop story.                                                                                                                                                                                                                                                                                         |
| Audio sensitivity calibration / sleep log      | `DEFERRED` Phase 2                                                                                          | Out of MVP.                                                                                                                                                                                                                                                                                                                       |
| White noise / lullaby playback                 | `REJECTED`                                                                                                  | Permanently out of scope.                                                                                                                                                                                                                                                                                                         |
| Signaling rate limits beyond ADR-020 §6        | `IDEA`                                                                                                      | Design first as an OpenSpec change (backlog: `signaling-relay`).                                                                                                                                                                                                                                                                  |
| Telemetry / crash reporting                    | not in docs                                                                                                 | Requires an OpenSpec change + opt-in UX.                                                                                                                                                                                                                                                                                          |

When in doubt, read the matching spec in `openspec/specs/` and the backlog entry, and ask instead of inventing.

## 10. Tips for agents

- **Read before you write.** Open the relevant spec, change (or its archived design) and module first; matching the layer matters more than matching surface syntax.
- **Tasks print SKIPPED** without Docker/KVM; a SKIPPED is not a pass. Say so in your report.
- **Never invent dependency versions**; query the registry or lockfile.
- **Model routing (plan strong, implement cheap):** the session model does planning, architecture, OpenSpec proposals, role reviews and final verification. **Implementation is delegated** to the `implementer` sub-agent ([`.claude/agents/implementer.md`](.claude/agents/implementer.md), Sonnet); this rule is the user's standing request to spawn it. Hand over a self-contained brief (goal, files, layer rules, acceptance checks); the planner reviews the diff and runs lint/tests. In a slice the implementer stops after the red acceptance test; the planner reads its failure output and confirms solid red before the implementation starts. A guard test (a backfilled scenario for built behaviour) needs no red stop; only a failing one does. Nobody waits on a check that only confirms green: lint, full tests and `just mutants` run once per change in the background while work goes on, and CI judges the push. Exceptions: trivial one-line edits and docs/ADR wording stay with the planner.
- **Cleanup pass (per task):** after implementation and green checks, before the final commit/PR, the planner runs [`refactor-scout`](.claude/agents/refactor-scout.md) in diff mode against `origin/main`; accepted findings go to the `implementer`, then re-run checks. Once per task; skip for docs-only, config-only or diffs under ~50 changed code lines.
- **Refactor sweep (on request only; the weekly schedule is off since 2026-12-07):** the [`refactor-sweep`](.claude/skills/refactor-sweep/SKILL.md) procedure: the scout proposes up to 5 behavior-preserving improvements, the planner triages, the `implementer` works each in its own worktree off `origin/main`, the planner verifies and opens one **draft PR** per finding (label `refactor-sweep`, max 3 open). Needs-an-ADR items are reported, not implemented. Sweeps never merge or push to `main`.
- **Installed skills (`.claude/skills`, from skills.sh, pinned in `skills-lock.json`):** repository rules win over skill advice: tools come from mise/`just` (no `cargo install`, no raw `./gradlew`), UI tests select by stable `testTag`/test ids, no new dependencies without the PR justification (§5.2). Use `writing-for-agents` when writing or editing a skill, an agent file or this file, and run the skill's `evals/` pressure scenarios with fresh subagents after changing it (`docs/contributing/spec-by-example.md`); `/grill-me` runs a decision interview (rounds of numbered questions, each with a recommended answer).
- **One session per change:** start a fresh session for each change instead of continuing a long one; it keeps the context below compaction. Subagents report in at most 30 lines and write longer output to a file.
- **Cross-IDE etiquette:** tool-specific files complement, never replace, this file; mirror their intent here.

### 10.1 Machine load and parallel agents

Load comes from what an agent runs, not from how many agents run. Budgets are per machine and derived, never hard-coded here.

- **Slot pools:** defaults are `GS_MEDIUM_SLOTS=2` and `GS_HEAVY_SLOTS=1` (a machine of about 8 cores and 15 GB). Override them with those environment variables, for example `GS_MEDIUM_SLOTS=1` below 8 cores or 12 GB (details: [`docs/contributing/development.md`](docs/contributing/development.md), "Load slots").
- **Weight classes:**
  - _light_: reading, reviews, docs, OpenSpec artifacts, small edits checked with targeted commands (no full builds);
  - _medium_: building or testing one area, `just test`, `just lint`, `just build`;
  - _heavy_: `just gate` (emulators), `just e2e`, Docker image builds, full Android ABI builds.
- **Slots enforce it:** medium and heavy recipes run through `scripts/lib/slot.sh <class>`, a machine-wide `flock` semaphore in `/tmp` shared by all worktrees and sessions. Without a free slot a job waits (bounded by `GS_SLOT_WAIT`, default 3600 s) instead of overloading the machine. Slots are re-entrant for nested recipes.
- **Coordinator rule:** start light agents freely (practical limit about 6, set by coordination effort, not by the machine). Start at most `GS_MEDIUM_SLOTS` agents that build or test at the same time; heavy phases queue on their own. Prefer one agent per large work package over splitting it into agents that rebuild the same tree.
- **Targeted checks per step, full checks once:** while iterating run only what the step touches: `just test-android <module> <Class>…` (e.g. `just test-android platform MissedAlertTest`), `scripts/cargo.sh test -p <crate>`, one Vitest file, or `just test-affected`. Run a full suite at most at the start of a slice (baseline), after a change that crosses modules (core events, `ui-contract`, i18n keys) and once after the last edit; never run the same full suite again on an unchanged module list. Most red PRs (6 of 11, PRs 123–151) came from a stale base or a broken `main`, not from code a local full run would have caught (2 of 11).
- **Before the PR, after the last edit:** `git fetch && git rebase origin/main`, then `just test-affected`, `just lint-code`, `just fmt-check` and `just spec-check`; leave the rest to CI, which tests the merge with current `main` (`pull_request` checks out `refs/pull/N/merge`). If `main` itself is red, say so in the PR instead of waiting. Rebase again before `gh pr create` if `main` moved.
- **Do not wait on CI or a full run to start the next step:** open the PR, start the next slice at once and slot fixes in when Auto-fix reports them; stop only when a failure is in the code the next step builds on.
- **Shared caches:** the build-image scripts share the Cargo registry, the Gradle home and `~/.m2` (the android-all jars Robolectric downloads; without it Maven Central rate-limits repeated downloads with HTTP 429) across worktrees (`${GS_SHARED_CACHE:-$HOME/.cache/guardedsleep}`); container Gradle runs take turns on the shared Gradle home (a machine-wide flock in `scripts/gradle.sh`, because Gradle's own locks fail across containers); each worktree keeps its own `target/`: host cargo builds into `target/`, container builds of the Android chain and the determinism check into `target/container`. Local container builds also share a size-capped sccache (`GS_SCCACHE_SIZE`, default 10G; `GS_SCCACHE=0` turns it off), so a new worktree reuses compiled dependencies; it is off in CI and for the generate-twice check. The first build in a new worktree is still cold (several minutes); that is expected, not a hang.

### 10.2 Commands that must finish

- **Every long command gets a deadline:** wrap it in `timeout N`, below the tool limit (10 min for a foreground call). Longer runs go to the background and the harness completion notice is the only signal.
- **Never write polling loops** (`until …; do sleep …; done`, `while ! …`) and never use `pgrep -f <pattern>` as a wait condition: the pattern matches the polling shell's own command line, so the loop never ends. A PreToolUse hook (`scripts/lib/claude-no-poll-hook.mjs`) blocks these patterns and `tail -f`. A waited-for output file also stays empty forever when its producer was killed (for example by a rate limit).
- **Leave nothing running:** servers start only with a trap that stops them (Playwright manages `just dev` itself); the gate stops its emulator containers. Before reporting, an agent checks that no process or container it started is still running. `just reap` lists leftovers (dev servers, stuck shells, project containers) and `just reap --stop` stops them. In Claude Code a Stop/SubagentStop hook (`.claude/settings.json`) runs the listing after every turn and shows leftovers to the user; it never stops anything. Finished agent worktrees: `just reap --worktrees` lists the ones that are clean and contained in a pushed branch; remove them with `git worktree remove` (never forced).
- **Report progress through commits:** commit after each step so a stalled or cut-off agent loses nothing, and the coordinator can check progress with `git log` instead of waiting blind.
- **Deadlines start after the slot:** set `GS_RUN_TIMEOUT` instead of an outer `timeout` for medium/heavy recipes; `slot.sh` starts it once the slot is held, while `GS_SLOT_WAIT` bounds the queue; the exit statuses (a busy machine is not a test failure) are in `docs/contributing/development.md`. Foreground: `GS_SLOT_WAIT=60 GS_RUN_TIMEOUT=480 just test`; background: a long `GS_RUN_TIMEOUT` and no outer `timeout`. An outer `timeout` still counts slot waits.

### 10.3 Agent worktrees, interruptions and hooks

- **Where:** parallel agents work in `.worktrees/<branch-slug>` (git-ignored), one branch each off `main` (or off the parent branch when stacked), and come back through a PR (§8).
- **Rebase first:** agent worktrees can start from an old base. The first command in every worktree is `git rebase origin/main` (or merge the parent branch when stacked); the brief names the expected `git log -1`.
- **Interrupted agents:** usage limits cut agents off mid-run. Commits survive, uncommitted edits stay in the worktree. Before resuming, check `git -C <worktree> status` and `just reap`, then resume the same agent (it keeps its context) instead of starting a new one.
- **Hooks must be active:** after `just setup`, `git config --get core.hooksPath` must not point at `.husky`; lefthook runs fmt, typos and the secret scan on staged files. With hooks off, broken commits slip through; `just lint` warns locally (`scripts/lib/hooks-check.sh`), so act on that warning by running `just setup`.
- **Merge hotspots:** `justfile` and AGENTS.md conflict when parallel changes add rows or recipes. The acceptance glossary (`openspec/glossary/<capability>.md`) and DSL (`Acceptance<Capability>.kt`) are split per capability, so add your row and verb to your capability's pair of files. Resolve row by row and keep both sides; never take one side wholesale.
- **Overlap check before a start:** before a change starts, the coordinator compares the files it will touch with the open PRs (`gh pr diff <N> --name-only`). If they share core, binding, controller or model files (not only the hotspots above), the new branch stacks on the open PR's branch instead of `main` (owner, 2026-12-06; PR #160 needed 16 conflict resolutions after #162 landed on the same files).
- **Stacked PRs:** the child PR targets the parent's branch. When the parent squash-merges, GitHub retargets the child to `main`; the child then merges `origin/main` once (no rebase, no force-push) and keeps auto-merge. Merge strictly in stack order; keep stacks at most 3 deep. Independent changes still branch off `main`.
- **Merge what is done:** a green PR merges at once; a PR that waits lets `main` run away from it.
- **Verify claims:** the coordinator checks an agent's report against the tree (`git log`, the change's `tasks.md`, the check logs) before merging or archiving; "passed" in a report is not evidence.

## 11. Maintenance of this file

Update it when the stack, repository layout, commands, spec set, role process, guardrails or the §9 matrix change, and when a wave lands (drop the "(planned, wave N)" marker and the matching "current commands" row). Keep it under ~300 lines; move detail to `docs/contributing/*.md` and link it.
