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

- One management surface (the connection sheet), reused on Home, in Settings and in the cap sheet.
- A cap that is one constant per role, passed to the UI, never repeated as a literal; `baby-hub-five-parents` changes only the baby value.

**Non-Goals:**

- No core, relay or protocol change. The baby hub, its places and the "already two connected" outcome belong to `baby-hub-five-parents`.
- No new storage outside the sealed pairing record.
- No web list: the web client keeps its single in-memory pairing.

## Decisions

### 1. Where a connection is managed

- **Option A: a ⋮ sheet per row (recommended).**
  - Pros: one visible entry point, one level deep; the same component on Home, in Settings and in the cap sheet; TalkBack reaches it as its own button.
  - Cons: one more control per row; the sheet must not offer Start, so the row and the sheet stay distinct.
- **Option B: a detail page per connection.**
  - Pros: room for more facts (set-up date, how it connects).
  - Cons: a second level; "how it connects" invites technical terms; more screens to test and translate.
- **Recommendation:** A. B goes to the backlog as an IDEA.

Details of the sheet:

- The ⋮ button is 48 × 48 dp, at least 8 dp from the Start pill, and labelled "More for {name}". The row also carries a TalkBack custom action with the same label.
- The sheet's heading is the name, followed by the last-used line.
- Focus returns to the ⋮ button when the sheet closes. After a forget, focus moves to the role header and TalkBack announces "{name} forgotten".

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

### 4. Managing while monitoring

- **Settings › Connections** becomes reachable while monitoring.
- **Parent:**
  - The sheet of the connection in use replaces Forget with the locked note and Stop.
  - Stop opens `StopMonitoringDialog`. When the stop is confirmed, Home opens with the same sheet. The "reopen sheet for id" is a one-shot UI state in `app` (saved instance state), not in `AppState` (Technical Review I10).
- **Baby:** Forget is offered only while the baby device is not monitoring; while monitoring the sheet shows "Stop monitoring to forget a parent device." The running hub holds every saved parent link in memory, so dropping one while monitoring needs a core operation; that moves to `baby-hub-five-parents` (owner, 2026-12-02).
- **Discarded:**
  - B's combined "Stop and remove": a stop as a side effect of cleanup is the missed-alarm path.
  - Forgetting a connected parent in place on the baby, with or without the device credential (owner, 2026-12-02): it needs a new hub operation, and a mistaken tap would silently cut off a parent at night.

### 5. Forget confirmations

- A new `ForgetDialog` uses the equal-weight button row introduced for `StopMonitoringDialog` (`alpha-field-test-feedback` 6.9). Both share one composable for that row.
- The body depends on the side (Critical Review I5). On the baby side it says that the parent device is not told and only sees that the baby device stopped (round-2 review C1).
- The dialog holds the pairing's opaque local id, not a slot index. On Forget it re-checks: if that pairing is in use now, or no longer saved, nothing is deleted and the sheet shows the locked note (round-2 review I2).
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

