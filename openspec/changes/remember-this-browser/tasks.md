# Tasks

These are briefs for the `implementer` sub-agent.

- **Slice workflow:**
  - Every slice starts with a red test at the seam named in design D18:
    - Vitest controller tests with an in-memory fake `RememberStore` and a fake lock (`apps/web/src/lib/platform/web-controller-remember.test.ts`, new);
    - Vitest sealing tests with Node's WebCrypto (`apps/web/src/lib/platform/sealed-record.test.ts`, new);
    - Vitest Settings screen tests (`apps/web/src/lib/screens/settings-remember.test.ts`, new, in the style of the existing screen tests);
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

## 1. Slice: default off stays exactly as today

Scenarios:

- `web-client/off-by-default`
- `web-client/page-reload`
- `web-client/no-pairing-storage-added`

Tasks:

- [ ] 1.1 Guard (no red stop): extend `apps/e2e/tests/21-web-pairing-storage.spec.ts` so that after pairing, renaming and reloading with the switch untouched `indexedDB.databases()` is empty; add a Vitest controller case: with the switch off the fake store sees no call other than the start-up existence check, and no `Storage.setItem` call contains pairing material. Keep the existing markers.
- [ ] 1.2 Red: Settings screen test: as parent and as baby the switch `settings_remember_browser` is present, off, and the disclosure `settings_remember_browser_disclosure` is shown.
- [ ] 1.3 Green: the locale keys (en master plus the 19 machine translations, through the catalogue and `just gen`):
  - `webScreens.settings.rememberBrowser.label` "Remember this browser";
  - `webScreens.settings.rememberBrowser.disclosure` "Anyone who uses this browser profile can listen to the baby device. Turn this on only on your own device.";
  - `webScreens.settings.rememberBrowser.mayDelete` "The browser may delete it, for example in a private window or after a week without a visit.";
  - `webScreens.settings.rememberBrowser.unavailable` "This browser can't remember the connection here. It still works until you close this page.";
  - `webScreens.settings.rememberBrowser.otherTab` "GuardedSleep is open in another tab.".
    Add the switch and hints under "Name of this device" in `SettingsScreen.svelte`, the `SettingsState` field, and the existence check of D13 (open, abort the upgrade) in `remember-store.ts`.
- [ ] 1.4 Commit.

## 2. Slice: sealing

Scenarios:

- `web-client/only-ciphertext-in-the-database`
- `web-client/unreadable-store`

Tasks:

- [ ] 2.1 Red: `sealed-record.test.ts`: round trip of the D11 record; a generated key has `extractable: false` and `exportKey` rejects; ten seals give ten different 96-bit IVs; a changed byte, another key, another id (AAD) or `v: 2` fail; a missing or malformed field fails like a bad tag; the plaintext never contains fields outside D11.
- [ ] 2.2 Green: `sealed-record.ts` (AES-256-GCM, AAD `"guardedsleep remembered pairing v1|" + id`, field-by-field parsing).
- [ ] 2.3 Commit.

## 3. Slice: remember on, reload restores the row, no auto-start

Scenarios:

- `web-client/parent-reload-with-the-switch-on`
- `web-client/baby-reload-with-the-switch-on`
- `web-client/no-automatic-start-after-a-reload`
- `web-client/turned-on-while-paired`
- `web-client/persistent-storage-requested`

Tasks:

- [ ] 3.1 Red: controller test with the fake store: switch on, pair as parent, name "Nursery", build a new controller on the same fake store: `paired`, `pairedRole`, `peerName` and `lastUsedDay` restored, no monitoring started until `startConnection("parent", "web")`, which uses the restored PSK and URLs; the same for the baby; turning on while paired writes at once; `persist` called once, a refusal keeps the switch on. Playwright `22-web-remember-browser.spec.ts`: parent and baby pages of the dual harness with the switch on, reload, the row is shown, a tap connects without a scan.
- [ ] 3.2 Green: `RememberKeeper`, the IndexedDB adapter (create on turn-on, key generation, one promise chain), restore awaited in `createController`, write on completed pairing.
- [ ] 3.3 Commit.

## 4. Slice: write-through of updates

Scenarios:

- `web-client/updates-are-remembered`
- `web-client/rename-is-remembered`
- `web-client/never-another-storage`

Tasks:

