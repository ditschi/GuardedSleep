# Design

## Context

See proposal.md, Why. The behaviour is in the specs; the examples are in example-map.md. This section names the state of the code that shapes the approach (read at `origin/main` ea05dfe6 and branch `feat/multi-parent-pairings` 8533c8eb).

- **Storage:**
  - `PairingStore.kt` keeps `MAX_PER_ROLE = 2` slots per role, with one sealed file and **one Keystore key per pairing**.
  - `forget(role, id)` deletes both, but `clear()` ignores the result of `file.delete()`, and `deleteKey()` swallows errors in `runCatching`.
  - The slot list is fixed at construction. A legacy single-pairing file (`pairing.bin`) may still exist (`migrateLegacy`).
  - The record holds no dates. The connection name is in the record (`multi-parent-pairings`).
- **Add flow:**
  - On `main`, `LinkController.newPairingId` makes the baby replace its active pairing, and Home always shows the baby's add button.
  - On `feat/multi-parent-pairings` the baby takes `pairAgainSlot ?: freeId(role)`, and Home reads `canAddPairing`. This change builds on that branch.
- **Two slots are hard-coded in tests:** `TestPhones`, `FakeNet`, `AppGraph` and `RoleStateTest` assume two slots per role.
- **UI:**
  - `ConnectionsPage` is read-only while monitoring (`redesign-calm-ui`).
  - The per-connection default is called "Connect automatically" in Settings, while `native.ui.home.openAtStart` names the start mode.
  - `StopMonitoringDialog` switches to equal weight in `alpha-field-test-feedback` 6.9.
- **Forget while monitoring (parent):** `LinkController.forgetConnection` already deletes an idle pairing without stopping, and stops first for the active one.

## Goals / Non-Goals

**Goals:**

- One management row (name, pencil, trash, ⋮ for the parent), reused on Home and in the cap sheet. Settings has no Connections page (owner, 2026-12-06, Q1).
- A cap that is one constant per role, passed to the UI, never repeated as a literal; `baby-hub-five-parents` changes only the baby value.

**Non-Goals:**

- No relay change and no protocol change beyond the optional baby device name (§1b). The baby hub, its places and the "already two connected" outcome belong to `baby-hub-five-parents`.
- No new storage outside the sealed pairing record.
- No web list: the web client keeps its single in-memory pairing, shown in the same row (owner, 2026-12-05).

## Decisions

### 1. Where a connection is managed (revised 2026-12-05)

- **Option C: icons in the row (recommended, owner, 2026-12-05).**
  - Pros: the two common actions are one tap away and visible without opening anything; no extra level; the same row on Home and in the cap sheet; each icon is its own TalkBack button.
  - Cons: up to four controls per row (pencil, trash, ⋮, plus the Start pill) on a narrow screen; a delete icon next to a rename icon invites wrong taps, which the always-present confirmation absorbs.
- **Option A: a ⋮ sheet per row (first version).** Kept under "Discarded alternatives".
- **Option B: a detail page per connection.** Discarded (see below).
- **Recommendation:** C. B goes to the backlog as an IDEA.

Details of the row:

- **Where.** Home rows and the cap sheet carry the buttons. Settings has no Connections page (owner, 2026-12-06, Q1): rename and forget do not belong in Settings. While monitoring, the connection in use is renamed from the monitor's More sheet (§4).
- **Layout.** Two lines in one card. Top: the name and the last-used line; they wrap rather than truncate (the name is up to 30 characters). Bottom strip, right-aligned: the Start pill, then pencil, trash and (parent only) ⋮. The row itself, outside the buttons, starts the connection.
  - Every button is 48 × 48 dp with at least 8 dp between buttons; the ⋮ (which opens a menu, not an action) is last, so it never sits between rename and forget.
  - Nothing may clip at 360 dp width and 200 % font scale; a test checks it.
- **Labels.** Pencil: "Rename {name}". Trash: "Forget {name}". ⋮: "More for {name}". The row also carries TalkBack custom actions with the same labels. Names appear in content descriptions only inside the unlocked app.
- **Rename** opens a dialog with the name field (prefilled, 1 to 30 characters, trimmed; Save is disabled for an empty or unchanged name) and "Cancel" / "Save" at equal size, like the other dialogs. The connection in use is renamed from the More sheet while monitoring (§4); on the baby device a parent is renamed in its unlocked parent list (`baby-hub-five-parents`), with no kiosk menu.
- **Forget** always opens the confirmation (§5). It never forgets on the first tap.
- **The connection in use (parent).** Home is shown only while the device is not monitoring (`Entry.kt` shows `MonitoringScreen` whenever `app.monitoring` is true, and Back on the monitor sends the app to the background; the web client works the same), so a Home row never belongs to a running session and the trash always opens the forget confirmation. During monitoring the only management is "Rename this connection" in the More sheet; forgetting means ending monitoring first (owner, 2026-12-05, P2). As a guard, the controller refuses to forget the pairing of an active session (§4). On the baby, any parent's trash opens "Stop monitoring to forget a parent device." with [Close]. Pencil and ⋮ stay usable.
- **⋮ menu (parent only).** A small menu with the single item "Connect automatically", a checkable item showing the current state; it wraps the existing set/clear default. The baby row has no ⋮. A one-item menu is thin, but the owner decided it (28.1) and confirmed it again (M1); the star toggle is discarded.
- **Focus.** After a rename the focus returns to the pencil of that row. After a forget the focus moves to the role header and TalkBack announces "{name} forgotten".

