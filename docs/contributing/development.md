# Development environment

Setup follows [ADR-020](../../openspec/changes/archive/2026-10-20-adr-020-toolchain-and-development-setup/design.md) §1, §2, §5 and §8: **mise** pins every tool except Rust, **rustup** reads `rust-toolchain.toml`, **just** is the single entry point, **lefthook** runs the hooks and **pnpm 11** (from mise, no corepack) manages JavaScript. Host prerequisites: the version control client, [mise](https://mise.jdx.dev/getting-started.html) and, for host cargo, [rustup](https://rustup.rs). Docker is needed for the build image and the emulator gate, KVM for the gate.

## Quick start

```bash
mise install     # node 22, pnpm 11, java 21, just, lefthook, typos, actionlint, zizmor, reuse, cargo-deny, nextest, taplo, ktfmt, betterleaks (versions in mise.toml, checksums in mise.lock)
just setup       # mise install, rustup toolchain, pnpm install --frozen-lockfile, lefthook install
just doctor      # what is installed and what is missing (mise tools, rustup, Docker, uv, Playwright, KVM, hooks), with a fix for each
just --list      # setup fmt lint test gen build e2e gate ci (+ sub-recipes such as lint-text, build-android, dev)
just ci          # lint + test + build + e2e: the same verdict as CI (minus the PR title check and the emulator gate); ends with a list of every SKIPPED line of the run
just dev         # Rust signaling server + Vite dev server for apps/web
```

Activate mise in your shell (`eval "$(mise activate bash)"`, see the [mise docs](https://mise.jdx.dev/getting-started.html#activate-mise)) so your editor sees the pinned tools. Recipes use the pinned tools through `mise exec`; without mise they fall back to the tools on `PATH` and print a hint.

### SKIPPED and `GS_STRICT`

A task that needs Docker, KVM, the Android SDK or Playwright browsers and does not find it prints `SKIPPED: <task> needs <x>` and exits 0 (`scripts/lib/require.sh`, `scripts/lib/e2e.sh`). **A SKIPPED is not a pass**: say so in reports. With `GS_STRICT=1` the same case prints `FAILED: ...` (or, for e2e, installs the browser) and exits 1. CI sets `GS_STRICT=1`, so nothing is silently skipped there.

### What each task covers

| Task                  | Content                                                                                                                                                                                                                               |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `just lint`           | `lint-text` (Prettier, typos, hygiene, REUSE, secret scan) + `lint-workflows` (actionlint, zizmor) + `lint-code` (cargo fmt, taplo, CSpell, clippy `--all-features`, iOS check, cargo-deny, i18n, UI literals, `svelte-check`)        |
| `just test`           | Cargo workspace, WASM + node conformance, pnpm tests, Android JVM tests against the **host** build of the core (`scripts/core-build.sh host`): no ABI cross-compile                                                                   |
| `just build`          | Web build plus `verify-android` (what CI's `android` job runs), so `just ci` gives CI's verdict                                                                                                                                       |     |
| `just verify-android` | `build-android` plus the JVM tests and Roborazzi screenshot verification in one Gradle run (the CI `android` job)                                                                                                                     |
| `just e2e`            | Playwright against `just dev` (extra arguments go to Playwright, e.g. `just e2e -- --project chromium-link`); SKIPPED when Chromium is not installed (`pnpm --filter @guardedsleep/e2e exec playwright install --with-deps chromium`) |
| `just gate`           | Emulator gate (needs KVM and Docker); run `just build-android` first. Runs the TURN-lifetime probe first (about 12 min; CI runs it as its own job and sets `GS_GATE_TURN_LIFETIME=0`)                                                 |

### Hooks

`just setup` runs `lefthook install`. A clone that ran the old Husky setup still has `core.hooksPath` pointing at `.husky/_`; `just setup` removes that setting (and says so) before installing lefthook. It checks both the `--local` scope and the `--worktree` scope (a linked worktree can carry its own `.git/worktrees/<name>/config.worktree`). Without the cleanup the stale Husky hooks do nothing and no pre-commit check runs. Outside CI, `just lint` warns (without failing) when the hooks are off: a stale Husky `core.hooksPath` (the warning names the scope that sets it) or no lefthook `pre-commit` hook (`scripts/lib/hooks-check.sh`).

`lefthook.yml` runs on staged files only (target: under 5 s): Prettier, `cargo fmt` (when `.rs` files are staged and a host rustup exists), typos, whitespace/JSON hygiene and a Betterleaks secret scan. There is no commit-msg hook: Conventional Commits are checked on the PR title in CI. Hooks are a convenience; `just lint` and CI re-run everything. `lefthook run pre-commit --all-files` runs them on the whole tree.

The hook binary comes from mise. Git clients that do not load your shell profile (GUI clients, IDE commit buttons) only find it when the mise shims are on `PATH`: add `eval "$(mise activate --shims)"` to your login profile, otherwise the hook silently does not run there.

### Load slots

Medium and heavy recipes (`just lint-code`, `just test`, builds, `just e2e`, `just gate`) run through `scripts/lib/slot.sh`, a machine-wide `flock` semaphore shared by all worktrees and sessions (AGENTS.md §10.1), so parallel runs queue instead of overloading the machine.

- `GS_MEDIUM_SLOTS` (default 2) and `GS_HEAVY_SLOTS` (default 1) set the pool sizes; they must be positive integers (otherwise exit 2). The defaults suit about 8 cores and 15 GB RAM; set `GS_MEDIUM_SLOTS=1` below 8 cores or 12 GB, larger values on bigger machines (for example in your shell profile).
- The emulator gate with its UI journey (two emulators, Maestro's JVM capped at 1 GB, signaling and coturn) peaks at about 6 GB of RAM (measured in `gate-ui-journeys` design §6). On a 14 GB machine run it with `GS_MEDIUM_SLOTS=1` and close other builds; `GATE_ONLY=ui` (journey only) and `GATE_ONLY=ac1` shorten the loop. Maestro comes from mise (`mise install`, `just doctor` lists it); the gate prints `SKIPPED: gate-ui needs maestro` without it and fails under `GS_STRICT=1`.
- `GS_SLOT_WAIT` (default 3600 s) bounds the wait for a slot; the script then exits 75 ("machine busy": rerun or background it, this is not a test verdict). `just reap` lists stuck leftovers.
- `GS_RUN_TIMEOUT` (unset: no limit; any GNU `timeout` duration) bounds the run itself and starts only once the slot is held, so a queued job is never cut off by its own deadline. Exit 124 means the run exceeded it; any other status is the command's own verdict.
- Re-entrancy: a nested call for the same or a lighter class runs without acquiring, and `GS_RUN_TIMEOUT` is cleared for the child so no second deadline starts.
- Container Gradle runs (`scripts/gradle.sh`, so `just test-android`, `just build-android`, `just verify-android`, `just install-android --build`) also take turns on the shared Gradle user home, whatever their slot class: a machine-wide `flock` on `$GS_SHARED_CACHE/gradle/.gs-container.lock` (default `~/.cache/guardedsleep`), after the per-worktree `target/.gradle.lock`. Gradle's own cache locks cannot hand over between containers (separate PID and network namespaces), so two containers on one Gradle home failed with "Timeout waiting to lock journal cache". A queued run prints `waiting for the shared Gradle home …`; the wait is bounded by `GS_SLOT_WAIT` (exit 75). Native runs (`CORE_BUILD_NATIVE=1`) take neither lock. The container `~/.m2` is mounted from `$GS_SHARED_CACHE/m2` too: Robolectric downloads its android-all jars there at test time (not into the Gradle cache), and a container-private `~/.m2` made every run download them again until Maven Central answered HTTP 429.

```sh
GS_SLOT_WAIT=60 GS_RUN_TIMEOUT=15m just test
```

### Fast gate iteration

The multi-parent phase (AC-13) takes over an hour with its default windows. Iterate on a reused environment with short windows, then confirm once:

```bash
KEEP_ENV=1 GS_GATE_TURN_LIFETIME=0 MULTI_DROP_MINUTES=1 MULTI_ABSENT_MINUTES=1 MULTI_CONNECTED_MINUTES=1 GATE_ONLY=multi just gate
```

- `KEEP_ENV=1` leaves the emulators, signaling and TURN running and reuses them on the next run. A non-empty `GATE_ONLY` already skips the 12-minute TURN probe (`GS_GATE_TURN_LIFETIME=0`; `just turn-lifetime` runs it alone, an explicit `GS_GATE_TURN_LIFETIME=1` brings it back).
- Re-run only the red steps with `GATE_MULTI_STEPS=start,<step>` (names: `start,drop,claim,absent,connected,places`; `start` always runs, `claim` pulls in `drop`, the order is fixed). A subset ends with `PARTIAL AC-13 (steps: …)`, never with the AC-13 pass line.
- A smoke with 1-minute windows proves the flow, the taps and the script. It does not prove the byte bounds or the 6-minute escalation: finish with one run at the default `MULTI_*` windows as the evidence.
- Clean up with `just reap` (`just reap --stop`) when the iteration is over.

### Delta tests

`just test-affected [base]` runs only the tests the changed paths need: everything committed since the merge base with `base` (default `origin/main`) plus uncommitted and untracked files. Paths map to areas through `.github/path-filters.yml`, the file CI's path filters read too. Rust changes run the Rust, WASM, web and Android tests (the core feeds all of them); web changes run Vitest with `--changed`; Android changes run the JVM tests (Gradle skips unchanged modules). A global path (justfile, tool pins, lockfiles, `scripts/lib/`, the build image, `.github/`) or a path in no area runs the full `just test`. The output names the heavy checks (`just e2e`, `just gate`, `just build-android`) the change needs before the PR; delta tests do not replace the full sweep. `node scripts/lib/affected.mjs --dry-run [base]` prints the plan without running it.

Finished agent worktrees: `just reap --worktrees` lists the ones that are clean and whose HEAD is in a pushed branch; remove those with `git worktree remove <path>` (no `--force`).

### Rust execution mode

Rust runs on the host when `rustup` is on `PATH` (one predicate, `scripts/lib/host-rust.sh`) (so `rust-toolchain.toml` applies; a distro cargo would ignore it), and in the `guardedsleep-android-native-build` image otherwise or where the environment matters. Two output directories keep the modes from invalidating each other: the container has other absolute paths, another `CARGO_HOME` and sccache, so sharing `target/` made each mode rebuild what the other had compiled.

| Command                                                                          | Runs                                                                                       | Output                                                     |
| -------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ---------------------------------------------------------- |
| `scripts/cargo.sh`, `core-build.sh test`, `core-build.sh wasm`                   | host with rustup; else the image                                                           | `target/` (the image fallback writes it too, see below)    |
| `core-build.sh host`, `android`, `determinism`; `scripts/gradle.sh` (all Gradle) | the image, unless `CORE_BUILD_NATIVE=1` forces native (CI, devcontainer, inside the image) | `target/container` (`CARGO_TARGET_DIR`), native: `target/` |

- **Why the Android chain stays in the image:** the JVM tests load the core library through JNA, so it must be built where Gradle runs. The image is Ubuntu jammy (glibc 2.35), most hosts are newer, so a host-built library may not load there. `jna.library.path` in `apps/android/{core-bindings,platform}/build.gradle.kts` reads `CARGO_TARGET_DIR` (default `<repo>/target`) plus `/debug`; `scripts/gradle.sh` passes `target/container` into its container.
- **Why the fallback keeps `target/`:** without host rustup there is no host build to protect, and `scripts/dev.sh`, `scripts/poc/env-up.sh` and the web dev server read `target/debug`.
- **Fixed paths:** only cargo outputs follow `CARGO_TARGET_DIR`. `target/wasm-pkg` (read by `packages/core-wasm/scripts/copy-pkg.mjs`, `crates/guardedsleep-core/js/conformance.test.mjs` and `scripts/lib/api-snapshot.sh`) and `target/determinism` stay where they are.
- **`CORE_BUILD_NATIVE=1`:** forces `core-build.sh` and `gradle.sh` to run natively with the current environment (`cargo.sh` decides by host rustup alone) (CI sets it; the devcontainer presets it). `CARGO_HOME` is the environment's; `scripts/lib/build-image.sh` sets `/cache/cargo` for image runs.
- **wasm-bindgen:** taken from `PATH` when its version matches the pin in `Cargo.lock` (CI caches it in `~/.cargo/bin`); on a miss `core-build.sh` installs it under `<target dir>/tools` and puts that `bin` first on `PATH`, never over a global copy.
- **Mixed invocations:** `core-build.sh test android` runs each subcommand in its own mode.
- **Disk:** `target/container` is under `target/`, so `cargo clean` or deleting `target/` removes it.

### Compiler cache

Container builds (the image runs of `scripts/cargo.sh`, `scripts/core-build.sh` and `scripts/gradle.sh`) use sccache with a shared cache in `~/.cache/guardedsleep/sccache` (`GS_SHARED_CACHE` moves it). `scripts/lib/build-image.sh` mounts it and sets `RUSTC_WRAPPER=sccache`. Every worktree compiles at `/workspace`, so a new worktree reuses the dependencies another one already compiled; workspace crates still compile. `GS_SCCACHE_SIZE` caps it (default `10G`), `GS_SCCACHE=0` turns it off. CI (`CI` set) and `core-build.sh determinism` run without it, so the generate-twice check always compiles twice. Host cargo is not wrapped. A suspected bad cache entry: confirm with `GS_SCCACHE=0`, then delete `~/.cache/guardedsleep/sccache`. The sccache version is pinned in `docker/android-native-build/Dockerfile` (Renovate bumps it; update both checksums in the same PR).

### Supply-chain and licence checks

`just deny` runs cargo-deny (`deny.toml`, plus `deny.core.toml` for the sans-IO bans on `guardedsleep-core` and `guardedsleep-relay`) and the dependency-count guard (`.core-dep-count`; `scripts/lib/core-dep-count.sh --bless` after a reviewed change). Both look at the all-features graph of the core. `just api-check` (part of `just lint`) diffs the binding surface of `guardedsleep-ffi` and `guardedsleep-wasm` against the committed snapshots; `just api-snapshot` regenerates them. `reuse lint` checks licence annotations (`REUSE.toml`). `just secrets` scans the full history with Betterleaks (`.betterleaks.toml`, live validation off).

## Dev Container (recommended)

The environment is defined by **Docker Compose** (`.devcontainer/docker-compose.yml`) and **Dockerfile** (`.devcontainer/Dockerfile`). The workspace is mounted at **`/workspace`** — the same layout is used in the IDE and on the CLI.

1. Open the repository in **VS Code** (or a compatible editor) with the Dev Containers extension.
2. **Reopen in Container** — on first start the image is built, then `.devcontainer/post-create.sh` runs once: `mise install`, `just setup`, `pnpm install --frozen-lockfile`.

The image carries the native toolchain (ADR-015, ADR-019), mirroring `docker/android-native-build/Dockerfile`: Eclipse Temurin JDK 21 (copied into `/opt/java/openjdk`), Android SDK (platforms 35 and 37.0, build-tools 35.0.0 and 36.0.0), the NDK, Rust from `rust-toolchain.toml` (including the Android, WASM and iOS check targets), `cargo-ndk` (both versions pinned once in `tools/android-versions.env`) and [mise](https://mise.jdx.dev/), which installs the rest (node, pnpm 11, just, lefthook, …) from `mise.toml`. `CORE_BUILD_NATIVE=1` is preset (host-style `target/`, see Rust execution mode), so `scripts/core-build.sh` and `scripts/gradle.sh` run in place instead of starting the build image (there is no nested Docker).

- **Trade-off:** the image is larger and the first `docker compose … build` for `.devcontainer/` takes longer (SDK download).
- **ARM64:** the Temurin stage is amd64-oriented; on Apple Silicon, use **Docker Rosetta** / amd64 platform for this image, or maintain an arm64 JDK variant if needed.
- **Shell `PATH`:** the Node dev image loads **nvm** in login shells; the Dockerfile appends the mise shims, `JAVA_HOME` and `ANDROID_HOME` entries to `/etc/profile.d` and `~/.bashrc` so `just`, `java` and `./gradlew` work in integrated terminals.

```bash
just test    # cargo workspace, WASM + node conformance, pnpm tests, Android module unit tests
just lint    # text, workflows and code checks
just build   # web build, Android debug + release APKs, release/size checks
just gate    # emulator gate (needs KVM and Docker, so run it on the host)
```

On a host without the Dev Container only Docker is needed for the Rust and Android tasks: `scripts/cargo.sh`, `scripts/core-build.sh` and `scripts/gradle.sh` fall back to the `guardedsleep-android-native-build:local` image when host `rustup` or `CORE_BUILD_NATIVE=1` is missing (see Rust execution mode). `scripts/lib/build-image.sh` builds it on first use and rebuilds it when `rust-toolchain.toml` or the Dockerfile changes. `scripts/gradle.sh` serialises Gradle runs with `flock target/.gradle.lock`.

### Docker Compose without opening the IDE in Dev Container mode

If you have **Docker** and **Docker Compose** but do not want to attach the editor, run one-off commands in the same environment:

```bash
# From repository root — build the image once (or after Dockerfile changes)
docker compose --project-directory .devcontainer -f .devcontainer/docker-compose.yml build

# Install tools and dependencies, then run the checks
docker compose --project-directory .devcontainer -f .devcontainer/docker-compose.yml run --rm dev bash -lc './.devcontainer/post-create.sh && just lint'

# Later: only what you need
docker compose --project-directory .devcontainer -f .devcontainer/docker-compose.yml run --rm dev just test
```

Interactive shell with the repo at `/workspace`:

```bash
docker compose --project-directory .devcontainer -f .devcontainer/docker-compose.yml run --rm -it dev bash
```

On rootless Docker add `DEV_UID=0 DEV_GID=0` in front (see the rootless section below).

### Playwright browser E2E in the Dev Container

`just e2e` needs a Chromium install inside the container (not part of `post-create.sh`, which keeps first-time setup fast). In CI the recipe installs it itself; locally:

```bash
pnpm --filter @guardedsleep/e2e exec playwright install --with-deps chromium
just e2e
```

If `--with-deps` complains about `apt`/permissions, run the install once as root and re-run as `node`:

```bash
docker compose --project-directory .devcontainer -f .devcontainer/docker-compose.yml run --rm -u root dev bash -lc \
  'cd /workspace && mise install && pnpm --filter @guardedsleep/e2e exec playwright install-deps chromium'
```

### Rootless Docker — `EACCES` on `/workspace/_tmp_*`

If `docker info` shows `rootless: true` and `pnpm install` fails with `EACCES: permission denied, open '/workspace/_tmp_…'`, the host user (typically uid 1000) is mapped to **container-uid 0** by the user namespace. The default container user `node` (also uid 1000 inside the container) then maps to a sub-uid on the host that has no write access to your repo files.

Run as container-root — rootless maps it back to your host user, so files on disk stay owned by you, not by real `root`:

```bash
DEV_UID=0 DEV_GID=0 docker compose --project-directory .devcontainer -f .devcontainer/docker-compose.yml run --rm dev pnpm install
```

`--project-directory .devcontainer` makes Compose read `.devcontainer/.env` for interpolation.

To make rootless mapping permanent (also for **VS Code Dev Containers**), copy `.devcontainer/.env.example` to `.devcontainer/.env` and uncomment `DEV_UID=0` / `DEV_GID=0`. Rootful Docker users with uid 1000 leave both unset.

Always pass `--project-directory .devcontainer` (or `run` from inside `.devcontainer/`) so the same `.env` file is used; otherwise Compose may fall back to `user: 1000:1000` and you will see `EACCES` again. The same `DEV_UID=0 DEV_GID=0` mapping fixes other permission errors on the bind mount (for example an `index.lock` permission denied) when your engine is rootless.

Only use `0` when you understand the trade-off from [AGENTS.md](../../AGENTS.md) (rootless: maps to your host user; classic rootful Docker: container root can create root-owned files on the bind mount).

### Host without Node/pnpm/mise (CLI only)

If you do **not** want to install Node, pnpm or mise on the host, use Docker only: tools and `node_modules` live in the mounted repo, not as a global host install. Open a shell that publishes **Vite (5173)** and **signaling (8787)** to the host:

```bash
docker compose --project-directory .devcontainer -f .devcontainer/docker-compose.yml run --rm -it --service-ports dev bash
```

Inside it run `just setup` once, then `just dev`, and open `http://localhost:5173/`. The Vite dev server binds `0.0.0.0` so port publishing from Docker works.

## Local setup (without Dev Container or Docker)

Install [mise](https://mise.jdx.dev/getting-started.html) and, for host cargo, [rustup](https://rustup.rs), then run `just setup` (see Quick start). mise provides Node (≥ 22.18, matches `engines`), pnpm 11 and the other pinned tools; `reuse` (the licence lint in `just lint-text`) is a Python tool that mise installs through its pipx backend on the `uv` pinned in `mise.toml` (no host uv needed); there is no Husky setup.

## Local stack (signaling + web UI)

From the repository root, after `just setup`:

```bash
just dev
```

This builds and runs the Rust signaling server (`crates/guardedsleep-server`, default port **8787**, `PORT` overrides it; the STUN responder is off in dev, `STUN_DISABLED=0` turns it on) and the Vite dev server (`apps/web`, default **5173**) in parallel; Ctrl-C stops everything (`scripts/dev.sh`).

**TLS for the dev server.** Clients reach the signaling server over `wss://localhost:8788` (`PORT + 1`; `TLS_PORT` overrides it), like a release client reaches an own relay: a TLS front (`scripts/dev-tls-front.mjs`, Node built-ins only; the Rust server links no TLS and stays that way) terminates TLS and forwards to the plain server on 8787, which stays for probes such as `just smoke`. `scripts/dev-tls-cert.sh` (openssl CLI) writes a test CA once and a fresh leaf per start into `target/dev-tls/` (ignored by version control; `ca.crt` is the file an Android debug build trusts); the leaf names `localhost`, `127.0.0.1`, `::1`, `10.0.2.2` and this machine's private LAN addresses. Use the host name `localhost`, not an IP: an own relay is an `r:` mailbox and the invite grammar refuses an IP literal there. For manual use the browser must accept the certificate once: open `https://127.0.0.1:8788/health` and proceed. Playwright ignores the certificate (`ignoreHTTPSErrors`, `apps/e2e/playwright.config.ts`). By default the plain server (`GS_BIND=127.0.0.1`) and the TLS front listen on loopback only (`127.0.0.1` and `::1`); an emulator still reaches them through `10.0.2.2` (its alias of the host loopback) or `adb reverse`. For a physical phone on the Wi-Fi, start `DEV_TLS_LAN=1 just dev`: the front then listens on every interface and the plain server keeps its `0.0.0.0` default. The front never fronts `--local` (the local PC server has its own loopback guards). Open e.g. `/baby?room=demo` and `/parent?room=demo` in two browser contexts to exercise pairing.

**Android debug builds and the test CA.** The emulator gate and CI never embed the test CA: `just gate` installs it as a system CA of the emulators (`gate.sh install_system_ca`), and no workflow sets `GS_TEST_CA` (`scripts/lib/ci-layout.test.mjs`). `GS_TEST_CA=1` (or a path to `ca.crt` inside the repository) is for **real phones and manual emulator runs only**: `GS_TEST_CA=1 just build-android` (`scripts/gradle.sh` creates `target/dev-tls/ca.crt` when missing and passes it to Gradle, which embeds it as `res/raw/gs_test_ca` and trusts it through `debug-overrides` for the debug build type only; nothing is committed). Risk: the CA key sits on your disk for up to 90 days, and its name constraints cover `localhost`, loopback and all RFC 1918 ranges, so a phone with such a build trusts that key for any private-address host. Uninstall the build after the test. Without the variable the debug APK, like the published dev APK and every release build, embeds no test CA. `scripts/poc/local-gate.sh` runs `scripts/poc/gate-apk-check.sh` on the APK: an embedded CA fails under `GS_STRICT=1` and only prints a NOTE otherwise.

**PWA:** `vite dev` does not enable the service worker (`devOptions.enabled: false`). To test installability and precaching, build and preview the web app:

```bash
pnpm --filter @guardedsleep/web build
pnpm --filter @guardedsleep/web preview
```

**Docker (no Node on host):** build and run the **production-like** static stack (nginx + signaling) from the current revision — see [docker/stack/README.md](../../docker/stack/README.md) and [web-docker.md](web-docker.md):

```bash
# Phone/tablet on same Wi-Fi: auto LAN IP + stack
just stack-lan

# Single-machine / localhost only:
docker compose -f docker/stack/compose.yaml up --build
```

For a manual LAN IP: `bash scripts/stack-lan-env.sh` writes `docker/stack/.env`; then `just stack-up`.

### Signaling server (Docker)

For a container image and Compose (local build vs. GHCR), see [signaling-server-docker.md](signaling-server-docker.md). The images install pnpm at the version pinned in `mise.toml`.

### Signaling server smoke test

End-to-end WebSocket hello + relay: starts the built `guardedsleep-server` binary in a child process (configured through the environment only) and checks `/healthz`, hello, signal relay and the v2/v3 room pinning:

```bash
just smoke
```

The server's and relay's own tests (the ported Node test cases, admission, STUN, local mode) run with `just test`.

## Dev APK (rolling pre-release) and dev F-Droid repository

Every push to `main` that passes the emulator gate (`android-native` workflow) publishes the gate-tested debug APK, re-signed with a fixed dev key, to the pre-release [`android-dev`](https://github.com/ditschi/GuardedSleep/releases/tag/android-dev) (titled with the build's version name) and to a signed F-Droid repository on GitHub Pages. It is an unreviewed, debuggable test build, not a release.

- **Application id and version:** debug builds are `org.guardedsleep.app.dev` ("GuardedSleep Dev", orange launcher icon with a badge in themed icons). They install next to the release app (`org.guardedsleep.app`, also the Play closed test) and never update over it; each has its own pairing. The version is `<base>.dev.<UTC commit time>+<sha8>` (for example `0.1.0-alpha.1.dev.20261119143012+abc12345`); `versionCode` counts the seconds from 2026-01-01 to the **committer** time of the commit, so every later `main` commit is an update. Release builds keep the version from `version.properties`.
- **Migration from the earlier dev build** (`org.guardedsleep.app.alpha`, asset `guardedsleep-alpha-dev.apk`): install the new `.dev` app once, pair again, then remove the old app. The release asset is now `guardedsleep-dev.apk` (plus `.sha256`); update any download filter.
- **Direct download:** `adb install -r guardedsleep-dev.apk` or open the release link on the phone (allow installs from the browser); check it with `sha256sum -c guardedsleep-dev.apk.sha256`.
- **Automatic updates, Neo Store or F-Droid:** add the repository `https://ditschi.github.io/GuardedSleep/fdroid/dev/repo` with its fingerprint, by opening `fdroidrepos://ditschi.github.io/GuardedSleep/fdroid/dev/repo?fingerprint=B923BF7A8ABEFF37A1A797BE22ECD38124FC511F1026CF869BA38D64072720AE` on the phone or scanning the QR code on [the repository page](https://ditschi.github.io/GuardedSleep/fdroid/dev/repo/). The fingerprint is the SHA-256 of the repository certificate that `scripts/dev-repo-key.sh` prints and the workflow pins as `GS_DEV_REPO_FINGERPRINT`: `B923BF7A8ABEFF37A1A797BE22ECD38124FC511F1026CF869BA38D64072720AE`; a key rotation changes it in both places and testers re-add the repository. Then install "GuardedSleep Dev"; the client offers every newer `versionCode`. The repository keeps the three newest builds.
- **Obtainium (recommended there):** add an app with the source "F-Droid Third-Party Repo" and the same repository URL, so all clients follow one update rule. Tracking the GitHub pre-release is not a supported path: its tag stays `android-dev`.
- **Downgrades:** a build of an older commit, or an IDE build (`versionCode` 1), is older than an installed dev build. `just install-android` installs with `adb install -r -d` (allowed because debug builds are debuggable) and keeps the data; Neo Store and F-Droid never downgrade.
- **Listing icon and "What's new":** the repository lists the dev logo (`docs/brand/logo-dev.svg`, rendered to a 512 px PNG with `rsvg-convert`, else ImageMagick) as the app icon. Every build carries a "What's new" text of at most 500 characters: the `feat`, `fix`, `perf` and `security` commit subjects since the previous listed build (`git log`, `scripts/lib/dev-whats-new.mjs`) plus a compare link; a fresh repository or an unrelated history gives a link to the commit. Older builds keep the text they were published with.
- **Separate from releases:** the dev repository has its own URL (`/fdroid/dev/`), index key, APK key and application id. A later stable repository (IzzyOnDroid at beta, or an own one) uses other keys, and a tester can keep both.

Owner setup for the F-Droid repository (once, **before** the first merge of this change; otherwise the `dev-repo` job fails on `main` while `dev-apk` still publishes):

1. Run `scripts/dev-repo-key.sh` from the repository root (same safeguards and `env -u` login as the dev APK key below). It generates a random password and a PKCS12 RSA key, creates the environment `dev-repo` limited to `main`, stores `GS_DEV_REPO_KEYSTORE_B64`, `GS_DEV_REPO_KEYSTORE_PASSWORD` and `GS_DEV_REPO_KEY_ALIAS`, saves the Bitwarden item "GuardedSleep dev repository key" and prints the public certificate fingerprint. `GS_ROTATE_DEV_REPO_KEY=1` replaces the key on purpose; testers then re-add the repository with the new fingerprint.
2. Put the fingerprint into `GS_DEV_REPO_FINGERPRINT` in `.github/workflows/android-native.yml` (the `dev-repo` job fails with a clear message while it is the placeholder) and into the link above.
3. Enable GitHub Pages with source "GitHub Actions" (Settings, Pages) and make sure the `github-pages` environment allows deployments from `main`. The `android-native` workflow owns the whole Pages site; every deploy replaces it.

Local run of the repository build (throwaway key, no secrets): create a PKCS12 key with the alias and `CN=GuardedSleep Dev Repository`, put the paths and passwords into the variables documented at the top of `scripts/dev-fdroid-repo.sh`, install fdroidserver with `uv pip install --require-hashes --build-constraints tools/fdroid/build-constraints.txt -r tools/fdroid/requirements.txt`, and run `scripts/dev-fdroid-repo.sh <dev.apk> <work-dir>`; `GS_DEV_REPO_PREVIOUS_URL=file://<earlier site>/fdroid/dev/repo` feeds an earlier result back in.

Owner setup for the dev APK key (once; the key is never committed, AGENTS.md §7.7): run `scripts/dev-apk-key.sh` from the repository root. It generates a random password and a PKCS12 EC key, creates the environment `dev-apk` with deployment branches limited to `main`, stores the secrets `GS_DEV_KEYSTORE_B64`, `GS_DEV_KEYSTORE_PASSWORD` and `GS_DEV_KEY_ALIAS`, and saves key and password as the Bitwarden item "GuardedSleep dev APK key" when `BW_SESSION` is set (environment or `.env.local`); without it, it leaves both files in `~/guardedsleep-dev-key` for your password manager. It prints no secret.

- Environments and environment secrets need admin rights on the repository. A personal access token without them fails with HTTP 403: log in through the browser once with `env -u GH_TOKEN -u GITHUB_TOKEN gh auth login --web` and run the script with the same `env -u GH_TOKEN -u GITHUB_TOKEN` prefix. Alternatively create the environment in the repository settings first; the script then only stores the secrets.
- A run that stopped half-way reuses the key in the output directory. Once the secrets exist, the script refuses to create another key; `GS_ROTATE_DEV_KEY=1` replaces it on purpose.
- Replacing or losing the key means every tester uninstalls once (which deletes the pairing); delete the old Bitwarden item after a rotation.

### Install on phones

`just install-android` installs the local debug APK (`just build-android` first, or pass `--build`) on every connected phone in one go and launches the app (`--no-launch` skips that). It installs once per physical phone even when it shows up over USB and Wi-Fi, and it never uninstalls anything.

- Enable Developer options and USB debugging on each phone. Xiaomi/MIUI/HyperOS also needs "Install via USB" (and "USB debugging (Security settings)") in the developer options, otherwise the install is refused.
- Wi-Fi adb: connect over USB once, run `adb tcpip 5555`, unplug, then `adb connect <phone-ip>:5555`. Or list the phones explicitly: `GS_DEVICES="R5CT123 192.168.1.20:5555" just install-android` (comma or space separated; `host:port` entries are connected for you). Without `GS_DEVICES` every device in state `device` is used.
- `INSTALL_FAILED_UPDATE_INCOMPATIBLE` means the installed app has another signature (for example the GitHub dev APK or the dev F-Droid repository, signed with the dev key, against a local debug build). Uninstall it yourself with `adb -s <serial> uninstall org.guardedsleep.app.dev`, which deletes the pairings, then run the recipe again. The script continues with the other phones and exits non-zero if any failed.

## Commits

Conventional Commits are checked on the **PR title** in CI; there is no local commit-msg hook. A PR is rebase-merged when its history is clean, otherwise squashed (AGENTS.md §8). Example: `feat(docs): describe pairing flow in connectivity doc`.

## Building and testing apps

Application packages under `apps/` each document their `pnpm` scripts (build, test). **Browser E2E** for the web client lives in `apps/e2e` ([ADR-007](../../openspec/changes/archive/2026-05-13-adr-007-browser-e2e-test-strategy/design.md), `just e2e`). Other checks that have no recipe of their own: `pnpm run audit` (dependency advisories, `--audit-level=high`), `pnpm --filter @guardedsleep/web check` (`svelte-check`).
