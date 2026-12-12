# Design

## Context

See proposal.md for the motivation. The owner picked the opt-in on 2026-12-11 and delegated every further decision to the planner on 2026-12-12; all decisions below are **planner decisions, owner review pending**.

What exists today (`apps/web/src/lib/platform`):

- `PairingKeeper.stored` (`pairing-keeper.ts`) holds the one `StoredPairing` of the page: `pskB64Url`, `urls`, `pairedBefore`, `parentSecret`, `pinUntilS`. It is set when the first verification completes (`complete`) and updated by `keepParentSecret` and `keepMailboxes`; `forget()` clears it.
- `WebController` (`web-controller.ts`, about 1 300 lines) adds what the row needs: `pairedRole`, `lastUsedDay` and `appState.peerName` (the connection name). The web keeps one pairing per page (`WEB_CONNECTION_CAPS = { parent: 1, baby: 1 }`, connection id `"web"`). `chooseRole` to the other role calls `forgetPairing()`. `forgetConnection` and `forgetAll` refuse while monitoring.
- `beginMonitoring` starts a run from `keeper.stored`; nothing starts by itself.
- Persisted settings use `localStorage` and hold no pairing material: theme, night settings, alarm tone (`main.ts`, `SettingsScreen.svelte`, `alarm-tone.ts`) and the alert default and seen warnings (`alert-setting.ts`, injected as `alertStorage` in `index.ts`).
- `createController` in `index.ts` is already async (it awaits the WASM core).
- Settings (`SettingsScreen.svelte`) has a top level with the connection block, the group "This device" (`settings_group_phone`), its rows and "Name of this device" (`settings_device_name`).
- Storage tests: `web-controller.test.ts` ("never writes the key to storage…", `web-client/no-pairing-storage-added`) and `apps/e2e/tests/21-web-pairing-storage.spec.ts` (dumps `localStorage`, `sessionStorage`, every IndexedDB database, the Cache API and cookies after pairing and after a reload).
- The CSP (`apps/web/csp/csp.ts`) has `default-src 'self'`, `script-src 'self' 'wasm-unsafe-eval'`, a narrow `connect-src` and Trusted Types.
- Playwright runs Chromium only (`apps/e2e/playwright.config.ts`).

## Goals / Non-Goals

**Goals:**

- A reload, browser restart or closed tab no longer costs a new scan, for a user who chose it.
- With the switch off, nothing changes, and the tests prove it.
- With the switch on, the material lies only in one place, only encrypted, and one action deletes it completely.

**Non-Goals:**

- Protection against someone who can use the browser profile (see Threat model). That needs an unlock secret, which the owner's "keep it simple" opt-in does not ask for (Discarded alternatives).
- More than one pairing per page, an automatic start, expiry.
- Any change in the Rust core, the bindings, Android or the CSP.

## Decisions

The decision numbers match the planner's decision log (D1–D9 by the planner, D10–D21 forced by the code and added while writing this change).

### D1, D17: One switch in Settings, off by default, disclosure always visible

- [x] **Option A: switch in Settings, under "Name of this device", both roles**
      Pros: one place, no change to the pairing flow, the same for parent and baby; off by default is easy to prove.
      Cons: a user who never opens Settings meets the reload problem again.
- [ ] **Option B: a one-time offer after the first pairing**
      Pros: users find it.
      Cons: a decision with a security cost at the moment the user is busy pairing; one more screen in the 3 AM flow.

**Recommendation:** A (D1). The offer (B) is noted for owner review. The disclosure (D8) is visible in both states, without a confirmation dialog (D17). Turning the switch off deletes only the remembered copy; the page keeps the pairing in memory until it closes (D17).

### D2, D10, D11: What is remembered

The web holds one pairing per page, so one is remembered (D10; the "up to 5" of D2 does not exist on the web). Records are keyed by connection id (`"web"`), so web parity (backlog `IDEA`) can store more later without a format change.

The record holds exactly what a resumed run and the row need (D11): the role it was made for, `pskB64Url`, `urls`, `pairedBefore`, `parentSecret`, `pinUntilS`, the connection name and `lastUsedDay`.

Not remembered, because none is needed to resume and their specs keep them memory only (D11):

- "Name of this device" (sent only in a first verification);
- the TURN entry (`device-setup`);
- the connected-since-start flag (`link-supervision`), so a resumed run starts quietly as after a new start;
- the session alert style.

### D3: Storage and encryption