- [ ] 4.1 Red: controller test: `keepMailboxes`, `keepParentSecret`, the pin window end, rename (role screen and monitor More entry) and use (`lastUsedDay`) each write the record; after a restore the next run uses the new mailbox set and the pinned secret; no `Storage.setItem` call holds the PSK or a name. Playwright: with the switch on, rename to "Nursery", reload, dump `localStorage`, `sessionStorage`, caches, cookies and the URL: none contains the PSK, "Nursery" or a room id; the database dump holds only the key object and `{id, v, iv, ct}`.
- [ ] 4.2 Green: write-through calls from the controller paths into the keeper.
- [ ] 4.3 Commit.

## 5. Slice: off, Forget, Forget all and role change delete

Scenarios:

- `web-client/turned-off`
- `web-client/forget-deletes-the-remembered-pairing`
- `web-client/role-change-deletes-the-remembered-pairing`
- `web-client/forget-in-the-browser`

Tasks:

- [ ] 5.1 Red: controller test: off deletes the database (fake records the delete) and keeps the in-memory pairing; Forget and `forgetAll` delete the record and keep the switch on; picking the other role deletes it; a rename followed at once by Forget leaves no record (ordering). Playwright: off removes `guardedsleep-remembered` from `indexedDB.databases()`; after a reload no row.
- [ ] 5.2 Green.
- [ ] 5.3 Commit.

## 6. Slice: unavailable storage, private window, unreadable store

Scenarios:

- `web-client/storage-unavailable`
- `web-client/private-window`
- `web-client/unreadable-store`

Tasks:

- [ ] 6.1 Red: controller and Settings tests with a store whose probe fails (no `crypto.subtle`, `indexedDB.open` throws, no `navigator.locks`): state `unavailable`, switch disabled with the hint, pairing works in memory, nothing written to any storage. A store whose record fails to decrypt: the database is deleted, state `off`, no row, no dialog, and no console output contains the PSK or the name. Playwright: an init script that makes `indexedDB.open` throw gives the disabled switch; a tampered record (rewritten through the page) gives no row and no database after the reload. The private-window scenario is covered by the manual browser check (7.4) because Playwright contexts are already ephemeral.
- [ ] 6.2 Green: the probe and the D16 delete path.
- [ ] 6.3 Commit.

## 7. Slice: one tab

Scenarios:

- `web-client/second-tab`

Tasks:

- [ ] 7.1 Red: controller test with a fake lock that is held: state `other_tab`, no restore, no write, switch disabled with the hint. Playwright: two pages in one context; the second shows no row and the disabled switch; after the first page closes, a reload of the second restores the row.
- [ ] 7.2 Green: the exclusive Web Lock `guardedsleep-remembered` (`ifAvailable`, held for the page's lifetime).
- [ ] 7.3 Commit.
- [ ] 7.4 Manual check row in `docs/contributing/alpha-hardware-test.md`: Firefox and Safari (macOS and iOS): switch on, reload, browser restart, private window closed and reopened, second tab, off.

## 8. Docs and guardrails

- [ ] 8.1 AGENTS.md §7.2: web memory only unless "Remember this browser" is on; then IndexedDB only, AES-256-GCM ciphertext under a non-extractable WebCrypto key; never `localStorage`, `sessionStorage`, the Cache API, cookies or URLs; name the new tests next to the existing storage tests.
- [ ] 8.2 AGENTS.md §7.3: AES-256-GCM through WebCrypto only for this store at rest in the web client; not transport crypto, never in the core.
- [ ] 8.3 AGENTS.md §9: a row "Remember this browser (web)" — built by this change, opt-in, one pairing, no auto-start, no expiry (auto-forget `IDEA`).
- [ ] 8.4 `docs/concept/threat-model.md`: asset table, browser section and risk row per design D4 (profile users, same-user malware, XSS on any visit).
- [ ] 8.5 `docs/legal/privacy-policy.md`: the web pairing record is stored on the device only when the user turns the switch on, encrypted, and deleted by off, Forget or role change.
- [ ] 8.6 `docs/backlog.md`: the web-parity `IDEA` no longer says the web holds pairings in memory only; add `IDEA` items for the one-time offer after pairing (D1) and auto-forget after N unused days (D7).

## 9. Closing checks

- [ ] 9.1 `git fetch && git rebase origin/main`, then `just test-affected`, `just lint-code`, `just fmt-check`, `just spec-check` and `just e2e` (or SKIPPED with the reason).
- [ ] 9.2 `refactor-scout` in diff mode against `origin/main`; accepted findings go to the implementer.
- [ ] 9.3 Open the PR **without auto-merge** (D9); the description lists the security-model change and the open owner questions (D1 offer, D4 acceptance, D7 auto-forget, D12 no auto-start, D14 one tab, the disclosure wording).
- [ ] 9.4 After the owner merges: confirm the example map (`proposed:` → `confirmed:`) with the owner's answers, then archive.
