# Spec Delta

## MODIFIED Requirements

### Requirement: Pairing material in memory only

The web client SHALL keep pairing material only in memory unless "Remember this browser" is on; with it off it SHALL write none to any browser storage and create no database. With it on it SHALL write pairing material only to its IndexedDB database, only as AES-256-GCM ciphertext under a non-extractable key generated in the browser, never to `localStorage`, `sessionStorage`, the Cache API, cookies or the URL. Tests SHALL enforce both.

#### Scenario: Page reload

- **WHEN** the user reloads a paired web client with "Remember this browser" off
- **THEN** no pairing material is found in browser storage and no IndexedDB database exists

#### Scenario: Never another storage (failure guard)

- **WHEN** a web client with "Remember this browser" on pairs, renames its connection to "Nursery" and reloads
- **THEN** `localStorage`, `sessionStorage`, the Cache API, the cookies and the URL contain neither the PSK nor "Nursery" nor a room id

#### Scenario: Only ciphertext in the database (failure guard)

- **WHEN** the database of a web client with "Remember this browser" on is dumped after pairing and renaming to "Nursery"
- **THEN** it holds one non-extractable key object, whose export is refused, and encrypted records, and neither the PSK, nor "Nursery", nor the parent secret appears in it

### Requirement: The browser connection row

After a pairing is verified, the web client SHALL show its one connection in the same row as Android, with a Rename (pencil) and a Forget (trash) button of at least 48 × 48 dp that name the connection, the same dialogs, and no "Connect automatically" menu. The role screen with the row is shown only while not monitoring. While monitoring, the monitor's More entry "Rename this connection" SHALL rename it. Names SHALL stay in memory, or with "Remember this browser" on in the encrypted record only.

#### Scenario: Rename in the browser

- **WHEN** a paired parent web client with "Remember this browser" off taps the pencil, enters "Grandma's" and taps Save
- **THEN** the row shows "Grandma's" and a reload finds no name in browser storage

#### Scenario: Rename while monitoring in the browser

- **WHEN** a parent web client with "Remember this browser" off monitors its connection, opens the More entry "Rename this connection" and saves "Leo's room"
- **THEN** the monitor shows "Leo's room", monitoring continues and no name is in browser storage

#### Scenario: Forget in the browser

- **WHEN** a paired parent web client that is not monitoring taps the trash
- **THEN** the confirmation opens, and after Forget the pairing is gone and the role screen offers a new connection

### Requirement: Navigation parity with the app

The web client SHALL follow the app's navigation rules: the gear is the only route into Settings; the one connection row follows the Android row rules (no Start pill, a row tap outside its buttons starts); parent bar and kiosk use the `connection-status` styles; Advanced lists signaling servers as rows, and the "Only same Wi-Fi or my own server" switch stays. The role screen at `/` stays the entry. The web SHALL persist no default role, and no pairing unless "Remember this browser" is on.

#### Scenario: Gear is the only route

- **WHEN** a browser parent monitors and looks for ways into Settings
- **THEN** the gear is the only control that opens it

#### Scenario: Row tap starts in the browser

- **WHEN** a paired browser parent that is not monitoring taps its connection row outside the pencil and the trash
- **THEN** monitoring starts with that connection

#### Scenario: Web baby chip

- **WHEN** a browser baby unit has a verified parent device connected
- **THEN** the kiosk shows "Parent is monitoring" with the same ids and colours as the app

#### Scenario: No pairing storage added

- **WHEN** the web client with "Remember this browser" off shows the role screen after a reload
- **THEN** no role, default or pairing is found in browser storage

## ADDED Requirements

### Requirement: Remember this browser

The web client SHALL offer a switch "Remember this browser" on both roles, in Settings under "Name of this device", off by default, with the disclosure that anyone who uses this browser profile or its extensions can listen to the baby device, visible in both states. With the switch on, the one pairing of the page SHALL survive a reload and the role screen SHALL show its connection row; monitoring SHALL start only on a tap.

#### Scenario: Off by default

- **WHEN** a browser profile that never ran GuardedSleep opens Settings as parent or as baby
- **THEN** "Remember this browser" is off and the disclosure is shown under it

#### Scenario: Parent reload with the switch on