- [x] **Option A: IndexedDB with a non-extractable WebCrypto key**
      Pros: the raw key never reaches a script, so record-level exports, DevTools and storage viewers show only ciphertext; on Safari (Apple platforms) WebKit wraps stored keys with a Keychain key, which is real protection against a disk copy; the same pattern as Android (AES-GCM under a Keystore key); structured clone of a `CryptoKey` into IndexedDB is supported in Chromium, Firefox and Safari; no dependency; no user secret to enter.
      Cons: the key lies next to the data in the same database, so on Chromium and Firefox a copy of the profile files decrypts; it protects nothing against the profile's user (Threat model). Leftovers after deletion depend on the browser's storage engine; we make no shredding claim.
- [ ] **Option B: IndexedDB in plaintext**
      Pros: simplest.
      Cons: every viewer, export and dump shows the PSK; no protection on Safari either; breaks the parity with Android's at-rest pattern.

**Recommendation:** A. Details:

- Database `guardedsleep-remembered`, version 1, two object stores: `key` (one entry, the `CryptoKey`) and `pairings` (records by connection id).
- Key: `crypto.subtle.generateKey({ name: "AES-GCM", length: 256 }, false, ["encrypt", "decrypt"])`.
- Record: `{ id, v: 1, iv, ct }`. `ct` is AES-GCM over the JSON of the D11 fields, with a fresh 96-bit IV from `crypto.getRandomValues` per write and the additional data `"guardedsleep remembered pairing v1|" + id`, so a record moved to another id or another format version fails.
- The decrypted JSON is parsed field by field (unknown fields ignored, a missing or malformed field fails like a bad tag).
- All store operations of a page run on one promise chain, so a Forget never races a pending write.
- The sealing lives in a pure module (`sealed-record.ts`), the IndexedDB access in `remember-store.ts`; both in the platform layer, behind the `RememberStore` port that `WebController` takes as an optional dependency (like `alertStorage`).
- AES-GCM is used here only for data at rest, through WebCrypto; it is not transport crypto, and the core is not involved. AGENTS.md §7.3 is worded as parity with Android (D25): at-rest pairing material uses AES-GCM under a non-extractable platform key, the Android Keystore on Android and WebCrypto on the web.
- Records are stored with `iv` and `ct` as `ArrayBuffer`s.

### D4: Threat model (honest)

| Adversary                                                                                                        | Before (memory only)                                  | With the switch on                                                                                                                                                                                                                                                                            |
| ---------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Someone who opens the same browser profile (shared laptop, family member, thief of an unlocked laptop)           | Nothing after the tab closed                          | **Can resume monitoring and listen.** Mitigation: opt-in, disclosure, Forget and off delete everything. This is the accepted cost.                                                                                                                                                            |
| Malware or another program running as the same OS user                                                           | Could read process memory during a session            | Can read the profile files. On Chromium and Firefox the serialized key is in the profile's IndexedDB files, so it can decrypt. On Safari (Apple platforms) WebKit wraps serialized keys with a Keychain key, which raises the bar but does not stop same-user code that can use the Keychain. |
| A disk copy or backup of the profile (lost disk, cloud backup of the home directory)                             | Nothing                                               | Same as above per browser; full-disk encryption of the OS is the real protection.                                                                                                                                                                                                             |
| Casual inspection or a record-level export (DevTools, storage viewers, an export of the records without the key) | —                                                     | Sees only ciphertext: the key cannot be exported by script.                                                                                                                                                                                                                                   |
| Leftover bytes after off or Forget (IndexedDB compaction, free pages)                                            | —                                                     | Key and records share one database and one deletion; whether leftovers survive until compaction depends on the browser's storage engine. **We make no shredding claim.**                                                                                                                      |
| Script injection on our origin (XSS)                                                                             | Could read the PSK only while the page held a pairing | Can call `decrypt` with the stored key on **any** visit and read the PSK; it still cannot export the key. Defences unchanged: CSP with Trusted Types and the narrow `connect-src`, which also limits where it could send data.                                                                |
| A browser extension with access to this site                                                                     | Could read the PSK only while a pairing was in memory | Can open the database from a content script and decrypt **at any time**. Page CSP, Trusted Types and `connect-src` do not bind extensions. Mitigation: the disclosure names extensions (D27).                                                                                                 |
| Another origin                                                                                                   | Nothing                                               | Nothing: IndexedDB is per origin. Loopback origins (local PC mode, `http://localhost:8080`) are shared with any other local software on that port, so the switch is unavailable there in alpha (D23).                                                                                         |

What the encryption buys, and no more: (a) on Safari, stored keys are wrapped with a Keychain key, a real protection against a disk copy; (b) casual inspection and record-level exports show ciphertext; (c) parity with Android's at-rest pattern. On Chromium and Firefox a copy of the profile files decrypts.

