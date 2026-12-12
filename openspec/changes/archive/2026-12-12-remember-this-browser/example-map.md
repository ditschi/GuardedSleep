# Example map

Owner decisions on 2026-12-11 (chat): after a reload the browser lost the connection while the phone still listed it; fix it with an opt-in "Remember this browser". All further rules and values were **delegated to planner 2026-12-12, owner review pending** (planner decisions D1–D21 in the design). The examples therefore stay `confirmed:` until the owner confirms them; the questions were answered by the planner under that delegation.

Values used throughout: the parent browser's connection is named "Nursery"; the PSK of the test invite is the 43-character key `k` of the invite; the database is named `guardedsleep-remembered`.

## Rule: The switch is off by default, and with it off nothing about the pairing reaches any browser storage.

### Examples

- confirmed: A browser profile that never ran GuardedSleep opens Settings: "Remember this browser" is off, on both the parent and the baby role.
- proposed (failure guard): With the switch off, a parent browser pairs, renames the connection to "Nursery" and reloads. After the reload the role screen shows no connection row; `indexedDB.databases()` lists no database; `localStorage` holds only the settings keys it held before (theme, night, tone, alert default); `sessionStorage`, the Cache API entries and the cookies contain neither `k`, nor "Nursery", nor a room id.
- proposed (failure guard): With the switch off, the controller never opens IndexedDB: start-up checks for `guardedsleep-remembered` by opening it and aborting the upgrade, so no empty database is created.

### Questions

- [x] Ask after the first pairing whether to remember? Decided (D1): no prompt; the switch is in Settings only. Owner may want a one-time offer later.
- [x] Keep a "switch is on" flag in `localStorage`? Decided (D13): no; the switch is on exactly when the database exists.

### Seam

Vitest (controller with a fake `RememberStore`: no call while off) and Playwright (`21-web-pairing-storage.spec.ts`, kept and extended with the database check).

## Rule: With the switch on, the one pairing of the page survives a reload, in both roles, and nothing starts by itself.

### Examples

- confirmed: A parent browser with the switch on pairs with an Android baby phone and names the connection "Nursery". The user reloads at 21:10. The role screen shows the row "Nursery" with "Used today"; a tap on the row starts monitoring and the link connects without a scan.
- confirmed: A web baby with the switch on is paired with a parent phone. The browser restarts. The role screen shows the parent row; a tap starts the baby, and the parent phone connects to it without a new code.
- confirmed: The parent browser monitors "Nursery" with the switch on and the tab reloads at 02:00. The page opens on the role screen with the row; monitoring does not start until the user taps the row. The phone sees link loss as for any lost peer.
- confirmed: The switch is turned on while the page is already paired: the current pairing is stored at once, and a reload right after shows the row.
- confirmed: While monitoring, the baby sends a new mailbox set and pins the parent secret; after a reload and a row tap the next run starts with the new mailbox set and the pinned secret.
- confirmed: The connection is renamed to "Leo's room" with the switch on; after a reload the row reads "Leo's room".

### Questions

- [x] Up to 5 connections, as on Android? Decided (D10): the web keeps one pairing per page (`WEB_CONNECTION_CAPS`), so one is remembered; records are keyed by connection id for later parity.
- [x] Start monitoring automatically after a reload? Decided (D12): no; the web has no "Connect automatically" and a parent browser needs a gesture for sound anyway.
- [x] Remember "Name of this device", the TURN entry or the connected-since-start flag? Decided (D11): no; none is needed to resume, and their specs keep them memory only.

### Seam

Vitest (controller: restore, write-through, no auto-start) and Playwright (reload with the switch on, parent and baby pages of the dual harness).

## Rule: Turning the switch off, Forget, Forget all and a role change delete the remembered pairing.

### Examples

- confirmed: With the switch on and "Nursery" remembered, the user turns the switch off. The database `guardedsleep-remembered`, key included, is deleted at once. The row stays until the page closes (the pairing is still in memory); after a reload there is no row.
- confirmed: With the switch on, the user forgets "Nursery" with the trash and confirms. After a reload there is no row; the switch is still on.
- confirmed: With the switch on, Forget all (controller `forgetAll`) clears the remembered record as Forget does.
- confirmed: A remembered parent pairing was restored after a reload (role still unset) and the user picks the baby role: the pairing is forgotten in memory, the database is deleted, and the new baby pairing is remembered under the baby role.
- confirmed: Forget, Forget all and a role change delete the whole database, like off; the next pairing re-creates it with a fresh key while the switch stays on.

