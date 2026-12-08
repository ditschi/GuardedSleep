# Tasks

Alpha (T0), after `alpha-connection-model`. Each task is a brief for the `implementer`: layer rules from AGENTS.md §5.1 and §7.8, commit after each task, and run `just test-affected` after each task.

## 1. Relay and core

- [x] 1.1 LAN admission without a room id (`gs-relay-admit/2`), with a constant-time key loop over at most 4 memory-only keys on the PC relay, the newest admitted parent replacing the old socket, and no room id in `welcome` or `members`. Vectors and relay tests. Verify: `scripts/cargo.sh test -p guardedsleep-relay`.
- [x] 1.2 Core `lan` mailbox: the baby's own listener address as an input and the `l:` entry in the mailbox update (after each verification and on change while verified), and NSD candidates as inputs with the retry timing in the core, the pairing's port first and a fair rotation. Verify: sim scenarios "address changes while verified" and "address changes offline, found by discovery".
  - Built (2026-12-06): the LAN mailbox answers the admission challenge with `admit`, and a `welcome` without `roomId` is accepted on it (commit 077acc78); `LinkInput::LanCandidate` with the 4-tries-per-minute budget in the core (5cf91f9c).
  - Decided (owner, 2026-12-07): the address travels in the mailbox update, not in `here`.
  - Built (cc93d5e8 and earlier; verified 2026-12-07): the baby's own listener (`LinkInput::LanListener`) goes first in the mailbox update after each verification and on change while verified. Sim scenarios `lan-address-changes-while-verified` (spec `offline-lan/address-change-while-verified`), `lan-router-restart-offline` (spec `offline-lan/router-restart-offline`) and `lan-rogue-advertiser-is-not-stored` pass; the Required-mode LAN relay, address table and `lan_readdress` verb exist in `crates/guardedsleep-sim`.

## 2. Android

- [x] 2.1 Listener on the `relay` crate: lifecycle per active session, locks, the fixed default port with a fallback, the opaque NSD token, admission, closing unauthenticated sockets within 5 s. Verify: JVM tests, `just verify-android`.
- [x] 2.2 The private-address cleartext rule: a permissive base network security config plus one guarded connection factory with the address check, a lint or test against direct socket and HTTP client construction, and the parser test list in `design.md`. Update the release-APK assertion to check the guarded factory, not a restrictive config. Verify the permission set for the pinned target SDK and update `add-android-release` 1.4 if needed. Verify: JVM tests, `just build-android` with the release check.
- [x] 2.3 Parent NSD browse (holds a `MulticastLock`, `CHANGE_WIFI_MULTICAST_STATE`) and admission tries. Copy for offline use and for a blocked LAN, in `locales/*.json`, including: mDNS blocked plus an offline address change cannot be recovered (suggest a DHCP reservation or pairing again), and client isolation makes LAN impossible. Verify: JVM tests, Roborazzi in the pinned image.

## 3. Server local mode and web

- [x] 3.1 Complete the server local mode (`--serve-web`, `--local` from W2-B): static UI and loopback API on 127.0.0.1 and ::1, `Origin`/`Host` checks, the LAN signaling port with Required admission, opening the default browser. Verify: `scripts/cargo.sh test -p guardedsleep-server`, `just smoke`, a security test for a foreign `Origin`.
- [x] 3.2 The web client detects the local mode and adds the `lan` mailbox to its invite; honest offline copy. Verify: Vitest, Playwright against the local binary.
  - Built (2026-12-07): `WebController` asks `GET /lan` afresh for every code in local mode and adds the address as an `l:` entry (the core validates it); the page's own loopback mailbox is no longer put in the invite (a release core rejected the whole invite). `PairingState.lanInInvite` is web-only; `baby_pair_lan_hint` (`data-lan=in_invite|none`) with two `webScreens.pair` keys in all 20 locales. Vitest and `apps/e2e/tests/38-web-local-lan-invite.spec.ts` pass.