This weakens AGENTS.md §7.2 for the web client, opt-in only, and is an owner decision under review (D4, D9).

### Browser behaviour of a non-extractable `CryptoKey` in IndexedDB

As of 2026-12; the manual browser check in tasks re-verifies the user-visible parts.

- **Chromium (Chrome, Edge, Brave):** a `CryptoKey` is structured-cloneable into IndexedDB; `extractable: false` is enforced (`exportKey` and `wrapKey` reject). The key material is serialized into the profile's IndexedDB backing store without OS keystore protection. Incognito: IndexedDB lives in memory and is deleted when the last incognito window closes. Storage is "best effort" and can be evicted under storage pressure unless `navigator.storage.persist()` is granted, which Chromium decides by heuristics without a prompt. "Block sites from saving data" makes `indexedDB.open` fail. An installed PWA shares the origin's storage with the browser tab.
- **Firefox:** same structured-clone support and enforcement; the key is serialized into the origin's IndexedDB files in the profile. Private windows support IndexedDB (since Firefox 115) and delete it when the private session ends. `persist()` may show Firefox's own permission prompt; a refusal changes nothing (D6). Web Locks since Firefox 96.
- **Safari / WebKit:** same structured-clone support and enforcement. On Apple platforms WebKit wraps serialized `CryptoKey`s with a per-user master key kept in the Keychain. Intelligent Tracking Prevention deletes all script-writable storage of an origin after 7 days of Safari use without a visit to it (not for a web app added to the Home Screen, which has its own storage). Private windows: IndexedDB works and is deleted when the window closes. Web Locks since Safari 15.4. On iOS every browser is WebKit.
- **Not a secure context** (a LAN address over plain `http://`): `crypto.subtle` is missing, so the switch is unavailable. Local PC mode (`http://localhost:<port>`) is a secure context, but the origin is shared with any other software serving that port, so the switch is unavailable on loopback origins in alpha (D23).

### CSP impact

None. IndexedDB, WebCrypto and Web Locks are not governed by CSP directives; the change adds no script, style, connect or worker source and no inline code, and Trusted Types are unaffected. The CSP remains the main defence against the XSS row of the threat model, and `csp.test.ts` stays as it is.

### D5, D15: Unavailable storage and private windows

- At start and before the switch can be turned on, the adapter probes: secure context, not a loopback host (`localhost`, `127.0.0.1`, `[::1]`; D23), `crypto.subtle`, `indexedDB`, `navigator.locks`, and an open of the database. Any failure makes the switch "unavailable": disabled, with a hint, and the controller never writes elsewhere (D5).
- Private windows cannot be detected reliably (no API; quota heuristics change between versions). The switch works there and the browser deletes the data when the private session ends; the hint says the browser may delete it, for example in a private window or after a week without a visit in Safari (D15, replaces the private-window half of D5).

### D6: Persistent storage

Turning the switch on calls `navigator.storage.persist()` once (when present). The answer is ignored for the switch state; a refusal shows nothing.

### D7: No expiry

The record lives until off, Forget, Forget all, a role change or the browser deletes it. An auto-forget after N unused days (for shared computers) is noted for owner review; key rotation stays `DEFERRED`.

### D12: No automatic start after a reload

After a reload the role screen shows the remembered row and a tap starts, exactly as "Row tap starts in the browser". The web client has no "Connect automatically", and a parent browser needs a user gesture before sound can play. A reload during monitoring therefore ends the session until the tap; the phone treats it as any lost peer.

### D13: Detecting the store without creating it

The switch has no separate flag; it is on exactly when the database exists. Start-up lists databases with `indexedDB.databases()` (Chromium 71+, Safari 14+, Firefox 126+), which creates nothing (D28). Only where that is missing it opens `guardedsleep-remembered` and, when `onupgradeneeded` fires, aborts the version-change transaction; slice 1 verifies in Chromium that both leave no database. Turning the switch on opens it normally (creating it) and generates the key. No flag in `localStorage`, so D3's "IndexedDB only" holds literally and the default-off E2E check can demand "no database at all".

### D14: One tab

Every tab, whether or not the database exists, requests the exclusive Web Lock `guardedsleep-remembered` at start and holds it for its lifetime (`navigator.locks.request(name, { signal: AbortSignal.timeout(1500) }, …)` with a never-settling callback). The wait covers a reload, where the new document can start before the old one released the lock (D24). A tab whose request times out behaves as with the switch unavailable, with the hint "GuardedSleep is open in another tab", and shows no remembered row. Without the lock two tabs would resume one pairing and run two links of it.

