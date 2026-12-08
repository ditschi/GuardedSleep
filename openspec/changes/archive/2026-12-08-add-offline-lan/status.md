# Status update 2026-12-07 (branch `feat/offline-lan-pc`, PR #183)

The 2026-12-06 assessment below predates local PC mode. Since then, on `feat/offline-lan-pc`:

- **Built (server, web, core):** lazy LAN port with page lease and a sweeper, `GET /lan`, loopback bridge `/lan-bridge` (with a heartbeat that drops a silent page and a binary-frame refusal), mDNS discovery with SSE `/lan/candidates` (at most four streams), the laptop-parent alarm gate (test tone, reach check, plain hint after about 20 s), per-run page token on the loopback API (owner decision 2026-12-07), constant-time `AdmissionKey` comparison.
- **Still open:** task 3.2 (invite display, unchecked), Android listener and NSD (2.x), gate scenarios (4.x), and everything that waits on alpha-connection-model 5.2/5.3/6.2/6.3.
- **Known limits of the page token:** one-shot cookie claim, a first-GET race, cookies are not port-isolated, and a lost cookie needs a restart of the server.
- **Decided against:** binding the LAN port to the one detected address (review M7; see design.md, discarded alternatives).

# Status assessment: offline LAN (2026-12-06)

Checked on `main` at `bac9433e`. Evidence: code reading plus `scripts/cargo.sh test -p guardedsleep-relay -p guardedsleep-server -p guardedsleep-sim` (all green, run under the medium slot) and `just smoke` (2 passed).

## What works today

- **Same Wi-Fi, internet available, through the project or an own `wss://` server:** works as far as alpha-connection-model is built (relay, server and sim suites, smoke test; the core mailbox set and sealed envelopes are built).
- **Same Wi-Fi, no internet, Android to Android:** does **not** work. There is no listener, no NSD and no guarded connection factory in `apps/android`; `usesCleartextTraffic` is a plain per-build-type flag; `PairingPayload.kt` can parse an `l:` entry, but nothing serves it.
- **Same Wi-Fi, no internet, Android to PC (local PC mode):** does **not** work. The server half exists (see below), but no client can join a LAN relay: neither the core link, the web driver nor Android handles the relay's `challenge` or sends `admit` (`encode_admit` was used only by server tests), the invite never gets a LAN address, and the web client does not detect local mode.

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

## Permissions for the pinned target SDK (task 2.2, 2026-12-06)

Pins: `targetSdk` 36, `compileSdk` 37, `minSdk` 26 (`apps/android/build-logic/.../Conventions.kt`). Docs: [NSD](https://developer.android.com/develop/connectivity/wifi/use-nsd), [Wi-Fi permissions](https://developer.android.com/develop/connectivity/wifi), [security config](https://developer.android.com/privacy-and-security/security-config). Nothing was added to a manifest: no code uses these yet.

- **`ACCESS_WIFI_STATE`:** not needed. It only gates `WifiManager` reads (SSID, connection info). The listener address comes from `ConnectivityManager` link properties, covered by `ACCESS_NETWORK_STATE`, which is already declared.
- **`CHANGE_WIFI_MULTICAST_STATE`:** needed in task 2.1/2.3 only if the code takes a `WifiManager.MulticastLock` (some devices drop mDNS packets without one; the browse in 2.3 is the likely user). It is a normal, install-time permission. Add it, and its line in `scripts/poc/release-permissions.txt`, in the task that first takes the lock. `NsdManager` itself needs no permission beyond `INTERNET`.
- **Local-network runtime permission:** `android.permission.ACCESS_LOCAL_NETWORK` exists in the compileSdk 37 `android.jar`, but it is enforced only for apps that target API 37 or later (to be confirmed against the platform doc when the target moves; the pin is 36). Nothing to do now. When `targetSdk` moves to 37, the offline LAN path (listener, NSD browse, `ws://` to a private address) needs the runtime prompt, a setup checklist row and an entry in the release allow-list; track it with that bump. `NEARBY_WIFI_DEVICES` is not needed (no Wi-Fi scanning or Wi-Fi Direct).
- **`add-android-release` 1.4:** no edit. Its expected set is the allow-list file that `split-android-modules` archived, and it stays right after 2.1/2.3 as long as those tasks add their line when they add a permission. There was also no cleartext assertion in `scripts/poc/release-check.sh` to replace; the release-APK safety for cleartext is now `ConnectionFactoryGuardTest` (one construction site) plus the existing `debuggable=false`, permission and surface checks, which are unchanged.

## State after the branch `feat/offline-lan`

Built: 1.1 (`gs-relay-admit/2`), 3.1 (browser opening; the rest existed), 2.2 (private-address check, guarded factory, permissive config), and the core halves of 1.2 (LAN mailbox admits; NSD candidates and the 4-per-minute budget). LAN use is still **not** possible end to end: no platform opens or serves a LAN mailbox (2.1, 3.2, blocked on alpha-connection-model 5.2 and 6.2), the invite carries no LAN address, and 1.2's presence encoding is undecided.