### 1a. Default names and the end of pairing

- **Both roles (owner, M6):** a new pairing is saved with the peer's device name if it sent a non-empty one that no saved connection of the role uses; otherwise with the first free of "Baby device", "Baby device 2" … (parent device) or "Parent device", "Parent device 2" … (baby device). A name already in use falls back to the numbered default, so two rows never read the same. The peer name is cut to the first 30 characters before that check, so a stored name always fits the rename rule (1 to 30); the "Name of this device" field takes at most 30 characters too.
- The name is written into the sealed record in the same save that stores the pairing, so it does not change when another connection is forgotten (the old index-based "Baby unit 1" is gone; this replaces the `multi-parent-pairings` default text).
- At the end of pairing, after the first verified link and after the pairing is saved, a "Name this device" step shows the stored name in the field with [Done]. Leaving it unchanged or leaving the screen keeps the default; the pairing is never lost by skipping it. The step is offered on both roles (owner, M3); on the baby device it runs before the kiosk lock.
- Existing saved connections keep their stored names. Records written before this change that hold a model-derived peer name stay as they are and can be renamed with the pencil.

### 1b. Name of this device (the device name the peer sees; owner M4, M5)

- **Today:** `AppGraph.kt` passes `Build.MODEL` as `deviceName`; only the parent sends it, in the first verification (`parent_pin`, `parent_proof`), where it becomes the baby's default connection name.
- **Change:** a Settings row "Name of this device" on **both roles** (`simplify-navigation` adds it to its Settings list), stored in the app settings as plain text, empty by default. The value is passed as `deviceName`; `Build.MODEL` is never read.
- **Protocol change (owner, M5b):** the baby device also sends its name. The core is the source of truth, so the change starts there:
  - **Wire:** an optional `name` field on the baby's first-verification reply (`pin_ack`) and on `baby_proof`, carried like the parent's name: only over the verified DTLS DataChannel, cleaned by the same `clean_device_name` (control and format characters stripped, trimmed, cut to 64 characters; empty means none; a name is never rejected). It is an additive optional field: a baby that omits it still pairs, and a parent that predates it ignores it.
  - **Not in any proof:** the name is display data, not bound into a MAC (open question 1 below).
  - **Stored once:** the parent platform reads the peer name at the first verification of a pairing and stores it as the default of §1a; later `baby_proof` names are ignored (open question 2 below).
  - **Redaction:** `Config.device_name` is printed by the `Debug` impl in `link/config.rs`; it is redacted in the core slice.
  - **Order:** vectors and traces (red, then bless and review by hand), the core change, regeneration of the FFI and WASM bindings and the `api.txt` / `core.d.ts` snapshots (`just api-snapshot`), then the platforms (tasks 8b0, 8b, 8c).
- **Timing:** each name is sent only at the first verification of a pairing. The helper text says so: "Shown on the other device when you set up a new connection." Changing the setting does not rename connections that already exist on other devices.
- **Privacy:** the setting is the user's choice; it is stored with the other settings, never in a log, an Intent, a notification or a `toString`. The web client keeps it in memory only. See the round 6 review for the wire exposure.
- **Discarded:** a name derived from the Android device name setting (`Settings.Global.DEVICE_NAME`): it is often the owner's name ("Anna's Pixel").

### 2. Cap per role and slots

- `PairingStore` takes the cap per role from one place: `RoleCaps(parent = 5, baby = 2)`.
  - It is exposed to the contract as `AppState.connectionCap(role)`, and the UI gets the number from there.
  - `baby-hub-five-parents` changes the baby value to 5.
- Existing installs keep their slots; missing slots are created empty. Records are not migrated.
- The test fixtures derive their slot lists from the same constant.
- **Discarded:** raising the baby role to 5 in this change, before the hub can handle more than 2 links. In between, a baby device could hold parent pairings that the hub silently ignores (Critical Review I4, Technical Review I6).

### 3. Last used day

- **Field:** `lastUsedDay: Int?` in the sealed record, holding the **local** calendar day as an epoch day (`LocalDate.now(zone).toEpochDay()`).
- **Written by the platform:**
  - on the first verified link of a session with that pairing (the parent's first `connected`, the baby hub's trusted status for that link);
  - again when the local date changes while that link is verified.
  - It always goes through `PairingStore.update` and never through `save` of an older copy, so a late write cannot recreate a forgotten record.
  - The write runs on an I/O executor, never on the core thread, only when the stored day differs, and a failure is logged with a fixed reason and swallowed: it never interrupts monitoring (round-2 review I5).
- **Read:** values outside [2020-01-01, today + 1] read as "Never used".
- **Display:** relative to today: today, yesterday, N days, never.
- **Privacy:** `toString` redacts the day. A test decodes every outgoing message of a session and checks that the day field is absent. The log canary cannot find a short number without false hits, so it is not the check here (Security Review I7).
- **Option: time of day as well.** Pros: more precise. Cons: more metadata on a lost device, no user need found. Discarded.

### 4. Managing while monitoring (revised 2026-12-05, owner override M2)