### D16: Unreadable store

Only a definite failure deletes the whole database: a missing key, an `OperationError` from AES-GCM, an unknown `v` or a malformed field. The page starts with the switch off and no row, without an error dialog; the user pairs again. A transient error (`UnknownError`, `QuotaExceededError`, an aborted transaction) makes the switch unavailable for this page and keeps the data (D29). Nothing about either failure is logged beyond a fixed message key.

### D18: Testing seams

- **Vitest, controller:** `WebController` with an in-memory fake `RememberStore` (and a fake lock): restore, write-through on every D11 change, no auto-start, deletion paths, unavailable and other-tab states, no `Storage.setItem` call in any case.
- **Vitest, sealing:** `sealed-record.ts` with Node's WebCrypto (`globalThis.crypto.subtle`): round trip, fresh IV per write, AAD binding to id and version, tamper and wrong-key failures, non-extractable key.
- **Vitest, Settings screen:** switch, disclosure, disabled states, `persist` called once.
- **Playwright (Chromium):** reload with the switch on (parent and baby pages of the dual harness, about 20 reloads in a loop for the lock), the database dump, off deletes the database, blocked IndexedDB, second tab; the existing default-off storage test kept and extended with "no database".
- **The dump decodes binary fields (D26):** every `ArrayBuffer` or typed array is decoded as UTF-8 and latin1, and the PSK is searched in base64url, standard base64, hex and raw bytes; the record shape is asserted (`iv` 12 bytes, `ct` not decodable as JSON). This guard goes red first against a deliberately plaintext fake store.
- No new dependency (no `fake-indexeddb`): the IndexedDB adapter is small and runs against the real browser in Playwright.
- Firefox and Safari: a manual row in `docs/contributing/alpha-hardware-test.md`.

### D19, D20, D21: Wording, names and role change

- AGENTS.md §7.2 (web: memory only unless the opt-in is on, then IndexedDB ciphertext only), §7.3 (parity wording, D25) and §9 (a row for the opt-in), `docs/concept/threat-model.md` (asset table, browser section, extension and risk rows), `docs/legal/privacy-policy.md` (the pairing record row and the storage paragraph) and the website (`apps/site/src/content/docs/privacy.mdx` and the landing "memory only in the browser" sentence in every site locale, D27) change in the same PR (D19). README and SECURITY.md are grepped once more before the PR.
- The requirement keeps its name "Pairing material in memory only" (MODIFIED) so existing scenario slugs stay valid (D20). A rename (for example "Pairing material storage in the browser") is a TODO for the archive step.
- A role change forgets the pairing and deletes the remembered record (D21). After a restore `appState.role` stays null (the web persists no role; the row tap sets it), so `chooseRole` compares against `pairedRole`: `if (this.appState.paired && this.pairedRole !== role) this.forgetPairing()` (D22). Otherwise picking the other role after a restore would keep the old pairing, and a new pairing of the other role would be written under the old role.
- Forget, Forget all and a role change delete the whole database, like off; the next write re-creates it with a fresh key while the switch stays on (D30). One delete path instead of two.

### D9: Merge

The PR opens without auto-merge; the owner merges after review (exception to the standing auto-merge rule, because the security model changes).

## Layers

- Platform: `remember-store.ts` (IndexedDB, Web Locks, probe), `sealed-record.ts` (WebCrypto), a small `RememberKeeper` next to `PairingKeeper` that the controller calls, so `web-controller.ts` does not grow by much (code-health).
- State: `SettingsState` gains `rememberBrowser: "off" | "on" | "unavailable" | "other_tab"`; `AppState` needs no new field (the row comes from `paired`, `pairedRole`, `peerName`, `lastUsedDay`).
- UI: the switch and hints in `SettingsScreen.svelte` read only the contract state.
- `createController` awaits the restore before it returns (it already awaits the core), so the role screen never flickers from "no row" to "row".
- Core, bindings, Android: untouched.

## Risks / Trade-offs