- **WHEN** a parent web client with the switch on is paired with a connection named "Nursery" and reloads
- **THEN** the role screen shows the row "Nursery" with "Used today", and a tap on it starts monitoring without a scan

#### Scenario: Baby reload with the switch on

- **WHEN** a baby web client with the switch on is paired with a parent device and reloads
- **THEN** the role screen shows the parent row, and after a tap the parent device connects without a new code

#### Scenario: No automatic start after a reload

- **WHEN** a parent web client with the switch on reloads while it monitors
- **THEN** the page shows the role screen with the remembered row and starts no monitoring until the row is tapped

### Requirement: Remembered pairing contents

With "Remember this browser" on, the web client SHALL remember the role the pairing was made for, the PSK, the mailbox addresses, the parent secret, the end of the first-pairing window, the connection name and the last-used day, updated whenever one changes. "Name of this device", the TURN entry and the connected-since-start flag SHALL stay in memory only. Turning the switch on SHALL store the current pairing at once and ask once for persistent storage, ignoring a refusal.

#### Scenario: Turned on while paired

- **WHEN** a paired web client turns the switch on and reloads at once
- **THEN** the remembered row is shown

#### Scenario: Updates are remembered

- **WHEN** the baby sends a new mailbox set and pins the parent secret during a run with the switch on, and the parent web client then reloads and taps the row
- **THEN** the new run uses the new mailbox set and the pinned parent secret

#### Scenario: Rename is remembered

- **WHEN** a web client with the switch on renames its connection to "Leo's room" and reloads
- **THEN** the row reads "Leo's room"

#### Scenario: Persistent storage requested

- **WHEN** the switch is turned on and the browser declines persistent storage
- **THEN** persistent storage was asked for once and the switch stays on without a message

### Requirement: Deleting the remembered pairing

Turning "Remember this browser" off SHALL delete the database with its key at once and keep the pairing in the page's memory. Forget, Forget all and a role change SHALL delete the database too, also after a restore, and leave the switch on; the next pairing re-creates it under a fresh key.

#### Scenario: Turned off

- **WHEN** a web client with the remembered connection "Nursery" turns the switch off
- **THEN** the database and its key are deleted at once, the row stays until the page closes, and after a reload no row is shown

#### Scenario: Forget deletes the remembered pairing

- **WHEN** a web client with the switch on forgets its connection, or calls Forget all, and reloads
- **THEN** no row is shown and the switch is still on

#### Scenario: Role change deletes the remembered pairing

- **WHEN** a web client restores a remembered parent pairing after a reload and then picks the baby role
- **THEN** the pairing is forgotten, the database is deleted, and a new baby pairing is remembered under the baby role

### Requirement: Remember this browser without a safe store

Where the browser cannot create, read and lock the store, or the page is served by local PC mode (a release build on a loopback address), the web client SHALL disable the switch with a hint and use no other storage. Only the tab that holds an exclusive Web Lock SHALL restore or write the remembered pairing. A store that fails to decrypt or parse SHALL be deleted as a whole, and the page SHALL start with the switch off and no row; a transient storage error SHALL keep the data.

#### Scenario: Storage unavailable (failure)

- **WHEN** the page runs without a secure context, or with site data blocked so that IndexedDB refuses to open
- **THEN** the switch is disabled with a hint, pairing works in memory, and no pairing material is written to any browser storage

#### Scenario: Loopback origin

- **WHEN** the page is served by local PC mode (a release build on `http://localhost:8080`)
- **THEN** the switch is disabled with the unavailable hint and no database is created

#### Scenario: Transient read error keeps the data (failure)

- **WHEN** reading the remembered record fails with a storage error that is not a decryption or format failure
- **THEN** the switch is unavailable for this page, no row is shown, and the database is kept for the next start

#### Scenario: Second tab

- **WHEN** a second tab of the same browser opens while the first tab holds the remembered pairing
- **THEN** the second tab shows no row and its switch is disabled with "GuardedSleep is open in another tab"

#### Scenario: Unreadable store (failure)

- **WHEN** the remembered record fails to decrypt because it was changed, encrypted under another key or moved to another id
- **THEN** the database is deleted, and the page starts with the switch off, no row and no error dialog
