# Tasks

Alpha (T0), after `alpha-connection-model`. Each task is a brief for the `implementer`: layer rules from AGENTS.md §5.1 and §7.8, commit after each task, and run `just test-affected` after each task.

## 1. Relay and core

- [x] 1.1 LAN admission without a room id (`gs-relay-admit/2`), with a constant-time key loop over at most 4 memory-only keys on the PC relay, the newest admitted parent replacing the old socket, and no room id in `welcome` or `members`. Vectors and relay tests. Verify: `scripts/cargo.sh test -p guardedsleep-relay`.
- [ ] 1.2 Core `lan` mailbox: the baby's own listener address as an input and the `l:` entry in the mailbox update (after each verification and on change while verified), and NSD candidates as inputs with the retry timing in the core, the pairing's port first and a fair rotation. Verify: sim scenarios "address changes while verified" and "address changes offline, found by discovery".
  - Built (2026-12-06): the LAN mailbox answers the admission challenge with `admit`, and a `welcome` without `roomId` is accepted on it (commit 077acc78); `LinkInput::LanCandidate` with the 4-tries-per-minute budget in the core (5cf91f9c).
  - Decided (owner, 2026-12-07): the address travels in the mailbox update, not in `here`.
  - **Open:** the sim scenario needs a Required-mode LAN relay, an address table and a `lan_readdress` verb in `crates/guardedsleep-sim` (moved to 4.1).

## 2. Android

- [ ] 2.1 Listener on the `relay` crate: lifecycle per active session, locks, the fixed default port with a fallback, the opaque NSD token, admission, closing unauthenticated sockets within 5 s. Verify: JVM tests, `just verify-android`.
- [x] 2.2 The private-address cleartext rule: a permissive base network security config plus one guarded connection factory with the address check, a lint or test against direct socket and HTTP client construction, and the parser test list in `design.md`. Update the release-APK assertion to check the guarded factory, not a restrictive config. Verify the permission set for the pinned target SDK and update `add-android-release` 1.4 if needed. Verify: JVM tests, `just build-android` with the release check.
- [ ] 2.3 Parent NSD browse (holds a `MulticastLock`, `CHANGE_WIFI_MULTICAST_STATE`) and admission tries. Copy for offline use and for a blocked LAN, in `locales/*.json`, including: mDNS blocked plus an offline address change cannot be recovered (suggest a DHCP reservation or pairing again), and client isolation makes LAN impossible. Verify: JVM tests, Roborazzi in the pinned image.

## 3. Server local mode and web

- [x] 3.1 Complete the server local mode (`--serve-web`, `--local` from W2-B): static UI and loopback API on 127.0.0.1 and ::1, `Origin`/`Host` checks, the LAN signaling port with Required admission, opening the default browser. Verify: `scripts/cargo.sh test -p guardedsleep-server`, `just smoke`, a security test for a foreign `Origin`.
- [ ] 3.2 The web client detects the local mode and adds the `lan` mailbox to its invite; honest offline copy. Verify: Vitest, Playwright against the local binary.

## 4. Verification

- [ ] 4.1 Host simulation and gate scenarios: Android ↔ Android without internet, Android ↔ PC in local mode with a browser parent (mDNS candidates), the uplink lost during LAN monitoring, and a DHCP change. Add `docs/ci-gates.md` rows. Verify: `scripts/cargo.sh test -p guardedsleep-sim`, `DOZE_MINUTES=2 just gate`.
- [ ] 4.2 Hotspot guide in `docs/` and the hardware-test round "offline LAN". Verify: `just lint-text`.

## Workflow follow-up

- Critical Reviewer pass on the LAN admission change and the cleartext rule.
- Add second-PC forwarding to `docs/backlog.md` as `IDEA`.
- `mise exec -- openspec archive add-offline-lan --yes`, then `openspec validate --all --strict`.