- [Someone uses the profile and listens] → opt-in, disclosure always visible, one-step off; accepted as the cost (owner review).
- [XSS gets the PSK on any visit] → CSP and Trusted Types unchanged and tested; `connect-src` narrows exfiltration.
- [The browser evicts the store] → `persist()` asked; the switch then reads off and the row is gone, which is the same as today's behaviour.
- [Firefox shows a prompt for persistent storage] → it follows the user's own tap on the switch; a refusal changes nothing.
- [A write races a Forget] → one promise chain per page.
- [Two tabs] → Web Lock (D14).
- [Async restore adds start-up delay] → one IndexedDB read and one decrypt, a few milliseconds; awaited with the core load.
- [An extension with site access decrypts at any time] → named in the disclosure and the threat model (D27); no technical defence.
- [The web parent is no more reliable than before] → Chrome Memory Saver can discard a background tab and Chrome relaunches after an update; both end monitoring on that browser without an alarm there, as today. The remembered row only saves the scan; it does not make the web parent as reliable as the app. No auto-start (D12) keeps the safe failure: the parent phone's link-loss alarm when the web baby goes away.
- [A stale remembered row] → if the phone forgot the browser, the row offers a start that can never connect, now across days instead of one page life. Forget clears it; an auto-forget belongs with the D7 `IDEA`.
- [The switch silently reads off after D16 or eviction] → the user scans again; a one-line hint on the role screen ("This browser forgot the connection") is an owner UX question, not built.

## Migration Plan

No migration: existing users have no stored data, and the switch starts off. **Rollback** is a known two-step (D31): revert the change except one start-up line in `index.ts`, `indexedDB.deleteDatabase("guardedsleep-remembered")`, so a browser that had the switch on loses the stored pairing on its next visit and §7.2 holds again; that line can go one release later.

## Role review

Run by the planner, 2026-12-12, on proposal, example map, delta spec and this design, against the code. The Critical Review runs separately.

### Product Owner — APPROVED WITH CONCERNS

- `IMPORTANT` Off by default means the owner's symptom (reload loses the connection) stays for every user who never opens Settings. Answer: intended (opt-in is the owner's choice); the one-time offer after the first pairing is listed for owner review (D1), not built.
- `SUGGESTION` A reload of a web baby at night ends monitoring until someone taps (D12). Answer: a reload is a user act, the parent device alarms on link loss as today; an automatic start would need its own safety review.
- `SUGGESTION` "Up to 5" from the owner brief cannot apply on the web (D10). Answer: recorded; the record format is ready for web parity.

### Technical Architect — APPROVED WITH CONCERNS

- `IMPORTANT` Async writes can reorder (a rename write after a Forget would resurrect the record). Answer: one promise chain per page in the adapter (D3), with a controller test that forgets right after a rename.
- `IMPORTANT` Start-up must not render the role screen before the restore, or the row flickers in. Answer: `createController` awaits the restore (Layers).
- `IMPORTANT` Default-off must not create an empty database, or the E2E check "no database" fails and the guarantee is weaker. Answer: aborted upgrade (D13).
- `SUGGESTION` `web-controller.ts` is about 1 300 lines; put the logic in a `RememberKeeper`. Answer: accepted (Layers).
- `SUGGESTION` Only Chromium runs in Playwright. Answer: manual Firefox and Safari row (D18); no new CI job (tooling pause).

### Security / Privacy Architect — APPROVED WITH CONCERNS

- `IMPORTANT` This is a security-model change: with the switch on, anyone with the profile can resume monitoring, and on Chromium and Firefox same-user malware can decrypt. Answer: stated plainly in the threat model and in the disclosure; the owner accepts or rejects it in review; the PR has no auto-merge (D9).
- `IMPORTANT` The XSS exposure grows from "during a session" to "any visit". Answer: accepted; CSP, Trusted Types and `connect-src` unchanged; the threat-model risk row is updated (D19).
- `IMPORTANT` Integrity of the record: bind it to its id and version. Answer: AAD `"guardedsleep remembered pairing v1|" + id` and a fresh 96-bit IV per write (D3); tamper, move and wrong-key tests (slices 2 and 5).
- `IMPORTANT` Error paths must not leak: a failed decrypt or open must not log the record, the PSK or the name. Answer: fixed message keys only; a Vitest asserts that no console output contains the PSK or the name on the failure paths.
- `SUGGESTION` A Forget leaves record leftovers readable until the key is deleted. Answer: superseded by the Critical review (I5, M3): every delete removes the whole database, and no shredding is claimed.
- `SUGGESTION` The UI must not claim "encrypted" protection the user would read as safety. Answer: the copy speaks only of who can listen.
- `SUGGESTION` Auto-forget for shared computers (D7). Answer: listed for owner review.

### UX / Usability Expert — APPROVED WITH CONCERNS