- [x] 3.3 Local mode hardening: lazy LAN bind (first admission key to last `DELETE` or page gone), no request with `Origin` and no non-private peer on the LAN port, `--local` implies no STUN, no keys on disk, keys zeroized on `DELETE`. Verify: `scripts/cargo.sh test -p guardedsleep-server`.
- [x] 3.4 PC as baby: loopback `GET /lan` (one private default-route address; `if-addrs`, justified in the PR) fed by the web platform into `LinkInput::LanListener`. Verify: server and Vitest tests; the baby never opens its own address.
- [x] 3.5 Bridge for the PC as parent: `ws://localhost/lan-bridge` with the rules in `design.md`; the web mailbox socket rewrites `l:` URLs in local mode; AGENTS.md §7.8 sync row; Critical Reviewer pass in the PR. Verify: server tests per rule.
- [x] 3.6 mDNS in the server (`mdns-sd`, justified in the PR): advertise for a PC baby (random per-session token, the phone's service type), browse for a PC parent and push candidates over loopback SSE into `LinkInput::LanCandidate`.
- [x] 3.7 Alarm safety on a laptop parent: test tone with confirmation, Screen Wake Lock, power and lid copy, reachability self-test before "monitoring started"; all copy in `locales/*.json`. Verify: Vitest, Playwright.
- [x] 3.8 A hidden Advanced diagnostic display of the address.
- [x] 3.9 Page lease on the loopback API (owner, 2026-12-07): the idempotent `PUT /admission/<handle>` renews the lease of a key; the page renews every 10 s; a key without renewal for 30 s is dropped like a `DELETE`, and the last one closes the LAN port. Verify: server tests with a controllable clock (30 s without renewal, renewal keeps it), Vitest for the page timer.
- [x] 3.10 Per-run page token on the loopback API (owner, 2026-12-07): random 256-bit token at every start, handed out once as a `SameSite=Strict; HttpOnly` cookie on the first navigation to the UI; `/admission`, `/lan`, `/lan/candidates` and `/lan-bridge` answer 403 without it (constant-time compare); never logged, not in a URL, LAN port untouched. Verify: server tests (403 without or with a wrong cookie on every route, cookie issued once to a navigation only), unit tests of the compare.

## 4. Verification

- [ ] 4.1 Host simulation and gate scenarios: Android ↔ Android without internet, Android ↔ PC in local mode with a browser parent (mDNS candidates), the uplink lost during LAN monitoring, and a DHCP change. Add `docs/ci-gates.md` rows. Verify: `scripts/cargo.sh test -p guardedsleep-sim`, `DOZE_MINUTES=2 just gate`.
  - Gate (AC-13, `GATE_ONLY=lan`): Android ↔ Android with the LAN entry as the only mailbox (listener bound, pairing, a cry) and the uplink lost during LAN monitoring (no `link_lost` in 3 min), through `adb emu redir`; media relays through the gate TURN. Covered elsewhere: browser parent with mDNS candidates (multicast does not cross the emulators' NAT, the bridge refuses loopback targets) by server tests, Playwright 38-* and Round 6 S-lan-pc-parent; DHCP change by sim scenarios (1.2) and Round 6 S-lan-readdress; offline Android ↔ Android pairing by the UI by Round 6 S-lan-pair-offline. No app log event names the listener, so the gate probes it from the host through the redir.
  - Sim part done (see 1.2); the gate scenarios and the `docs/ci-gates.md` rows remain.
- [x] 4.2 Hotspot guide in `docs/` and the hardware-test round "offline LAN". Verify: `just lint-text`.
- [ ] 4.3 Hardware cases for a laptop parent: a hidden tab and a sleeping laptop; verify whether audio playback exempts the tab from Chrome's intensive throttling; a hidden PC-baby tab keeps its lease (record only). Written as Round 6 cases S-lan-laptop-* and S-lan-pc-baby-hidden; the measurement needs the hardware round.

## Workflow follow-up

- Critical Reviewer pass on the LAN admission change and the cleartext rule.
- Add second-PC forwarding to `docs/backlog.md` as `IDEA`.
- `mise exec -- openspec archive add-offline-lan --yes`, then `openspec validate --all --strict`.
