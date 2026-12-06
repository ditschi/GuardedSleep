# Status assessment: offline LAN (2026-12-06)

Checked on `main` at `bac9433e`. Evidence: code reading plus `scripts/cargo.sh test -p guardedsleep-relay -p guardedsleep-server -p guardedsleep-sim` (all green, run under the medium slot) and `just smoke` (2 passed).

## What works today

| Situation | Works? | Evidence |
| --- | --- | --- |
| Same Wi-Fi, internet available, through the project or an own `wss://` server | Yes (as far as alpha-connection-model is built) | relay, server and sim suites; smoke test; core mailbox set and sealed envelopes are built |
| Same Wi-Fi, no internet, Android to Android | **No** | No listener, no NSD, no guarded connection factory in `apps/android`; `usesCleartextTraffic` is a plain per-build-type flag; `PairingPayload.kt` can parse an `l:` entry, but nothing serves it |
| Same Wi-Fi, no internet, Android to PC (local PC mode) | **No** | The server half exists (see below), but no client can join a LAN relay: neither the core link, the web driver nor Android handles the relay's `challenge` or sends `admit` (`encode_admit` is used only by server tests), the invite never gets a LAN address, and the web client does not detect local mode |

## What exists

- `guardedsleep-relay`: Required admission (`gs-relay-admit/1`, nonce, role slot only after a valid `admit`, 5 s timeout, `max_admission_keys`). It still carries the room id in clear (`admit.roomId`, `welcome.roomId`): superseded by `/2` in task 1.1.
- `guardedsleep-server`: `--local` and `--serve-web`: loopback UI listeners (127.0.0.1 and ::1) with `Host` and `Origin` checks, the LAN signaling port with Required admission, `PUT /admission/<room>` registration, the 5 s close; tests in `crates/guardedsleep-server/tests/server/local.rs`. Missing: opening the default browser, `/2` admission, the fifth-pairing refusal.
- `guardedsleep-core`: `MailboxKind::Lan`, invite v4 `l:` entries with the RFC 1918/ULA rule, sealed `here` and the mailbox update over the DataChannel. Missing: the LAN address in `here` and the update, NSD candidates as inputs, the retry timing.
- Android and web: nothing of the LAN specs (listener, NSD, locks, permissions, address check, locales, local-mode detection).

## Dependencies on alpha-connection-model

Built: core mailbox set (3.x), sealed envelope and `here`, invite v4, mailbox update (3.4), server carries sealed envelopes (5.1), web link driver (6.1).

Open and blocking:

- **5.2 Android platform** (mailbox clients, one WebSocket per mailbox, the pairing record as the only source of the mailbox set). Blocks 2.1 (the listener is a mailbox the platform must also open as a client), 2.3 and the Android half of 4.1.
- **5.3 Android UI and 6.2 web settings**: block 2.3 copy placement and the diagnostics view ("direct LAN connection").
- **5.4 gate scenarios and 6.3 Playwright local stack**: the 4.1 gate scenarios extend them.
- The client side of `challenge`/`admit` for a LAN mailbox is in no task of either change; add-offline-lan 1.1/1.2 own it for the core (see the plan in tasks.md).

## Plan

Start now with the tasks that need none of the open prerequisites: 1.1, 1.2, 3.1, 2.2. Tasks 2.1, 2.3, 3.2 and 4.x wait for alpha-connection-model 5.2/5.3/6.2/6.3 (3.2 also needs the web settings of 6.2 for the invite).