- `IMPORTANT` The unavailable hint must say what still works, without jargon ("secure context", "IndexedDB"). Answer: copy "This browser can't remember the connection here. It still works until you close this page."
- `IMPORTANT` The disclosure must be short enough to read: two sentences, "baby device" wording, no technical terms. Answer: "Anyone who uses this browser profile or its extensions can listen to the baby device. Turn this on only on your own device." (extensions added after the Critical review, I6). "Browser profile" is the plainest term that is still true; the owner may prefer "this browser".
- `SUGGESTION` After turning the switch off while paired, the user may expect the row to vanish at once. Answer: kept (D17); the row disappears on the next reload, which matches today.
- `SUGGESTION` The second-tab hint names the reason; the tab offers nothing to fix it. Answer: acceptable, closing the other tab fixes it.

## Discarded alternatives

- **Memory only plus a "copy pairing" action (keep §7.2 as is; the user re-imports after a reload).** Pros: no disk storage. Cons: the user handles a raw secret in the clipboard and in other apps, which is worse than an encrypted store; it does not fix the reload at 3 AM.
- **`sessionStorage`.** Pros: survives a reload of the same tab. Cons: plaintext, lost on tab close and browser restart (the common case), readable by any script, violates §7.2 literally.
- **A passphrase-wrapped key (PBKDF2/Argon2 from a user passphrase).** Pros: the profile alone does not suffice; real protection on a shared computer. Cons: one more secret to type at every reload, at night; a short passphrase is brute-forced offline from the profile; a forgotten passphrase is a new scan anyway. Against the owner's "simple opt-in".
- **A WebAuthn PRF-wrapped key (passkey or security key unlocks the record).** Pros: hardware-bound, strongest protection. Cons: PRF support is still uneven (Safari and Firefox versions, platform authenticators), a biometric or PIN prompt at every reload, a lost authenticator means a new scan; much more code and test effort for alpha. A possible later step for shared computers.
- **`localStorage`.** Pros: simplest API. Cons: strings only, so the key would have to be extractable raw bytes next to the data; readable by any script; violates §7.2 and the existing tests literally.
- **IndexedDB in plaintext.** See D3 option B.
- **A `localStorage` flag "remember is on".** Unneeded with the aborted-upgrade check (D13) and would add a second storage.
- **Disable the switch in private windows (D5 as first written).** No reliable detection exists (D15).
- **Automatic start after a reload.** See D12.
- **Sealing with the core's XChaCha20-Poly1305 through WASM.** The key would be script-visible bytes stored next to the data, losing the non-extractable property and Safari's Keychain wrapping (Critical review M4).
- **Remember on loopback origins (local PC mode).** The origin `http://localhost:8080` is shared with unrelated local software (D23); a dedicated port or a key held by the local binary is an `IDEA`.
- **A "Private window" spec scenario.** It specifies browser behaviour, not ours, and has no automated test (Critical review I9); D15 and the manual browser row keep it.
- **A persistent-context Playwright test for a real browser restart.** KISS: the scenario says "reloads"; a reload already exercises the on-disk store, and the restart stays in the manual browser row (I10).

## Critical review

Critical Reviewer, 2026-12-12, on the first proposal commit: APPROVED WITH CONCERNS, no CRITICAL. Planner answers:

- I1 (restore leaves `role` null, so a role change keeps the pairing) → accepted: `chooseRole` compares against `pairedRole`; a controller test in slice 4 (D22).
- I2 (loopback origin shared with other local software) → accepted: loopback origins are "unavailable" in alpha; backlog `IDEA` for a remembered local mode (D23).
- I3 (lock races the reload) → accepted: every tab requests the lock with a 1.5 s timeout; the lock moves into the restore slice (2), whose E2E reloads in a loop (D24).
- I4 (the dump guard passes with binary plaintext) → accepted: binary fields decoded, PSK searched in every encoding, record shape asserted; red first against a plaintext fake (D26).
- I5 (shredding overclaimed) → accepted: D3, D4 and the threat model claim only Safari's Keychain wrapping, ciphertext in casual inspection and Android parity; §7.3 worded as parity (D25).
- I6 (extensions missing) → accepted: extension row in D4 and the threat model; the disclosure names extensions (D27).
- I7 (website copy becomes false) → accepted: `privacy.mdx` and the landing sentence in all site locales are doc tasks (D27).
- I8 (rollback leaves data without an off switch) → accepted: rollback keeps a start-up `deleteDatabase` (D31).
- I9 (Private window scenario untestable) → accepted: scenario dropped; D15 and the manual row stay.
- I10 (baby "browser restarts" tested only as a reload) → scenario text changed to "reloads"; no persistent-context test (KISS).
- M1 → accepted: `indexedDB.databases()` first, aborted upgrade as fallback (D28).
- M2 → accepted: only definite decrypt or format failures delete; transient errors keep the data (D29).
- M3 → accepted: Forget, Forget all and role change delete the whole database (D30).
- M4 → accepted with I5 (D25); WASM XChaCha20 added to Discarded alternatives.
- M5 → accepted: "no pairing material" in "Storage unavailable", "encrypted under another key" in "Unreadable store", the requirement rename noted for the archive step.
- M6 → accepted: sealing folded into the restore slice (2) as unit tests, lock into slice 2, secure-context and loopback probe into slice 1.
- M7 → fixed: `apps/web/src/screens/settings-remember.test.ts`.
- M8 → owner UX question, listed in Risks; not built.
- M9, M10 → added to Risks.
- M11 → accepted: D10 (one pairing, not a list of 5) is the first owner question in the PR.

