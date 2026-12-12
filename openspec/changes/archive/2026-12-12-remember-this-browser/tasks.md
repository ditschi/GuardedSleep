# Tasks

These are briefs for the `implementer` sub-agent.

- **Slice workflow:**
  - Every slice starts with a red test at the seam named in design D18:
    - Vitest controller tests with an in-memory fake `RememberStore` and a fake lock (`apps/web/src/lib/platform/web-controller-remember.test.ts`, new);
    - Vitest sealing unit tests with Node's WebCrypto (`apps/web/src/lib/platform/sealed-record.test.ts`, new), under slice 2's acceptance test;
    - Vitest Settings screen tests (`apps/web/src/screens/settings-remember.test.ts`, new, in the style of `settings-browser-alert.test.ts`);
    - Playwright in Chromium (`apps/e2e/tests/22-web-remember-browser.spec.ts`, new; `21-web-pairing-storage.spec.ts` kept and extended).
  - The test carries the marker `spec: web-client/<scenario-slug>`; the slug is the scenario title in kebab case.
  - The implementer stops after the red test. The planner checks that it fails for the right reason before the implementation starts (AGENTS.md §10). A guard test for unchanged behaviour (switch off) needs no red stop.
  - A slice ends with a commit with the test green. After each slice run `just test-affected` and `just code-health --changed`.
- **Layer rules:**
  - Platform only: `remember-store.ts` (IndexedDB, Web Locks, probe, one promise chain), `sealed-record.ts` (WebCrypto), a `RememberKeeper` next to `PairingKeeper`; `WebController` calls the keeper and takes the store as an optional dependency, wired in `index.ts`. Keep `web-controller.ts` from growing (code-health).
  - State: `SettingsState.rememberBrowser: "off" | "on" | "unavailable" | "other_tab"` and a controller action to set it; the UI reads only contract state.
  - No new dependency (no `fake-indexeddb`), no CSP change, no change to the Rust core, the bindings or Android.
  - Never `localStorage`, `sessionStorage`, the Cache API, cookies or the URL for anything of the pairing, in any state.
  - Copy lives only in `locales/*.json` (en master, machine translations for the other 19); none of the new keys is critical. Stable test ids only; never select by copy.
  - Logs and console output carry fixed message keys only; never the record, the PSK, the parent secret or a name.

## 1. Slice: the switch appears, default off stays exactly as today, unsafe origins are unavailable

Scenarios:

- `web-client/off-by-default`
- `web-client/page-reload`
- `web-client/no-pairing-storage-added`
- `web-client/storage-unavailable`
- `web-client/loopback-origin`

Tasks:

- [x] 1.1 Guard (no red stop): extend `apps/e2e/tests/21-web-pairing-storage.spec.ts` so that after pairing, renaming and reloading with the switch untouched `indexedDB.databases()` is empty; add a Vitest controller case: with the switch off the fake store sees no call other than the start-up existence check, and no `Storage.setItem` call contains pairing material. Keep the existing markers.
- [x] 1.2 Red: Settings screen test: as parent and as baby the switch `settings_remember_browser` is present, off, and the disclosure `settings_remember_browser_disclosure` is shown; with a probe that reports no secure context, local PC mode (`isLocalMode`, D32) or an `indexedDB.open` that throws, the switch is disabled with `settings_remember_browser_unavailable` and the controller writes no pairing material anywhere. Playwright: an init script that makes `indexedDB.open` throw gives the disabled switch.
- [x] 1.3 Green: the locale keys (en master plus the 19 machine translations, through the catalogue and `just gen`):
  - `webScreens.settings.rememberBrowser.label` "Remember this browser";
  - `webScreens.settings.rememberBrowser.disclosure` "Anyone who uses this browser profile or its extensions can listen to the baby device. Turn this on only on your own device.";
  - `webScreens.settings.rememberBrowser.mayDelete` "The browser may delete it, for example in a private window or after a week without a visit.";
  - `webScreens.settings.rememberBrowser.unavailable` "This browser can't remember the connection here. It still works until you close this page.";
  - `webScreens.settings.rememberBrowser.otherTab` "GuardedSleep is open in another tab.".
    Add the switch and hints under "Name of this device" in `SettingsScreen.svelte`, the `SettingsState` field, the probe (secure context, local PC mode (D32), `crypto.subtle`, `indexedDB`, `navigator.locks`) and the existence check of D13/D28 (`indexedDB.databases()`, aborted upgrade as fallback) in `remember-store.ts`. Verify in Chromium that neither check leaves a database.