- **Settings › Connections is removed** (owner, 2026-12-06, Q1; matches `simplify-navigation`). The lost-device hint and "Forget all connections" sit at the end of the Home connection list of each role. Home is shown only while the device is not monitoring (`Entry.kt` shows `MonitoringScreen` whenever `app.monitoring` is true, and Back on the monitor sends the app to the background; the web client works the same), so Home has no "In use now" row state and no "Not monitored" label, and the Home trash and "Forget all" have no locked dialog on the parent.
- **Parent, rename:** the running monitor's More sheet gets the entry "Rename this connection" for the connection in use only, a session action. It opens the shared `RenameDialog`; the test id is `monitor_more_rename`. The link is not touched.
- **Parent, forget:** the monitor offers no forget for the active connection anywhere. Forgetting happens on Home, which exists only while not monitoring, so during a night nothing manages a connection other than the rename of the connection in use; the user ends monitoring first (owner, 2026-12-06, Q2). The controller (`RolePairings` and its caller) refuses to forget or forget-all while a session is active, as a guard for a forget dialog that was opened before a session started (for example from a notification); nothing is deleted and the dialog closes.
- **Baby:** a parent is renamed in its unlocked parent list (`baby-hub-five-parents`); no kiosk menu is invented. Forget is offered only while the baby device is not monitoring; while monitoring the trash opens "Stop monitoring to forget a parent device." The running hub holds every saved parent link in memory, so dropping one while monitoring needs a core operation that moves to `baby-hub-five-parents` (owner, 2026-12-02).
- **Discarded:**
  - B's combined "Stop and remove": a stop as a side effect of cleanup is the missed-alarm path.
  - Forgetting a connected parent in place on the baby, with or without the device credential (owner, 2026-12-02): it needs a new hub operation, and a mistaken tap would silently cut off a parent at night.
  - Pencil and trash (or a ⋮ with Rename and Forget) in a Settings page, or a read-only Settings page: see "Discarded alternatives".

### 4a. Overlaps with other changes