## Decision log (owner review pending)

Planner decisions taken while the owner was away (2026-12-12); the owner accepted all of them, D1–D35, on 2026-12-12.

D1 Opt-in, default OFF, per browser profile. One switch "Remember this browser" in Settings (connection block / This device). No prompt after pairing (keeps flow simple). REVIEW: maybe also offer once after first pairing.
D2 Scope: both roles (web parent: all saved baby connections up to 5; web baby: its single pairing). Everything needed to resume (PSK, peer pin/parent secret material, names, mailbox config) is stored.
D3 Storage: IndexedDB only. A 256-bit AES-GCM CryptoKey generated in the browser with extractable=false, stored as a CryptoKey object in IndexedDB; pairing records stored only as AES-GCM ciphertext (random 96-bit IV per write) with an info/AAD string per record. Never localStorage/sessionStorage/Cache API.
D4 Honest threat statement: the non-extractable key keeps raw key bytes away from page scripts and from casual copies of exported data, BUT anyone with the browser profile (same OS user, or disk access to the profile) can resume monitoring; XSS on our origin could use the key. This weakens AGENTS §7.2 for the web, opt-in only. REVIEW (security model).
D5 Turning the switch OFF, "Forget" of a connection, and "Forget all" delete the records; OFF deletes the key and the whole database. Storage unavailable (private window, blocked) -> switch disabled with a hint; never a fallback to another storage.
D6 navigator.storage.persist() requested best-effort when switched on; denial is not an error.
D7 No expiry / no auto-forget (key rotation is DEFERRED). REVIEW: an auto-forget after N days unused for shared computers.
D8 Disclosure copy next to the switch: anyone who uses this browser profile can listen to the baby device; turn on only on your own device.
D9 PR for this security-model change is opened WITHOUT auto-merge so the owner merges after review (exception to the standing auto-merge rule).

## Added by the proposal agent (2026-12-12), forced by code reality; ALL marked for owner review