- [x] 1.4 Commit.

## 2. Slice: remember on, a reload restores the row, one tab, ciphertext only

Scenarios:

- `web-client/parent-reload-with-the-switch-on`
- `web-client/baby-reload-with-the-switch-on`
- `web-client/no-automatic-start-after-a-reload`
- `web-client/turned-on-while-paired`
- `web-client/persistent-storage-requested`
- `web-client/only-ciphertext-in-the-database`
- `web-client/second-tab`

Tasks:

- [x] 2.1 Red, guard first: the database dump helper in `22-web-remember-browser.spec.ts` decodes every `ArrayBuffer` and typed array as UTF-8 and latin1 and searches the PSK in base64url, standard base64, hex and raw bytes, "Nursery" and the parent secret; it asserts the record shape `{id, v, iv (12 bytes), ct}` and that `ct` does not decode to JSON. Run it once against a deliberately plaintext fake store (a test-only page hook) and show it red (D26).
- [x] 2.2 Red: controller test with the fake store: switch on, pair as parent, name "Nursery", build a new controller on the same fake store: `paired`, `pairedRole`, `peerName` and `lastUsedDay` restored, `appState.role` still null, no monitoring started until `startConnection("parent", "web")`, which uses the restored PSK and URLs; the same for the baby; turning on while paired writes at once; `persist` called once, a refusal keeps the switch on; a fake lock that is held gives `other_tab`, no restore and no write. Unit tests in `sealed-record.test.ts`: round trip of the D11 record; the key has `extractable: false` and `exportKey` rejects; ten seals give ten different 96-bit IVs; a changed byte, another key, another id (AAD) or `v: 2` fail; a missing or malformed field fails like a bad tag. Playwright: parent and baby pages of the dual harness with the switch on, reload, the row is shown, a tap connects without a scan; then about 20 reloads in a loop, each showing the row; the dump of 2.1 passes; two pages in one context: the second shows no row and the disabled switch with `settings_remember_browser_other_tab`, and after the first closes a reload of the second restores the row.
- [x] 2.3 Green: `sealed-record.ts` (AES-256-GCM, AAD `"guardedsleep remembered pairing v1|" + id`, field-by-field parsing), `RememberKeeper`, the IndexedDB adapter (create on turn-on, key generation, one promise chain), the Web Lock in every tab (`signal: AbortSignal.timeout(1500)`, held for the page's lifetime, D24), restore awaited in `createController`, write on completed pairing.
- [x] 2.4 Commit.

## 3. Slice: write-through of updates

Scenarios:

- `web-client/updates-are-remembered`
- `web-client/rename-is-remembered`
- `web-client/never-another-storage`

Tasks:

- [x] 3.1 Red: controller test: `keepMailboxes`, `keepParentSecret`, the pin window end, rename (role screen and monitor More entry) and use (`lastUsedDay`) each write the record; after a restore the next run uses the new mailbox set and the pinned secret; no `Storage.setItem` call holds the PSK or a name. Playwright: with the switch on, rename to "Nursery", reload, dump `localStorage`, `sessionStorage`, caches, cookies and the URL with the decoding helper of 2.1: none contains the PSK, "Nursery" or a room id.
- [x] 3.2 Green: write-through calls from the controller paths into the keeper.
- [x] 3.3 Commit.

## 4. Slice: off, Forget, Forget all and role change delete

Scenarios:

- `web-client/turned-off`
- `web-client/forget-deletes-the-remembered-pairing`
- `web-client/role-change-deletes-the-remembered-pairing`
- `web-client/forget-in-the-browser`

Tasks:

- [x] 4.1 Red: controller test: off deletes the database (the fake records the delete) and keeps the in-memory pairing; Forget and `forgetAll` delete the whole database and keep the switch on, and the next pairing re-creates it under a fresh key (D30); **after a restore with `appState.role` null**, `chooseRole("baby")` (and "Set up new devices" for the baby) forgets the parent pairing and deletes the database, and a new baby pairing is written with `pairedRole` baby (D22); a rename followed at once by Forget leaves no record (ordering). Playwright: off removes `guardedsleep-remembered` from `indexedDB.databases()`; after a reload no row.
- [x] 4.2 Green: `chooseRole` compares against `pairedRole` (`if (this.appState.paired && this.pairedRole !== role) this.forgetPairing()`); one delete path for off, Forget, Forget all and role change.
- [x] 4.3 Commit.

## 5. Slice: unreadable store and transient errors

Scenarios:

- `web-client/unreadable-store`
- `web-client/transient-read-error-keeps-the-data`

Tasks:

- [x] 5.1 Red: controller test: a record that fails with `OperationError`, an unknown `v` or a malformed field deletes the database, state `off`, no row, no dialog; a read that fails with `UnknownError`, `QuotaExceededError` or an aborted transaction gives state `unavailable`, no row and no delete (D29); no console output contains the PSK or the name on either path. Playwright: a tampered record (rewritten through the page) gives no row and no database after the reload.
- [x] 5.2 Green: the D16/D29 error classification.
- [x] 5.3 Commit.
- [x] 5.4 Manual check row in `docs/contributing/alpha-hardware-test.md`: Firefox and Safari (macOS and iOS): switch on, reload, browser restart, private window closed and reopened (D15), second tab, off.

## 6. Docs and guardrails

- [x] 6.1 AGENTS.md §7.2: web memory only unless "Remember this browser" is on; then IndexedDB only, AES-256-GCM ciphertext under a non-extractable WebCrypto key; never `localStorage`, `sessionStorage`, the Cache API, cookies or URLs; not on loopback origins; name the new tests next to the existing storage tests.
- [x] 6.2 AGENTS.md §7.3, as parity (D25): at-rest pairing material uses AES-GCM under a non-extractable platform key, the Android Keystore on Android and WebCrypto on the web; not transport crypto, never in the core.
- [x] 6.3 AGENTS.md §9: a row "Remember this browser (web)": built by this change, opt-in, one pairing, no auto-start, no expiry (auto-forget `IDEA`), unavailable on loopback origins (remembered local mode `IDEA`).
- [x] 6.4 `docs/concept/threat-model.md`: asset table, browser section, risk row and an extension row per design D4 (profile users, same-user malware, extensions at any time, XSS on any visit); claim only what D25 claims, no shredding.
- [x] 6.5 `docs/legal/privacy-policy.md`: the web pairing record is stored on the device only when the user turns the switch on, encrypted, and deleted by off, Forget or role change.
- [x] 6.6 Website (D27): `apps/site/src/content/docs/privacy.mdx` (the pairing record row "memory only and lost on reload (web)") and the landing sentence "memory only in the browser" in `apps/site/src/landing/en.html` and every site locale JSON, for example "…memory only in the browser unless you turn on Remember this browser"; site translations stay marked as AI-generated. Grep README.md and SECURITY.md once more.
- [x] 6.7 `docs/backlog.md`: the web-parity `IDEA` no longer says the web holds pairings in memory only; add `IDEA` items for the one-time offer after pairing (D1), auto-forget after N unused days (D7) and a hint after the browser forgot the connection (Critical review M8).

## 7. Closing checks

- [x] 7.1 `git fetch && git rebase origin/main`, then `just test-affected`, `just lint-code`, `just fmt-check`, `just spec-check` and `just e2e` (or SKIPPED with the reason).
- [x] 7.2 `refactor-scout` in diff mode against `origin/main`; accepted findings go to the implementer.
- [x] 7.3 Open the PR **without auto-merge** (D9); the description lists the security-model change and the open owner questions, D10 first (one remembered pairing, not Android's list of 5), then D1 offer, D4 acceptance, D7 auto-forget, D12 no auto-start, D14 one tab, D23 loopback, the disclosure wording, M8 hint.
- [x] 7.4 Rollback note in the PR (D31): a revert keeps one start-up line `indexedDB.deleteDatabase("guardedsleep-remembered")` in `index.ts`.
- [x] 7.5 Owner OK (2026-12-12): confirm the example map (`proposed:` → `confirmed:`) with the owner's answers; at archive, the requirement name "Pairing material in memory only" stays (D20: renaming churns the spec history for no behaviour change); then archive.
