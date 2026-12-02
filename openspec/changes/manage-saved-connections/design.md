# Design

## Context

See proposal.md, Why. The behaviour is in the specs; the examples are in example-map.md. This section names the state of the code that shapes the approach (read at `origin/main` 0048b842 and branch `feat/multi-parent-pairings` 8533c8eb).

- **Storage:** `PairingStore.kt` keeps `MAX_PER_ROLE = 2` slots per role, one sealed file and **one Keystore key per pairing**. `forget(role, id)` deletes both, and the slot list is fixed at construction (`require(slots.values.all { it.size == MAX_PER_ROLE })`). The record holds no dates. The connection name is in the record (`multi-parent-pairings`).
- **Add flow:** on `main`, `LinkController.newPairingId` gives the parent a free slot but makes the baby **replace its active pairing**, and Home always shows the baby's add button (`RoleHomeScreens.kt`, `canAdd = true`). On `feat/multi-parent-pairings` this is already fixed: the baby takes `pairAgainSlot ?: freeId(role)`, and Home reads `canAddPairing`.
- **Hub:** on `feat/multi-parent-pairings` the baby runs one core `Link` per saved parent pairing, at most 2, under `BabyHub` (join window, grace, release, rejoin, shared noise gate). A released parent escalates by design (that change's design §9 I1).
- **Relay:** one room per pairing, `max_parents_per_room = 1`. Nothing changes here: five pairings are five rooms.
- **UI:** `ConnectionsPage` is read-only while monitoring (`redesign-calm-ui`). The per-connection default is called "Connect automatically" in Settings (`settings.openAtStart.autoTitle`), while `native.ui.home.openAtStart` names the start mode. `ConfirmDialog` puts a large safe button over a small destructive one; `StopMonitoringDialog` switches to equal weight in `alpha-field-test-feedback` 6.9.
- **Forget while monitoring (parent):** `LinkController.forgetConnection` already deletes an idle pairing without stopping, and stops first for the active one.

## Goals / Non-Goals

**Goals:**

- One management surface (the connection sheet) reused on Home, in Settings and in the cap sheet.
- A cap that is one constant per role, passed to the UI, never repeated as a literal.
- Core-owned rules for the hub's places, the busy outcome and the in-place forget. The platform only executes them.

**Non-Goals:**

- No change to the relay, the invite format or the pairing proof.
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

The ⋮ button is 48 × 48 dp, at least 8 dp from the Start pill, labelled "More for {name}"; the row also carries a TalkBack custom action with the same label. The sheet's heading is the name with the last-used line. Focus returns to the ⋮ button on close. After a forget, focus moves to the role header and TalkBack announces "{name} forgotten".

### 2. Cap and slots

- `PairingStore.MAX_PER_ROLE` becomes 5 and is exposed to the contract as `AppState.connectionCap`. The UI gets the number from there for "5 of 5 saved" and the cap sheet copy.
- Existing installs keep their slots 0 and 1; slots 2–4 are created empty. There is no migration of records.
- The baby add flow keeps the `feat/multi-parent-pairings` rule (`pairAgainSlot ?: freeId`). This change adds the acceptance test that a full baby never overwrites a pairing.
- **Discarded:** a different cap per role (parent 5, baby 2). The owner chose 5 for both (2026-11-29).

### 3. Last used day

- Field `lastUsedDay: Int?` (days since the epoch, UTC) in the sealed pairing record, written by the platform when a session first verifies a link with that pairing (the parent's first `connected`, the baby hub's first trusted status for that link). It is written at most once per session per pairing.
- Display is relative to the local date: today, yesterday, N days, never.
- `toString` and every log line redact it; the log canary covers it.
- **Option: time of day as well.** Pros: more precise. Cons: more metadata on a lost device, no user need found. Discarded.

### 4. Hub places and the busy outcome (core)

- `BabyHub` accepts up to 5 links. A **place** is a trusted link or a link in its grace period. At most 2 places exist.
- When a further link's attempt becomes pin-proven while 2 places are taken, the hub sends `busy` over that attempt's DataChannel (protocol v3, additive message, validated like every other message), then releases the link.
- The parent core maps `busy` to a new link state `busy` (terminal for the session): no escalation, no retry, the platform stops monitoring and shows the busy screen.
- `busy` is only ever sent after the pin proof, so a stranger learns nothing.
- The join window rules are unchanged; with 5 saved, up to 5 links wait in it.
- **Options for a third parent:**
  - **A. The first two win; the third gets `busy` (recommended, owner D1).** Pros: no step at bedtime on an unattended baby device; no false alarm on the third. Cons: protocol and hub change.
  - **B. "Who listens tonight?" checklist at baby start.** Pros: deterministic, only 2 rooms. Cons: a nightly step in a dark nursery; a wrong tick locks out the parent on duty.
  - **C. A per-parent "may connect" switch.** Pros: persistent. Cons: "saved but off" is a new concept.

### 5. Forget a parent link in place (core)

- New hub input `ForgetLink(link)`: closes the link's attempt and mailboxes **with** a stop notice to that parent (it is a deliberate act), removes the link from the hub, and frees its place. The platform then deletes the pairing record and its Keystore key.
- When it is the only trusted link, the UI offers "Stop and forget", which runs `stop` and then deletes. The hub input refuses to remove the last trusted link on its own, so the platform cannot create an unmonitored running baby device.
- **Option: forget only after stopping (owner's first D2 answer).** Pros: no new core input. Cons: the other parent loses monitoring for the restart. Discarded once `multi-parent-pairings` became alpha scope (owner, 2026-12-01).
- Whether the stop notice to the forgotten parent is wise: it makes the forgotten parent show the calm "baby device stopped" notice instead of escalating. **Recommendation:** send it. A forget on the baby device is deliberate, and an escalation on a lost phone helps no one. Security Architect to confirm (review flag S4).

### 6. Managing while monitoring (parent)

- Settings › Connections becomes reachable while monitoring. The sheet of the connection in use replaces Forget with the locked note and Stop. Stop opens `StopMonitoringDialog`; on confirm, Home opens with the same sheet (`AppState` keeps a one-shot "reopen sheet for id").
- **Discarded:** B's combined "Stop and remove". A stop as a side effect of cleanup is the missed-alarm path.

### 7. Forget confirmations

- A new `ForgetDialog` with the equal-weight button row introduced for `StopMonitoringDialog` (`alpha-field-test-feedback` 6.9). Both share one composable for the row.
- `native.ui.forget.body` ("Monitoring stops …") is wrong for an idle row and is replaced by side-specific bodies.

### 8. Forget all

- `RolePairings.forgetAll()` loops over every slot of both roles and calls `clear()` on each store, which deletes the file and the Keystore alias whether or not the record can be decrypted. It then clears the defaults. Settings are untouched.
- One confirmation, no press-and-hold. Holding costs a separate TalkBack path and a Maestro special case for a harm that can be undone by scanning again.

### 9. Copy (English master, `locales/en.json`)

New keys follow `native.ui.connections.*`, `native.ui.forget.*` and `native.ui.forgetAll.*`. User copy says "device", never "phone" (project context).

| Key | English |
| --- | --- |
| `native.ui.connections.more` | More for {name} |
| `native.ui.connections.usedToday` / `usedYesterday` | Used today / Used yesterday |
| `native.ui.connections.usedDaysAgo` (plural) | Last used {n} day ago / Last used {n} days ago |
| `native.ui.connections.neverUsed` | Never used |
| `native.ui.connections.autoConnect` | Connect automatically |
| `native.ui.connections.inUseLocked` | In use now. Stop monitoring to forget it. |
| `native.ui.connections.capLine` | {max} of {max} saved |
| `native.ui.connections.capTitleParent` / `capTitleBaby` | This device already has {max} baby devices / This device already has {max} parent devices |
| `native.ui.connections.capBody` | Forget one to add another. To use it again later, scan its code again. |
| `native.ui.connections.lostDeviceHint` | To stop a lost device from listening, forget it on the baby device. |
| `native.ui.connections.notMonitored` | Not monitored |
| `native.ui.forget.forgetBaby` / `forgetParent` | Forget this baby device… / Forget this parent device… |
| `native.ui.forget.bodyParentSide` | This device stops using {name}. To use it again, scan a new code. The baby device still knows this device: forget it there too. |
| `native.ui.forget.bodyBabySide` | {name} can no longer listen. To use it again, show a new code. |
| `native.ui.forget.othersKeepListening` | {others} keeps listening. |
| `native.ui.forget.stopAndForget` | Stop and forget |
| `native.ui.forget.defaultNote` | {name} won't connect automatically any more. |
| `native.ui.forget.keep` | Keep |
| `native.ui.forgetAll.action` / `title` / `confirm` / `blocked` | Forget all connections / Forget all connections? / Forget all / Stop monitoring first. |
| `native.ui.forgetAll.body` (plurals) | This device forgets {babies} and {parents}. To connect again, scan new codes. The other devices still remember this device. |
| `core.peerAbsentForgottenStep` | If the other device was reset or forgot this connection, forget it here too and set it up again. |
| `native.ui.parent.busy` (critical) | Not listening: two other parent devices are listening to {name}. |

`native.ui.connections.readOnlyNote` is removed.

### 10. Test ids

`home_connection_more_{role}_{id}`, `connection_last_used_{role}_{id}`, `connection_sheet`, `connection_sheet_rename`, `connection_sheet_auto_connect`, `connection_sheet_forget`, `connection_sheet_locked_note`, `connection_sheet_stop_monitoring`, `connection_sheet_close`, `home_cap_line_{role}`, `cap_sheet_{role}`, `cap_sheet_forget_{id}`, `cap_sheet_new_pairing_{role}`, `dialog_forget` / `_confirm` / `_cancel` (kept), `settings_lost_device_hint`, `settings_forget_all`, `dialog_forget_all` / `_confirm` / `_cancel`, `home_not_monitored_{id}`, `parent_busy_screen` / `parent_busy_ok`. The `settings_connection_rename_*` / `settings_connection_forget_*` ids move into the sheet; the Maestro flows of `gate-ui-journeys` are updated.

### Privacy and layers

| Part | Layer |
| --- | --- |
| Places, busy outcome, `ForgetLink`, `busy` link state | Core (`guardedsleep-core` hub and link, protocol v3), bindings |
| Slots, last-used write, forget-all, Keystore deletion | Platform (`PairingStore`, `LinkController`) |
| Sheet, cap sheet, confirmations, busy screen, labels | UI/State (`app`, `ui-contract`) |

Effect on the §7 guardrails:

- §7.2: the last-used day is new data in the sealed record only; never in preferences, logs, Intents or URLs.
- §7.4: `busy` is validated like every signaling message and only sent after the pin proof.
- §7.6: the log canary covers the day.
- The relay sees five rooms per household instead of two. That is linkable metadata on the project server, accepted as for any pairing (`alpha-connection-model` "Relay-visible data").
- No new host, permission or dependency.

## Discarded alternatives

- **A detail page per connection** (designer B): depth and technical terms; backlog IDEA.
- **"Stop and remove" in one step on the parent** (designer B): the stop happens as a side effect.
- **Keeping the baby role at 2 until a security review** (designer A): contradicts the owner's decision; the review runs on this change instead.
- **Jumping straight into the scan after a forget in the cap sheet** (designer C): the user taps it.
- **Press-and-hold to confirm "Forget all"** (designers B, C): accessibility cost for a recoverable harm.
- **A dominant "Keep" button in confirmations:** the owner's equal-size style (2026-11-29).
- **A count line from 3 saved on:** noise (owner, 2026-12-01).
- **The third parent retries by itself when a place frees up:** hard to understand whether it is listening (owner, 2026-12-01).
- **A warning dialog when starting one of several saved baby devices:** the label is enough for the alpha (owner, 2026-12-01).
- **Swipe-to-delete, long press:** invisible to TalkBack, accidental, a second path. Backlog `REJECTED`.
- **Automatic deletion after 90 days without use:** it would remove seasonal connections such as the grandparents', and an unattended baby device cannot show the warning. Backlog `REJECTED`.
- **Time of day in "last used":** more metadata on a lost device, no need.

## Risks / Trade-offs

- [Five devices can hear the nursery] → lost-device hint, last-used line, in-place forget on the baby, at most 2 connected; remote revocation stays `DEFERRED`.
- [Up to 5 waiting rooms during the join window: battery, relay load, linkable metadata] → measure in the emulator gate with 5 saved (task 9); if the cost is high, open only links used in the last 30 days in the window (follow-up, not built).
- [LAN admission tries up to 5 keys, TURN allocations per address grow] → `add-offline-lan` and the server's TURN cap are re-sized in tasks 2 and 9.
- [The busy outcome is a new protocol message] → additive, optional when parsing, vectors through every binding.
- [One parent device monitors only one of several baby devices] → "Not monitored" label; monitoring several at once stays an IDEA (UC-5).
- [Overlapping changes] → this change needs `multi-parent-pairings` merged first; MODIFIED blocks build on its texts and on `redesign-calm-ui`. The REMOVED "Connections read-only while monitoring" requires `redesign-calm-ui` archived first.

## Migration Plan

The app is not released. Existing installs keep their 2 slots and gain 3 empty ones; records without `lastUsedDay` show "Never used" until the next verified session. Archive order: `multi-parent-pairings`, `redesign-calm-ui`, then this change. `alpha-field-test-feedback` 6.9 (equal-weight stop dialog) lands first; this change reuses its button row.

## Review history

**Pending:** Security Architect (S1 five trusted listeners, S2 join-window rooms and metadata, S3 LAN admission keys and TURN cap, S4 the busy reply and the stop notice on in-place forget, S5 the stored day, S6 forget-all and Keystore), Technical Architect (T1 protocol and hub, T2 `ForgetLink`, T3 where the last-used day is written), Critical Reviewer (mandatory: prior decisions of `multi-parent-pairings` and `redesign-calm-ui`, security model). Task 1 runs these reviews before any code.