D10 (narrows D2) The web keeps ONE pairing per page (`WEB_CONNECTION_CAPS = {parent: 1, baby: 1}`, `PairingKeeper.stored`, `chooseRole` forgets on a role change). "Up to 5" does not exist on the web, so the store remembers that one pairing. Records are keyed by connection id so web parity (backlog IDEA) can add more later without a format change.
D11 (narrows D2) Remembered: role the pairing was made for, PSK, mailbox URLs, pairedBefore, parent secret, pin-window end, connection name, last-used day. NOT remembered: "Name of this device" (only needed in a first verification; spec keeps it memory only), the TURN entry (device-setup spec: memory only on the web), connected-since-start (link-supervision: memory only, so a resumed run starts quietly), session alert style. Fewer spec changes, smaller blast radius.
D12 No automatic start after a reload: the role screen shows the remembered row and a tap starts (the web has no "Connect automatically"; a parent browser needs a user gesture to unlock sound anyway). A reload during monitoring therefore drops the link until the tap; the phone's link-loss handling covers it as today.
D13 The switch has no separate flag: it is on exactly when the store exists. Start-up checks for the store by opening the database and aborting the upgrade transaction when it does not exist, so an "off" browser never gets a database. No flag in localStorage (keeps D3's "IndexedDB only" literal).
D14 One tab: the tab that restores and writes the store holds an exclusive Web Lock (`navigator.locks`, Chromium 69 / Firefox 96 / Safari 15.4). A second tab of the same profile shows no remembered row and the switch disabled with "GuardedSleep is open in another tab". Without Web Locks the switch counts as unavailable. Reason: two tabs resuming the same pairing would run two links of one pairing.
D15 (replaces the private-window half of D5) A private window cannot be detected reliably (no API; quota heuristics break across versions). The switch works there when the probe succeeds; the browser deletes the data when the private window closes. The hint under the switch says the browser may delete it (private windows, Safari's 7-day rule). "Storage unavailable" (probe fails: blocked site data, no `crypto.subtle` on a plain-http LAN address, no IndexedDB, no Web Locks) disables the switch with a hint and never falls back.
D16 A store that cannot be read (key missing, AES-GCM tag fails, unknown format version) is deleted as a whole; the page starts with the switch off and no row, without an error dialog. The user pairs again.
D17 Placement: top-level Settings, group "This device", right under "Name of this device", for both roles; the D8 disclosure is always visible under the switch (no confirmation dialog on turn-on). Turning it off keeps the pairing in this page's memory (only the remembered copy is deleted).
D18 Test seams: a `RememberStore` port injected into `WebController` (like `alertStorage`); controller behaviour in Vitest with an in-memory fake; sealing (AES-GCM, AAD, fresh IV) as a pure module in Vitest with Node's WebCrypto; the IndexedDB adapter only in Playwright (Chromium, the one e2e project). No new dependency (no fake-indexeddb). Firefox and Safari: a manual row in the alpha hardware checklist.
D19 Wording outside the spec: AGENTS.md §7.2 and §9, plus §7.3 (AES-256-GCM via WebCrypto only for this at-rest store), docs/concept/threat-model.md (asset table and risk row) and docs/legal/privacy-policy.md (pairing record row) are updated in the same PR.
D20 The requirement keeps its name "Pairing material in memory only" (MODIFIED, text says "unless Remember this browser is on") so the existing scenario slugs stay valid; no RENAMED delta.
D21 A role change (`chooseRole` to the other role) already forgets the pairing; it now also deletes the remembered record (same path as Forget).

## From the Critical Review (2026-12-12)

- D22 (I1): after a restore `appState.role` stays null; `chooseRole` compares against `pairedRole`, so a role change after a restore forgets the pairing and deletes the store. Controller test in slice 4.
- D23 (I2): loopback origins (localhost, 127.0.0.1, [::1]; local PC mode on :8080) count as "unavailable" in alpha; backlog IDEA for a remembered local mode.
- D24 (I3): every tab requests the Web Lock with a 1.5 s timeout (no ifAvailable); the lock moves into slice 2 (restore), whose E2E reloads ~20 times.
- D25 (I5, M4): no crypto-shredding claim; encryption buys Safari Keychain wrapping, ciphertext under casual inspection and Android parity; AGENTS §7.3 worded as parity (AES-GCM under a non-extractable platform key).
- D26 (I4): the E2E dump decodes binary fields and searches the PSK in every encoding; it goes red first against a plaintext fake.
- D27 (I6, I7): extension row in the threat model; disclosure says "this browser profile or its extensions"; site privacy.mdx and landing sentence (all site locales) are doc tasks.
- D28 (M1): existence check via indexedDB.databases(), aborted upgrade only as fallback.
- D29 (M2): only definite decrypt/format failures delete; transient storage errors make the switch unavailable for the page and keep the data.
- D30 (M3): Forget, Forget all and role change delete the whole database (one delete path); the next pairing re-creates it with a fresh key.
- D31 (I8): rollback keeps a start-up indexedDB.deleteDatabase("guardedsleep-remembered").
- I9: Private window scenario dropped (D15 + manual row stay). I10: baby scenario says "reloads"; no persistent-context test (KISS). M6: sealing folded into the restore slice; probe into slice 1. M8 owner UX question; M9/M10 in Risks; M11 D10 first in PR questions.
- D32 (coordinator, D23 refined): the probe is unavailable exactly when isLocalMode(location, loopbackAllowed(env)) is true (local PC mode = release build on loopback); ProbeEnv takes a boolean localMode, no raw hostname test. Vite dev server and e2e build stay available.
- D33 (coordinator, CI finding, owner review): the start-up restore is bounded to 3 s (`RESTORE_BOUND_MS`). If the lock, IndexedDB or decrypt hangs, the first screen comes without the remembered row, the switch is unavailable for that page, nothing is deleted, and a late result is ignored. A blocked `deleteDatabase` rejects instead of waiting.
- D34 (coordinator, CI finding, owner review): write-through stays asynchronous. A reload within milliseconds of a pairing or rename can lose that last change, and the previous record stays intact. There is no `beforeunload` flush, because it is unreliable and async work cannot finish there.
- D35 (coordinator, CI finding, owner review): the page releases the Web Lock on `pagehide` and takes it again on a bfcache `pageshow`. Without this, a quick reload found its own previous page still holding the lock, got "other tab" and never wrote. A page restored from the cache that finds the lock taken shows "other tab".
