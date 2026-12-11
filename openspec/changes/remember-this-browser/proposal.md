# Proposal

## Why

The web client keeps the pairing in page memory only (`web-client` "Pairing material in memory only", AGENTS.md §7.2). On 2026-12-11 the owner reloaded a paired browser: the browser had lost the connection, while the phone still listed it. The only way back was a new scan on both devices. For a laptop that serves as the parent device every evening, or as the baby device in the nursery, that is a scan per reload, per browser update and per closed tab.

The owner chose an opt-in "Remember this browser" (2026-12-11) and delegated every further decision to the planner (2026-12-12, owner review pending). This changes the security model for the web client: with the switch on, pairing material lies on disk in the browser profile. The Security Architect and Critical Reviewer roles apply (AGENTS.md §6).

## What Changes

- **A switch "Remember this browser" in Settings, off by default, on both roles.** It sits in the group "This device" under "Name of this device". A short disclosure is always visible under it: anyone who uses this browser profile or its extensions can listen to the baby device; turn it on only on your own device.
- **With the switch on, the one pairing of the page survives a reload.** The role screen shows its connection row again, with its name and "Used today"; a tap on the row starts monitoring without a scan. Nothing starts by itself after a reload.
- **Stored only in IndexedDB, only as ciphertext.** The browser generates a non-extractable AES-256-GCM key that stays in IndexedDB as a key object; the pairing record (role, PSK, mailbox addresses, parent secret, pin window end, connection name, last-used day) is stored only encrypted under it. Never in `localStorage`, `sessionStorage`, the Cache API, cookies or the URL.
- **Deleting is easy and complete.** Turning the switch off deletes the database with the key. Forget, Forget all and a role change delete it the same way.
- **No fallback.** Where the browser cannot store safely (blocked site data, no secure context, no Web Locks, or a loopback origin such as local PC mode, which other local software shares), the switch is disabled with a hint and the pairing stays in memory, as today. A second tab of the same browser does not take over the remembered pairing.
- **Default off is a guarantee.** With the switch off, behaviour and storage are exactly as today; the existing storage tests stay and gain a check that no database exists.

Out of scope:

- more than one pairing per browser page (web parity, backlog `IDEA`);
- remembering "Name of this device", the TURN entry, the session alert style or the connected-since-start flag;
- an automatic start after a reload;
- expiry or auto-forget after a time (key rotation is `DEFERRED`, AGENTS.md §9);
- a passphrase or WebAuthn unlock (see design, Discarded alternatives);
- any Android, core or binding change.

Tier: **T0** (alpha). Backlog: owner pick 2026-12-11; takes the WIP place freed by the archive of `alpha-connection-model`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `web-client`:
  - "Pairing material in memory only" becomes "memory only unless Remember this browser is on", with the never-other-storage guarantee as a scenario;
  - new requirements "Remember this browser" (opt-in, reload, no auto-start), "Remembered pairing contents", "Deleting the remembered pairing" and "Remember this browser without a safe store" (unavailable storage, one tab, unreadable store);
  - "The browser connection row" and "Navigation parity with the app" keep their memory-only statements for the switch off and allow the encrypted record when it is on.

`i18n` gains keys but no requirement change. `device-setup` (TURN entry memory only on the web) and `link-supervision` (connected-since-start memory only on the web) stay as they are.

## Impact

- `apps/web` platform:
  - a `RememberStore` port and its IndexedDB + WebCrypto adapter (`remember-store.ts`, `sealed-record.ts`);
  - `WebController` restores at start, writes through on pairing, mailbox update, parent pin, rename and use, and deletes on off, Forget, Forget all and role change;
  - `index.ts` wires the adapter.
- `apps/web` UI: the switch, the disclosure and the unavailable and other-tab hints in `SettingsScreen.svelte`; `AppState`/`SettingsState` gain the switch state.
- New copy in `locales/*.json` (en master, machine translations for the other 19); no critical key.
- No new dependency, no CSP change (IndexedDB and WebCrypto are not governed by CSP).
- Docs: AGENTS.md §7.2, §7.3 and §9, `docs/concept/threat-model.md`, `docs/legal/privacy-policy.md`, the website privacy page and landing sentence.
- Tests: Vitest for the controller and the sealing; Playwright for reload with the switch on, the default-off storage test kept and extended.
- Persona impact: a parent who uses a laptop every night (Persona B) and a spare laptop as the baby device. The trade-off: anyone with access to that browser profile can resume monitoring.
- The PR opens without auto-merge; the owner merges after review (planner decision D9).