| Key                                                                       | English                                                                                                                                      | Critical |
| ------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- | -------- |
| `native.ui.connections.more`                                              | More for {name}                                                                                                                              |          |
| `native.ui.connections.usedToday` / `usedYesterday`                       | Used today / Used yesterday                                                                                                                  |          |
| `native.ui.connections.usedDaysAgo` (plural)                              | Last used {n} day ago / Last used {n} days ago                                                                                               |          |
| `native.ui.connections.neverUsed`                                         | Never used                                                                                                                                   |          |
| `native.ui.connections.autoConnect`                                       | Connect automatically                                                                                                                        |          |
| `native.ui.connections.inUseLocked`                                       | In use now. Stop monitoring to forget it.                                                                                                    |          |
| `native.ui.connections.babyMonitoringLocked`                              | Stop monitoring to forget a parent device.                                                                                                   |          |
| `native.ui.connections.capLine`                                           | {max} of {max} saved                                                                                                                         |          |
| `native.ui.connections.capTitleParent` / `capTitleBaby`                   | This device already has {max} baby devices / This device already has {max} parent devices                                                    |          |
| `native.ui.connections.capBodyParent`                                     | Forget one to add another. To use it again later, scan its code again.                                                                       |          |
| `native.ui.connections.capBodyBaby`                                       | Forget one to add another. To use it again later, show a new code.                                                                           |          |
| `native.ui.connections.lostDeviceHint`                                    | To stop a lost device from listening, forget it on the baby device.                                                                          |          |
| `native.ui.connections.notMonitored`                                      | Not monitored                                                                                                                                | yes      |
| `native.ui.monitor.monitoring`                                            | Monitoring {name}                                                                                                                            | yes      |
| `native.ui.forget.forgetBaby` / `forgetParent`                            | Forget this baby device… / Forget this parent device…                                                                                        |          |
| `native.ui.forget.bodyParentSide`                                         | This device stops using {name}. To use it again, scan a new code. The baby device still knows this device: forget it there too.              |          |
| `native.ui.forget.bodyBabySide`                                           | {name} can no longer listen. It is not told and only sees that this baby device stopped. To use it again, show a new code.                   |          |
| `native.ui.forget.defaultNote`                                            | {name} won't connect automatically any more.                                                                                                 |          |
| `native.ui.forget.keep`                                                   | Keep                                                                                                                                         |          |
| `native.ui.forgetAll.action` / `title` / `confirm` / `blocked` / `failed` | Forget all connections / Forget all connections? / Forget all / Stop monitoring first. / Not every connection could be forgotten. Try again. |          |
| `native.ui.forgetAll.body` (plurals)                                      | This device forgets {babies} and {parents}. To connect again, scan new codes. The other devices still remember this device.                  |          |
| `core.peerAbsentForgottenStep`                                            | If the other device was reset or forgot this connection, forget it here too and set it up again.                                             | yes      |

`native.ui.connections.readOnlyNote` is removed.

### 8. Test ids

- **New:**
  - Home rows: `home_connection_more_{role}_{id}`, `connection_last_used_{role}_{id}`, `settings_not_monitored_{id}`, `monitor_monitored_name`.
  - Connection sheet: `connection_sheet`, `connection_sheet_rename`, `connection_sheet_auto_connect`, `connection_sheet_forget`, `connection_sheet_locked_note`, `connection_sheet_baby_monitoring_note`, `connection_sheet_stop_monitoring`, `connection_sheet_close`.
  - Cap: `home_cap_line_{role}`, `cap_sheet_{role}`, `cap_sheet_forget_{id}`, `cap_sheet_new_pairing_{role}`.
  - Settings: `settings_lost_device_hint`, `settings_forget_all`, `dialog_forget_all` / `_confirm` / `_cancel`.
- **Kept:** `dialog_forget` / `_confirm` / `_cancel`.
- **Moved:** the `settings_connection_rename_*` / `settings_connection_forget_*` ids move into the sheet. The Maestro flows of `gate-ui-journeys` are updated.

### Privacy and layers

| Part                                                                   | Layer                                       |
| ---------------------------------------------------------------------- | ------------------------------------------- |
| Slots and cap per role, last-used write, forget-all, Keystore deletion | Platform (`PairingStore`, `LinkController`) |
| Sheet, cap sheet, confirmations, labels, reopen-sheet state            | UI (`app`) on `ui-contract` models          |

Effect on the §7 guardrails:

- §7.2: the last-used day is new data in the sealed record only, never in preferences, logs, Intents or URLs. Forget-all deletes the legacy file too.
- §7.6: `toString` redaction and a decoded-message test cover the day.
- No core, relay or protocol change. No new host, permission or dependency. The relay sees one room per saved pairing that is in use, as today.

## Discarded alternatives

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

## Risks / Trade-offs

- [One parent device monitors only one of several saved baby devices] → "Not monitored" on Home and in Settings, and the monitored name always on the monitor; monitoring several at once stays an IDEA (UC-5).
- [A stale or lost parent device stays trusted on the baby until forgotten there] → lost-device hint, last-used line, forget on the baby whenever that parent is not connected; remote revocation stays `DEFERRED`.
- [Overlapping changes] → this change needs `multi-parent-pairings` merged first; MODIFIED blocks build on its texts and on `redesign-calm-ui`; the REMOVED "Connections read-only while monitoring" needs `redesign-calm-ui` archived first.

## Migration Plan

The app is not released. Existing installs keep their slots and gain empty ones up to the cap. Records without `lastUsedDay` show "Never used" until the next verified session. Archive order: `multi-parent-pairings`, `redesign-calm-ui`, this change, then `baby-hub-five-parents`. `alpha-field-test-feedback` 6.9 (equal-weight stop dialog) lands first; this change reuses its button row.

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