### Questions

- [x] Does "off" also forget the pairing in this page? Decided (D17): no, off removes only the remembered copy.

### Seam

Vitest (controller with the fake store) and Playwright (off deletes the database).

## Rule: Where the browser cannot store safely, the switch is disabled with a hint and nothing falls back to another storage.

### Examples

- proposed (failure): The page is opened over plain `http://192.168.1.20:8787` (not a secure context, no `crypto.subtle`). The switch is disabled and the hint says this browser cannot remember the connection here; pairing works in memory as today.
- proposed (failure): The user blocked site data for the origin, so opening IndexedDB throws `SecurityError`. The switch is disabled with the same hint; nothing is written to `localStorage`, `sessionStorage` or the Cache API.
- proposed (failure): Local PC mode serves the page on `http://localhost:8080`, an origin other local software can also use. The switch is disabled with the unavailable hint.
- proposed (failure): Reading the record fails with `UnknownError` (a flaky disk). The switch is unavailable for this page and the database is kept; the next start restores the row.
- proposed (manual browser check, no spec scenario): In a private window of Chrome the probe succeeds, the switch can be turned on and a reload shows the row; after every private window is closed, a new private window shows no row (the browser deleted it). The hint under the switch says the browser may delete the data, for example in a private window.
- confirmed: Safari deletes the origin's storage after 7 days without a visit: the next visit shows the switch off and no row.

### Questions

- [x] Detect a private window and disable the switch there (D5)? Decided (D15): there is no reliable detection; the switch works and the browser deletes the data at the end, which the hint says.

### Seam

Vitest (controller and Settings screen with a store whose probe fails; no write to `Storage`) and Playwright (a context with IndexedDB blocked by an init script).

## Rule: Only one tab of a browser uses the remembered pairing.

### Examples

- confirmed: Tab A restored "Nursery". The user opens a second tab B of the same browser: B shows no connection row, and its switch is disabled with "GuardedSleep is open in another tab".
- confirmed: Tab A closes; a reload of tab B restores "Nursery".
- confirmed: The user reloads tab A twenty times in a row: every reload shows the row "Nursery", because the new page waits up to 1.5 s for the old page's lock.

### Questions

- [x] Why not let both tabs use it? Decided (D14): two tabs would run two links of one pairing; an exclusive Web Lock decides.

### Seam

Vitest (controller with a fake lock that is held) and Playwright (two pages in one context).

## Rule: The remembered pairing exists only as AES-GCM ciphertext under a non-extractable key, and an unreadable store is deleted.

### Examples

- proposed (failure guard): With the switch on, after pairing and renaming to "Nursery", a dump of the database holds one `CryptoKey` object with `extractable: false` and one record `{id: "web", v: 1, iv, ct}`; neither `k`, nor "Nursery", nor the parent secret appears in it, and `crypto.subtle.exportKey` on the key rejects.
- confirmed: Every write uses a fresh 96-bit IV: ten writes of the same record give ten different IVs.
- proposed (attack): A record copied from another browser profile (other key) or with one changed byte fails to decrypt; the page deletes the database and starts with the switch off and no row, without an error dialog.
- proposed (attack): A record moved to another id fails the AAD check and is treated the same way.

### Questions

- [x] What does encryption buy if the key lies next to the data? Decided (D4, D25, design "Threat model"): on Safari the stored key is wrapped with a Keychain key; everywhere, inspection and record-level exports show only ciphertext; it mirrors Android's Keystore pattern. On Chromium and Firefox a copy of the profile files decrypts, and no shredding is claimed. It does not protect against someone who uses the profile or its extensions.

### Seam

Vitest (`sealed-record.ts` with Node's WebCrypto: AAD, IV, tamper) and Playwright (database dump in Chromium, binary fields decoded and the PSK searched in every encoding; red first against a plaintext fake).

## Rule: The switch tells the user what it risks and asks the browser to keep the data.

### Examples

- confirmed: Under the switch the text reads "Anyone who uses this browser profile or its extensions can listen to the baby device. Turn this on only on your own device." It is visible whether the switch is on or off.
- confirmed: Turning the switch on calls `navigator.storage.persist()` once; when the browser declines, the switch stays on and nothing is shown.

### Questions

- [x] A confirmation dialog on turn-on? Decided (D17): no; the disclosure is always visible.

### Seam

Vitest (Settings screen test: disclosure visible in both states; `persist` called once, denial ignored).