| Change                                      | Overlap                                                                                                                                                                           | Handling                                                                                                                                                                                                                                                                                                                                               |
| ------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `simplify-navigation`                       | The More sheet is limited to session actions; Settings and Night are removed from it; the Connections page is removed; the sheet holds end, test alarm and rename this connection | "Rename this connection" (`monitor_more_rename`) is the third entry; this change specs the entry, that change owns the sheet layout; both overlap tables name it. This change adds no Settings row and no Connections page, and moves the hint and "Forget all" to Home; the planner asks it to add a Settings row "Name of this device" on both roles |
| `rework-noise-alerting` (PR #152)           | Owns `ParentMonitorSheets.kt` (the MoreSheet and the alert sheets)                                                                                                                | PR #152 is merged. `simplify-navigation` is built after this change (its task 0.1), so slice 5 adds the rename entry to today's More sheet and that change later removes only its Settings row and night choice (round 9)                                                                                                                              |
| `baby-hub-five-parents`                     | Baby parent list, baby rename, forget only when not connected                                                                                                                     | Rename on the baby goes through that change's unlocked parent list; its ⋮-sheet texts are aligned when it is next revised                                                                                                                                                                                                                              |
| `multi-parent-pairings`, `redesign-calm-ui` | Cap texts, the read-only Settings page while monitoring (removed)                                                                                                                 | Archive order in the Migration Plan                                                                                                                                                                                                                                                                                                                    |

### 5. Forget confirmations

- `ForgetDialog` is opened by the trash button and uses the equal-weight button row introduced for `StopMonitoringDialog` (`alpha-field-test-feedback` 6.9). Both share one composable for that row.
- The body depends on the side (Critical Review I5). On the baby side it says that the parent device is not told and only sees that the baby device stopped (round-2 review C1).
- The dialog holds the pairing's opaque local id, not a slot index. On Forget the controller re-checks: if that pairing is in use by a session, or no longer saved, nothing is deleted and the dialog closes (round-2 review I2; the in-use dialog is gone, see the discarded alternatives).
- `native.ui.forget.body` ("Monitoring stops …") is wrong for an idle row and is replaced.

### 6. Forget all

`RolePairings.forgetAll()`:

1. For every slot of both roles, delete the record file, its `.tmp` sibling and the Keystore alias, whether or not the record can be decrypted.
2. Delete the legacy `pairing.bin`, if one exists.
3. Clear the defaults, the per-slot settings (talk-back switch, resume flags) and the open invite.
4. Cancel snooze and restore Do Not Disturb, as a single forget does.
5. Check afterwards that no file and no alias remains, and report a failure instead of success (Security Review I6, Technical Review I9).

App settings, including the TURN entry, are kept. One confirmation, no press-and-hold: holding costs a separate TalkBack path and a Maestro special case, for a harm that can be undone by scanning again.

### 7. Copy (English master, `locales/en.json`)

New keys follow `native.ui.connections.*`, `native.ui.forget.*` and `native.ui.forgetAll.*`. User copy says "device", never "phone" (project context). Keys marked critical go into `locales/critical.json`.

| Key                                                                 | English                                                                                                                         | Critical |
| ------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- | -------- |
| `native.ui.connections.more`                                        | More for {name}                                                                                                                 |          |
| `native.ui.connections.rename`                                      | Rename {name}                                                                                                                   |          |
| `native.ui.connections.forget`                                      | Forget {name}                                                                                                                   |          |
| `native.ui.connections.renameTitle` / `renameSave` / `renameCancel` | Rename / Save / Cancel                                                                                                          |          |
| `native.ui.connections.nameLabel`                                   | Name                                                                                                                            |          |
| `native.ui.connections.nameStepTitle` / `nameStepDone`              | Name this device / Done                                                                                                         |          |
| `native.ui.connections.defaultBaby` / `defaultBabyN`                | Baby device / Baby device {n}                                                                                                   |          |
| `native.ui.connections.defaultParent` / `defaultParentN`            | Parent device / Parent device {n}                                                                                               |          |
| `native.ui.connections.inUseClose`                                  | Close                                                                                                                           |          |
| `native.ui.connections.newBaby`                                     | Connect to a new baby device                                                                                                    |          |
| `native.ui.connections.newParent`                                   | Set up new connection to parent                                                                                                 |          |
| `native.ui.settings.deviceName` / `deviceNameHelp`                  | Name of this device / Shown on the other device when you set up a new connection. Leave empty to send no name.                  |          |
| `native.ui.monitor.renameThis`                                      | Rename this connection                                                                                                          |          |
| `native.ui.connections.usedToday` / `usedYesterday`                 | Used today / Used yesterday                                                                                                     |          |
| `native.ui.connections.usedDaysAgo` (plural)                        | Last used {n} day ago / Last used {n} days ago                                                                                  |          |
| `native.ui.connections.neverUsed`                                   | Never used                                                                                                                      |          |
| `native.ui.connections.autoConnect`                                 | Connect automatically                                                                                                           |          |
| `native.ui.connections.babyMonitoringLocked`                        | Stop monitoring to forget a parent device.                                                                                      |          |
| `native.ui.connections.capLine`                                     | {max} of {max} saved                                                                                                            |          |
| `native.ui.connections.capTitleParent` / `capTitleBaby`             | This device already has {max} baby devices / This device already has {max} parent devices                                       |          |
| `native.ui.connections.capBodyParent`                               | Forget one to add another. To use it again later, scan its code again.                                                          |          |
| `native.ui.connections.capBodyBaby`                                 | Forget one to add another. To use it again later, show a new code.                                                              |          |
| `native.ui.connections.lostDeviceHint`                              | To stop a lost device from listening, forget it on the baby device.                                                             |          |
| `native.ui.monitor.monitoring`                                      | Monitoring {name}                                                                                                               | yes      |
| `native.ui.forget.forgetBaby` / `forgetParent`                      | Forget this baby device… / Forget this parent device…                                                                           |          |
| `native.ui.forget.bodyParentSide`                                   | This device stops using {name}. To use it again, scan a new code. The baby device still knows this device: forget it there too. |          |
| `native.ui.forget.bodyBabySide`                                     | {name} can no longer listen. It is not told and only sees that this baby device stopped. To use it again, show a new code.      |          |
| `native.ui.forget.defaultNote`                                      | {name} won't connect automatically any more.                                                                                    |          |
| `native.ui.forget.keep`                                             | Keep                                                                                                                            |          |
| `native.ui.forgetAll.action` / `title` / `confirm` / `failed`       | Forget all connections / Forget all connections? / Forget all / Not every connection could be forgotten. Try again.             |          |
| `native.ui.forgetAll.body` (plurals)                                | This device forgets {babies} and {parents}. To connect again, scan new codes. The other devices still remember this device.     |          |
| `core.peerAbsentForgottenStep`                                      | If the other device was reset or forgot this connection, forget it here too and set it up again.                                | yes      |

`native.ui.connections.readOnlyNote` is removed. The keys behind "Set up new devices" (`newPairing`) and the baby's "Add parent device" are replaced by `newBaby` and `newParent`. User copy says "device"; the setting label is "Name of this device" (owner, 2026-12-05, M4).

### 8. Test ids

- **New** (`{role}` is `parent` or `baby`, `{id}` the opaque local id):
  - Row: `connection_row_{role}_{id}`, `connection_rename_button_{role}_{id}`, `connection_forget_button_{role}_{id}`, `connection_menu_button_{role}_{id}`, `connection_auto_connect_item`, `connection_last_used_{role}_{id}`, `monitor_monitored_name`.
  - Rename dialog: `rename_dialog`, `rename_dialog_field`, `rename_dialog_save`, `rename_dialog_cancel`. Name step at the end of pairing: `pairing_name_step`, `pairing_name_field`, `pairing_name_done`.
  - Baby locked dialog: `connection_baby_monitoring_dialog`, `connection_baby_monitoring_close`.
  - Cap: `home_cap_line_{role}`, `cap_sheet_{role}`, `cap_sheet_forget_{id}`, `cap_sheet_new_pairing_{role}`.
  - Home (per role): `home_lost_device_hint_{role}`, `home_forget_all_{role}`, `dialog_forget_all` / `_confirm` / `_cancel`. Settings row "Name of this device": `settings_device_name`. Monitor More sheet: `monitor_more_rename`.
- **Kept:** `dialog_forget` / `_confirm` / `_cancel`.
- **Moved:** the `settings_connection_rename_*` / `settings_connection_forget_*` ids are removed (there is no Connections page); Home rows use the row ids above. The Maestro flows of `gate-ui-journeys` are updated by id.
- **Removed (first version):** `connection_sheet*` and `home_connection_more_{role}_{id}`.

### Privacy and layers

| Part                                                                          | Layer                                             |
| ----------------------------------------------------------------------------- | ------------------------------------------------- |
| Slots and cap per role, last-used write, forget-all, Keystore deletion        | Platform (`PairingStore`, `LinkController`)       |
| Row, rename dialog, name step, cap sheet, confirmations, labels               | UI (`app`) on `ui-contract` models                |
| Default-name choice, name in the sealed record, `deviceName` source (setting) | Platform (`PairingStore`, `AppGraph`)             |
| Baby device name on the wire, cleaning, redacted `Debug`, vectors             | Core (`protocol/data`, `link`), then FFI and WASM |

Effect on the §7 guardrails:

- §7.2: the last-used day is new data in the sealed record only, never in preferences, logs, Intents or URLs. Forget-all deletes the legacy file too.
- §7.6: `toString` redaction and a decoded-message test cover the day. Connection names and device names are PII: they never appear in a notification (the foreground-service one included), on the lock screen, in a log line or in a `toString`; they show only in the unlocked app (consistent with `baby-hub-five-parents`, 2026-12-03). The row buttons' content descriptions carry the name, which only the unlocked app exposes.
- §7.1: both device names are sent only over the verified DataChannel; with the empty default the peer learns nothing about the phone.
- §7.3, §7.6: the baby name is not bound into any proof and adds no key or primitive; it never goes to a relay in the clear, and the log canary runs with a known baby name (task 8b0.1).
- Protocol: one optional field on the baby's verification messages; no relay change. No new host, permission or dependency. The relay sees one room per saved pairing that is in use, as today.

## Discarded alternatives

- **A ⋮ sheet per row with Rename, Connect automatically and Forget** (first version, rounds 1 to 4; superseded by the owner on 2026-12-05, E1, E2 and 28.1). Pros: one visible control per row, one level deep, one component for all actions, little crowding on narrow screens. Cons: rename and forget, the two common actions, sit one tap deeper, and the owner wants them visible. Its text (sheet heading with the name and last-used line, a Close entry, `connection_sheet_*` ids, "reopen the same sheet after Stop") is replaced by §1.
- **A greyed-out trash on the connection in use:** no reason shown, read as dead by TalkBack.
- **Inline editing of the name in the row:** a keyboard inside a list row at night, easy to commit by accident; a dialog is explicit.
- **A star toggle for "Connect automatically" instead of the one-item ⋮ menu:** clearer, but the owner kept the ⋮ (28.1); open question 2 of the hand-over.
- **Deriving the default name from the list position** ("Baby unit 1" at display time): the name of a connection changes when another one is forgotten.

- **One change for the UI and the baby hub** (first version, 2026-12-01): two risk classes and an unsafe intermediate state. Split into this change and `baby-hub-five-parents` (owner, 2026-12-02).
- **Forgetting a connected parent in place on the baby (D2), with or without the device credential:** owner, 2026-12-02; forgetting only while not connected.
- **A detail page per connection** (designer B): depth and technical terms; backlog IDEA.
- **"Stop and remove" in one step on the parent** (designer B): the stop happens as a side effect.
- **Jumping straight into the scan after a forget in the cap sheet** (designer C): the user taps it.
- **Press-and-hold to confirm "Forget all"** (designers B, C): accessibility cost for a recoverable harm.
- **A dominant "Keep" button in confirmations:** the owner's equal-size style (2026-11-29).
- **A count line from 3 saved on:** noise (owner, 2026-12-01).
- **A warning dialog when starting one of several saved baby devices:** the label is enough for the alpha (owner, 2026-12-01).
- **Swipe-to-delete, long press:** invisible to TalkBack, accidental, a second path. Backlog `REJECTED`.
- **Automatic deletion after 90 days without use:** it would remove seasonal connections such as the grandparents', and an unattended baby device cannot show the warning. Backlog `REJECTED`.
- **Time of day in "last used", or a UTC day:** more metadata, or "yesterday" just after midnight.

- **Rename and forget in Settings › Connections, with pencil and trash or a ⋮ on each row** (round 5 default, then a ⋮-in-Settings variant). Owner reason, 2026-12-05 (M2): "does not fit Settings; delete during an active connection makes no sense". Pros: manages every connection during a night, one place at night. Cons: puts destructive actions next to the night's status page and invites deleting the connection in use. Replaced by a rename entry in the monitor's More sheet; the Settings page is gone (Q1).
- **A read-only Settings › Connections page** (round 6 default). Owner reason, 2026-12-06 (Q1): rename and forget do not belong in Settings. Pros: one status page at night. Cons: a page that only displays what Home rows already show, and a second place for the hint and Forget all; `simplify-navigation` removes the page.
- **A forget entry for the active connection in the monitor:** the owner wants none (M2).
- **Home reachable while monitoring, with an "In use now" row state, a "Not monitored" label and a locked dialog on the trash and on "Forget all"** (round 6 and 7 drafts). Discarded because Home is not shown while monitoring (`Entry.kt:175`; the web client works the same), so none of it can be reached. The related one-shot "reopen the forget confirmation after Stop" state in `app` is dropped too.
- **A kiosk menu on the baby device for renaming a parent:** none is invented; the parent list of `baby-hub-five-parents` is used (M2).
- **Sending the device name only from the parent** (round 5): the owner chose both roles (M5b).
- **Binding the baby name into the proof MAC:** display data only, not security-relevant; it would make the proof fail on a harmless name change (open question 1).

## Risks / Trade-offs

- [One parent device monitors only one of several saved baby devices] → the monitored name is always on the monitor; monitoring several at once stays an IDEA (UC-5). Home is not shown during monitoring, so there is no "Not monitored" label.
- [A stale or lost parent device stays trusted on the baby until forgotten there] → lost-device hint, last-used line, forget on the baby whenever that parent is not connected; remote revocation stays `DEFERRED`.
- [Overlapping changes] → this change needs `multi-parent-pairings` merged first; MODIFIED blocks build on its texts and on `redesign-calm-ui`; the REMOVED "Connections read-only while monitoring" needs `redesign-calm-ui` archived first.

## Migration Plan

The app is not released. Existing installs keep their slots and gain empty ones up to the cap. Records without `lastUsedDay` show "Never used" until the next verified session. Archive order: `multi-parent-pairings`, `redesign-calm-ui`, this change, then `baby-hub-five-parents`. `alpha-field-test-feedback` 6.9 (equal-weight stop dialog) lands first; this change reuses its button row.

## Owner decisions of 2026-12-06

The owner picked the recommendation (★) on four questions raised by the baby-name protocol change (M5b) and the read-only Settings page. Planner inferences are not owner decisions and are listed separately.

1. **Settings › Connections is removed**, matching `simplify-navigation`. The lost-device hint and "Forget all connections" move to the end of the Home connection list of each role; "Forget all" asks for confirmation. Reason: rename and forget do not belong in Settings.
2. **Nothing manages a non-active connection during a night.** The user ends monitoring for that (owner, P2); the More sheet renames only the connection in use.
3. **The baby name is not bound into the proof MAC.** It is display data, protected by the DTLS DataChannel and the pairing proof.
4. **Both `pin_ack` and `baby_proof` carry the name.** The parent platform stores it only at pairing and ignores later ones.

**Planner statements (not owner decisions):** Home is shown only while not monitoring, so it has no "In use now" state, no "Not monitored" label and no locked dialog on the parent; the controller keeps a guard against forgetting the pairing of an active session. The "Name of this device" setting is a Settings row on both roles, which `simplify-navigation` adds to its Settings list.

## Review history

**Round 1 (2026-12-02):**

- Critical Reviewer: 6.5/10, approve with changes.
- Security Architect: approve with changes.
- Technical Architect: revise before code.

The findings that concern the hub (busy outcome, places, reachability, `ForgetLink`, LAN and TURN) moved with that part to `baby-hub-five-parents`, which answers them. Here:

| Finding                                                                                           | Resolution                                                                                                                                                                                                                                                                           |
| ------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Critical C2, Security I1–I4, Technical C3/I4: stop notice, order and states of an in-place forget | In-place forget dropped (owner, 2026-12-02). Here the baby forgets a parent only while it is not monitoring; forgetting a not-connected parent while monitoring moves to `baby-hub-five-parents` with a core operation; `device-setup` "Forgetting a parent device on the baby unit" |
| Critical I1: "Not monitored" invisible while monitoring                                           | Also in Settings › Connections; the monitor always names the monitored device; critical key; tautological failure scenario replaced                                                                                                                                                  |
| Critical I2: forgetting a non-connected parent can leave the baby running with no parent          | On the baby, forget is only offered while it is not monitoring, so it never touches a running night                                                                                                                                                                                  |
| Critical I4, Technical I6: cap 5 on the baby before the hub                                       | Split; cap per role, baby stays 2 here (§2)                                                                                                                                                                                                                                          |
| Critical I5: confirmation text contradicts the baby side                                          | Separate requirements per side; baby cap copy says "show a new code"                                                                                                                                                                                                                 |
| Security I6, Technical I9: forget-all may report success with leftovers; legacy file              | Verified deletion, legacy file, invite, snooze, DND (§6); failure scenario                                                                                                                                                                                                           |
| Security I7: canary cannot cover a day number                                                     | `toString` redaction and decoded-message test (§3)                                                                                                                                                                                                                                   |
| Technical I7: two slots hard-coded in fixtures                                                    | Task 1.1 derives them from the cap                                                                                                                                                                                                                                                   |
| Technical I8: UTC day, long sessions                                                              | Local day, written again on a date change (§3); scenario "Night across midnight"                                                                                                                                                                                                     |
| Technical I10: reopen-sheet state in `AppState`                                                   | One-shot UI state in `app` (§4)                                                                                                                                                                                                                                                      |
| Critical M1: troubleshooter key                                                                   | Critical key                                                                                                                                                                                                                                                                         |
| Critical: missing scenarios (Settings reachable, baby rename)                                     | Added                                                                                                                                                                                                                                                                                |

The examples added from these answers (date change, local day, failed deletion reported, "Not monitored" in Settings, baby cap copy) were confirmed by the owner on 2026-12-02.

**Round 2 (2026-12-02):** Critical Reviewer 7.5/10, approve with changes.

| Finding                                                                                | Resolution                                                                                                                                                                                                                                                                                                                                      |
| -------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| C1: a parent forgotten on a stopped baby device waits in "stopped" and never escalates | It got the normal stop notice, so it knows the baby device stopped; when started again later it is never accepted, never shows "Connected" and warns quietly (`quiet-until-first-connection`) with the troubleshooter step. The baby-side dialog says the parent device is not told (§5). A notice to the forgotten device stays a backlog IDEA |
| I1: "Baby device full" goes stale at cap 5                                             | `baby-hub-five-parents` modifies "Adding a second parent device"                                                                                                                                                                                                                                                                                |
| I2: stale forget dialog, reused slot ids                                               | Dialog bound to the local id, re-check on Forget; scenario "Dialog outdated at confirm" (§5)                                                                                                                                                                                                                                                    |
| I3: "Not monitored" unreachable on Home while monitoring; only tested connected        | The label lives in Settings › Connections while monitoring, connected or not; scenario "Not monitored while reconnecting"                                                                                                                                                                                                                       |
| I4: "monitoring" undefined on the baby                                                 | Defined in "Forgetting a parent device on the baby unit" (Start until Stop, including starting, recovering, paused alerts)                                                                                                                                                                                                                      |
| I5: last-used write thread and failure                                                 | I/O executor, only on change, failure swallowed (§3)                                                                                                                                                                                                                                                                                            |
| Slice order: slice 4 needs the forget dialog of slice 5                                | Tasks reordered: forget confirmations, then managing while monitoring, then the full role                                                                                                                                                                                                                                                       |

The examples changed by these answers (the label place, the outdated dialog, the baby-side dialog copy, the forgotten parent's quiet warning) go to the owner with the round-2 summary.

**Round 5 (2026-12-05), owner decisions E1, E2, 28.1, default names, "Name of this phone", button labels and the web client (25.1).** UX Designer and Critical Reviewer on the revision; Security Architect and Technical Architect on the device name.

Owner decisions folded in: rename (pencil) and forget (trash) directly in the row, forget always with a confirmation; the ⋮ stays only for "Connect automatically"; default names stored at pairing and a rename step at the end of pairing; the phone model is no longer sent as device name, a setting "Name of this phone" with an empty default; new button labels; names stay off the lock screen; the web client behaves the same.

| Finding                                                                                               | Resolution                                                                                                                                                                   |
| ----------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| UX I1: four controls per row crowd a 360 dp screen and the name at 200 % font                         | Two-line row, the name wraps, buttons in a strip below; 48 dp targets 8 dp apart; test at 360 dp and 200 % (§1)                                                              |
| UX I2: icon-only buttons are unlabelled for TalkBack                                                  | Labels "Rename {name}", "Forget {name}", "More for {name}" and custom actions (§1)                                                                                           |
| Critical I1: a trash next to a pencil invites a wrong tap at night                                    | Forget always confirms with equal-size Keep and Forget, nothing pre-selected; the ⋮ is last, so nothing but the pencil sits next to the trash (§1, §5)                       |
| Critical I2: what the trash does on the connection in use; greyed or hidden makes the icons unclear   | Enabled trash that opens the locked dialog with Stop (parent) or a note (baby); chosen over a greyed icon (§1)                                                               |
| Critical I3: a ⋮ with one item                                                                        | Kept by owner decision 28.1; a checkable "Connect automatically" item; the star toggle is open question 2                                                                    |
| Critical I4: the default "Baby device" repeats after a forget, or two rows read the same              | First free numbered name per role, stored at pairing; a peer name already in use falls back to the numbered default (§1a)                                                    |
| Critical I5: pairing ends without a naming moment                                                     | "Name this device" step after the pairing is saved; skipping keeps the default (§1a)                                                                                         |
| Security I1: names are PII and the icons put them in content descriptions and dialogs                 | Names only inside the unlocked app; never in notifications, on the lock screen, in logs or `toString`; scenario "Connection names stay off the lock screen (failure guard)"  |
| Security I2: the device name is the only thing the peer learns about the phone                        | Empty by default; `Build.MODEL` is no longer read; sent only over the verified DataChannel (§1b)                                                                             |
| Technical I1: does "Name of this phone" change the pairing protocol?                                  | No: an empty name is valid on the wire and the baby falls back to the numbered default. Task 8b.1 proves it; task 8b.4 hands a note to the planner if it does not hold (§1b) |
| Technical I2: the name is sent only at the first verification, so a later setting change is invisible | The helper text says so; connections that already exist on other devices keep their name (§1b)                                                                               |
| Technical I3: the web has no connection list and no-op `renameConnection` / `forgetConnection`        | The web gets its one in-memory row with working rename and forget and the in-memory name setting; web cap is 1 (spec `web-client`, tasks 8c)                                 |
| Technical I4: `baby-hub-five-parents` speaks of a ⋮ sheet on the baby row                             | Noted under Impact in the proposal; its rule (forget only while not connected) applies to the trash of the baby row; its texts are aligned when that change is next revised  |

The examples added or changed by these answers are in the example map as "confirmed (owner, 2026-12-05)" where the owner decided them and as "proposed" where this review derived them; the proposed ones go to the owner as open questions.

**Round 6 (2026-12-05), owner answers M1 to M8.** Security Architect and Critical Reviewer perspectives on the baby device name and on the Settings override; Technical Architect on the overlaps.

Owner decisions folded in: "Connect automatically" stays in the ⋮ (M1); Settings › Connections is read-only, the connection in use is renamed from the monitor's More sheet, no forget for the active connection in the monitor (M2); the name step also on the baby (M3); the label "Name of this device" (M4); the setting on both roles and the baby sends its name, a protocol change (M5b); the parent's default name is the baby's name, else "Baby device N" (M6); M7 and M8 confirmed.

| Finding                                                                                               | Resolution                                                                                                                                                                                                                              |
| ----------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Security I1: the baby name is PII on the wire, now in both directions                                 | It rides only inside the verified DTLS DataChannel (not in the signaling envelope), like the parent's name; empty by default; the relay and the project server never see it (spec `pairing` "Baby device name", §1b)                    |
| Security I2: the name must not leak through logs, notifications or the lock screen                    | Failure-guard scenarios; the simulation pairs with a known canary baby name and the log canary fails the run if it appears in any log, envelope or notification in any encoding (task 8b0.1); `Debug` of `Config` redacts `device_name` |
| Security I3: a new field must not weaken the proofs or fail old devices                               | Additive optional field, not in any MAC (question 1); negative vectors for over-long or control-character names; a vector without the field keeps pairing (scenario "Old baby device without the field")                                |
| Security I4: the model name must never be sent                                                        | Empty means none on both roles; `Build.MODEL` is not read; JVM test (task 8b.1)                                                                                                                                                         |
| Critical I1: a protocol change after "no protocol change" was promised                                | The proposal, design and tasks no longer claim it; the core slice 8b0 is first, with vectors blessed and reviewed by hand, and the surface snapshots regenerated                                                                        |
| Critical I2: with no rename or forget in Settings, nothing manages a non-active connection at night   | Accepted as the owner's override and recorded as question 4; the lost-device hint and the baby-side forget stay the answer for a lost device                                                                                            |
| Critical I3: is a read-only Settings page still worth having                                          | Yes: "Not monitored", "In use now", the hint and Forget all; recorded as question 3                                                                                                                                                     |
| Technical I1: the More sheet is edited by `simplify-navigation` and `rework-noise-alerting` (PR #152) | Overlap table §4a; "Rename this connection" is a session action; task 0.4 names it in both overlap tables and task 0.5 starts slice 5 after both merge, with a rebase                                                                   |
| Technical I2: the baby has no kiosk menu                                                              | Baby rename goes through the unlocked parent list of `baby-hub-five-parents`; nothing is invented                                                                                                                                       |
| Technical I3: the web client                                                                          | Same row, More rename and the setting on both roles in memory only (spec `web-client`, task 8c)                                                                                                                                         |

Round 5 rows that spoke of "Name of this phone", the Settings row and "no protocol change" (Technical I1) are superseded by this round.

The examples changed by these answers are "confirmed (owner, 2026-12-05)" in the example map; the four questions above stay open for the owner with their defaults.

**Round 7 (2026-12-06):** the owner confirmed all four pending questions. Settings › Connections is removed (hint and "Forget all" move to the end of the Home list; "Forget all" while monitoring opens the locked dialog); nothing manages a non-active connection at night; the baby name is not in the MAC; both messages carry the name. The overlap table now agrees with `simplify-navigation` (Connections page removed; More sheet: end, test alarm, rename this connection).

**Round 8 (2026-12-06, coordinator correction):** the round 7 claim "Home stays reachable while monitoring" was wrong and had been marked as owner-confirmed. `Entry.kt:175` shows `MonitoringScreen` whenever `app.monitoring` is true, Back sends the app to the background (`Entry.kt:282`), and the web client works the same. Removed: the "In use now" row state, the "Not monitored" label and its scenarios, the locked dialog on the Home trash and on "Forget all", the "Forget all while monitoring" scenario and the one-shot reopen state. Kept: the controller guard against forgetting the pairing of an active session, and "Rename this connection" in the More sheet. "Name of this device" is referred to as a Settings row.

**Round 9 (2026-12-08), Critical Reviewer round 2 on the revised artifacts (task 0.2), run by the planner:** 8/10, approve with changes. No `CRITICAL`.

| Finding                                                                                                                                                                                                                                                                                                                                      | Resolution                                                                                                                                                                                                                                                                                                                                                          |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| I1: task 0.5 waits for `simplify-navigation` to merge, but `simplify-navigation` 0.1 waits for this change: a deadlock                                                                                                                                                                                                                       | This change goes first. Slice 5 adds "Rename this connection" to today's More sheet; `simplify-navigation` later removes only the Settings row and the night choice and keeps the entry (§4a, task 0.5)                                                                                                                                                             |
| I2: the core cleans a peer name to 64 characters and never rejects it, while §1b said "rejected" and connection names are 1 to 30 characters: a 40-character baby name would be stored un-renameable as is                                                                                                                                   | §1b says what the core does; §1a cuts the peer name to 30 characters before the uniqueness check; the device name field takes at most 30; the core vector shows cleaning, not rejection (task 8b0.1)                                                                                                                                                                |
| I3: stale leftovers of round 8: the `settings_not_monitored_{id}` test id and the `inUseStop` key name parts that no longer exist                                                                                                                                                                                                            | Removed; `inUseClose` stays for the baby's "Stop monitoring to forget a parent device." dialog                                                                                                                                                                                                                                                                      |
| I4: four MODIFIED headers (`Saved pairings and connection names`, `Connection choice per role`, `Rename a connection`, `Adding a second parent device`) do not exist in the main specs, because `multi-parent-pairings` was archived with other names; archive would refuse, and main's `Settings structure` still lists a Connections group | `One stored pairing per role` is RENAMED to `Saved pairings and connection names` and keeps its scenarios; the other three are ADDED; `Settings structure` is MODIFIED (no Connections group, the row "Name of this device"); the three long requirements are split (`Default connection name`, `Buttons in the connection row`, `Name step at the end of pairing`) |
| M1: an old parent and a new baby (mixed versions during the alpha)                                                                                                                                                                                                                                                                           | Checked: `parse_pairing` reads `pin_ack` and `baby_proof` by key and ignores unknown keys, so an old parent pairs with a new baby; the "old baby without the field" vector covers the other direction                                                                                                                                                               |
| M2: `simplify-navigation` names `settings_device_name` but not `monitor_more_rename` in its test-id table                                                                                                                                                                                                                                    | Added to its table (task 0.4)                                                                                                                                                                                                                                                                                                                                       |

Checked without findings: the cap constant per role and the baby value 2 until `baby-hub-five-parents`; forget-all verification; the last-used day privacy; names off the lock screen; Home unreachable while monitoring (round 8) is consistent across design, specs and tasks.
