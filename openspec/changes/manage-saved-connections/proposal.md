# Proposal

## Why

In the owner's second field test (2026-11-28/29) a parent device with two saved baby devices could not add a third, and nothing said why: "Set up new devices" disappears at the cap. Removing a saved connection also seemed impossible. "Forget" existed only under Settings › Connections, that page was hidden while monitoring, and Home had no way to it.

The owner decided (2026-11-29, 2026-12-02, 2026-12-05; the answers M1 to M8 of 2026-12-05 are folded in):

- A device keeps up to **5 saved connections per role**.
- Users must be able to manage and delete saved connections.
- Rename and delete are **icon buttons directly in each Home row** (owner, 2026-12-05, E1 and E2), not a ⋮ sheet. Settings has no Connections page (owner, 2026-12-06, Q1): rename and forget do not belong in Settings.
- The work is **split in two changes**:
  - This change covers the management UI and the parent role's cap of 5.
  - `baby-hub-five-parents` covers the baby role's cap of 5. That part needs core and protocol work: places in the baby hub, a clear "two parent devices are already connected" outcome, and reachability while both places are taken.

This change alters prior decisions of `multi-parent-pairings` (cap 2 per role) and `redesign-calm-ui` (connections read-only while monitoring, the confirmation style). The Critical Reviewer therefore applies (AGENTS.md §6). The security model is unchanged here apart from one more display name on the wire inside the DataChannel (design review round 6): the baby device keeps at most 2 saved parent devices until `baby-hub-five-parents` lands.

The concept was drafted by three independent UX designers and merged by a UX expert. The Critical Reviewer, Security Architect and Technical Architect reviewed the first version on 2026-12-02 (design "Review history").

## What Changes

- **Cap per role:** up to **5 saved baby devices on a parent device**. The baby device stays at 2 saved parent devices in this change. The cap is one constant per role, passed to the UI, never repeated as a literal.
- **Manage from every connection row, with icons** (owner, 2026-12-05).
  - Every row on Home shows a **pencil** (rename) and a **trash** (forget) button directly in the row, each at least 48 × 48 dp, with a label for TalkBack and no hidden menu. Settings has no Connections page.
  - Rename opens a small dialog with the name; forget always opens the confirmation dialog.
  - Parent rows keep one **⋮ menu** that holds only "Connect automatically" (owner, M1; it replaces the per-connection "Open at start" wording, which collides with the start mode). Baby rows have no ⋮.
  - Tapping the row (outside its buttons) still starts the connection. There is no detail page, no sheet, no swipe and no long press.
  - The connection in use keeps the locked behaviour: the trash opens "In use now. Stop monitoring to forget it." with Stop (parent) instead of a confirmation.
- **Default names are stored at pairing.**
  - A new connection is saved with a name: "Baby device", then "Baby device 2" and so on on a parent device; the peer's device name, or "Parent device", "Parent device 2" and so on, on a baby device. The name is stored in the sealed record, never derived from the list position.
  - The user can rename at the end of pairing (on both roles, before the kiosk lock on the baby device, owner M3) and at any time with the pencil.
- **Name of this device, on both roles** (owner, 2026-12-05, M4 and M5).
  - The device name a device sends to its peer is no longer the phone model (`Build.MODEL`). A new setting "Name of this device" holds it on the parent and on the baby device; empty (the default) sends nothing.
  - **Protocol change:** the baby device now also sends its device name to the parent, inside the sealed verification reply, the way the parent's name travels today. The core is the source of truth, so the vectors are blessed and the bindings regenerated (core slice 8b0). An empty name means no name, never the model name; devices that send no name keep pairing.
  - The parent's default name for a new baby connection is the name the baby sends, else the first free "Baby device" or "Baby device 2" (owner, M6).
- **Button labels** (owner, 2026-12-05): the parent's add button reads "Connect to a new baby device", the baby's reads "Set up new connection to parent".
- **Names are PII.** A connection name or device name never appears on the lock screen, in a notification, in a log or in a `toString`; it is shown only inside the unlocked app (consistent with `baby-hub-five-parents`, 2026-12-03).
- **Web client, same behaviour** (owner, 2026-12-05, 25.1): the browser shows its one in-memory connection in the same row with the same pencil, trash, dialogs and default name, and has the same "Name of this device" setting. Nothing is stored.
- **"Last used"** per connection.
  - It is shown on the rows and in the cap sheet ("Used today", "Used yesterday", "Last used 12 days ago", "Never used").
  - It is stored as a local calendar day inside the sealed pairing record, never sent and never logged.
- **Cap reached.**
  - "Connect to a new baby device" (parent) and "Set up new connection to parent" (baby) never disappear. When the role is full, a quiet "5 of 5 saved" line appears (on the baby device, "2 of 2").
  - The button then opens a cap sheet. It lists the saved connections, least recently used first, each with its trash button. The user can forget one there through the normal confirmation and then add the new device.
- **Managing while monitoring** (owner override, 2026-12-05, M2).
  - Home stays reachable while monitoring: its rows show "In use now" or "Not monitored"; the trash of the connection in use opens the locked dialog. There is no Settings › Connections page.
  - Parent device: the running monitor's More sheet gets "Rename this connection" (a session action, current connection only). The monitor offers no forget for the active connection anywhere; its trash on Home keeps the locked dialog "In use now. Stop monitoring to forget it." with Stop, which opens the existing stop confirmation. No screen manages a connection that is not in use during a night.
  - Baby device, after kiosk unlock: a parent device is renamed in its unlocked parent list (`baby-hub-five-parents`); no kiosk menu is added. A parent device can be forgotten only while the baby device is not monitoring (its trash says "Stop monitoring to forget a parent device."). Forgetting a parent device that is not connected while the baby monitors needs a core operation and comes with `baby-hub-five-parents` (owner, 2026-12-02).
- **Forget confirmations in the owner's style.**
  - "Keep" and "Forget" sit side by side and equal in size.
  - The text depends on the side: on the parent device it says the baby device still knows this device; on the baby device it says the parent device can no longer listen.
  - The end of the Home connection list shows a lost-device hint: "To stop a lost device from listening, forget it on the baby device."
- **"Forget all connections"** (owner D3, 2026-11-29).
  - It sits at the end of the Home connection list. While monitoring it opens the locked "In use now" dialog and deletes nothing.
  - One confirmation names the counts.
  - It deletes every pairing record and its Keystore key, the legacy single-pairing file included, and checks that each is gone. It cancels an open invite and snooze and restores Do Not Disturb like a single forget. App settings stay.
- **Not monitored.**
  - While a parent device monitors one baby device, its other saved baby devices say "Not monitored" on their Home rows.
  - The monitor screen always names the monitored baby device.
- **Troubleshooter step** for "the other device isn't online": if the other device was reset or forgot this connection, forget it here too and set it up again.
- **Copy**: new keys in all locales (`machineTranslated`). User copy says "device", never "phone".

**Out of scope:**

- The baby role's cap of 5, the hub's places and the "already two connected" outcome: `baby-hub-five-parents`.
- Forgetting a parent device on the baby device while the baby device monitors: `baby-hub-five-parents` (only parent devices that are not connected; owner, 2026-12-02).
- A sealed "forgotten" notice to the other device (backlog IDEA).
- A detail page per connection, and showing how a connection connects.
- Monitoring several baby devices at once from one parent device (backlog IDEA, use case UC-5). This change only labels saved baby devices that are not monitored.
- Remote revocation and key rotation (`DEFERRED`, AGENTS.md §9).
- Automatic deletion of unused connections and swipe-to-delete. Both become `REJECTED` in the backlog.
- A list of several saved connections in the web client. The web keeps one pairing in memory only (AGENTS.md §7.2); it gets the row, not the list.
- Any protocol change other than the optional baby device name (no new message, no change to a proof or to the relay).

**Tier:** T0 (alpha).

**Persona impact** (docs/concept/personas.md):

- **B, daily home:** gains the most. Two children, a travel cot and the grandparents' home fit on one parent device, and stale entries can be cleaned up.
- **A, event and travel:** gains a venue connection without losing the home ones.
- **C, old devices:** gains the most from "Forget all" when a device is handed on.
- **Trade-off:** a parent device with several saved baby devices monitors only one at a time. The "Not monitored" label makes that visible.

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `pairing`: the cap per role (parent 5, baby 2); default names stored at pairing (the peer's name first); the device name sent is the user's "Name of this device", never the phone model; the baby device sends its name to the parent (new requirement "Baby device name"); names stay off the lock screen, notifications and logs; a sealed "last used" day; forgetting one connection leaves the others; "Forget all connections".
- `device-setup`: pencil and trash buttons in every Home connection row, the ⋮ menu with "Connect automatically" only, no Settings › Connections page, the hint and "Forget all" at the end of the Home list; rename dialog, "Rename this connection" in the monitor's More sheet and rename at the end of pairing on both roles; the cap line and cap sheet instead of a hidden add button; the new add button labels; management rules while monitoring on both roles; equal-weight forget confirmations per side; the lost-device hint; the "Name of this device" setting on both roles.
- `web-client`: the one in-memory connection with the same row, dialogs, the More rename and the name setting on both roles.
- `connection-status`: the troubleshooter step for a peer that forgot this connection; "Not monitored" on other saved baby devices, and the monitored name on the monitor.

Archive order: after `multi-parent-pairings` and `redesign-calm-ui`, whose newest requirement texts the MODIFIED and REMOVED blocks build on. `baby-hub-five-parents` archives after this change.

## Impact

- **Platform (Android):**
  - `PairingStore` with a cap per role (parent 5, baby 2); slots created from the cap.
  - A last-used day in the sealed record, written through `update`.
  - `forgetAll()` with verified deletion.
  - `LinkController` forget rules while monitoring.
- **Test fixtures:** `TestPhones`, `FakeNet`, `AppGraph` and `RoleStateTest` stop hard-coding two slots.
- **UI (Android):** `RoleHomeScreens.kt`, `SettingsScreen.kt` (ConnectionsPage removed), one shared connection row with pencil, trash and the ⋮ menu, a rename dialog, "Rename this connection" in `ParentMonitorSheets.kt` (owned by `rework-noise-alerting`, PR #152, and edited by `simplify-navigation`; rebase after both merge), a name step at the end of pairing, a cap sheet, the forget confirmation on the equal-weight button row of `StopMonitoringDialog`, the monitor's name line, the "Name of this device" setting (`AppGraph.kt` stops reading `Build.MODEL`).
- **ui-contract:** `ConnectionUi` gains the last-used day and an in-use/connected flag; `AppState` gains the cap per role.
- **Web:** the troubleshooter step, the connection row with the same buttons and dialogs (`renameConnection` and `forgetConnection` in `web-controller.ts` stop being no-ops), the More rename, the name setting in memory on both roles (contract mirror of the new fields).
- **Core and protocol:** an optional device name on the baby's verification messages (`pin_ack`, `baby_proof`) in `guardedsleep-core` `protocol/data`, with vectors and traces blessed, a redacted `Debug` for the config name, and regenerated FFI and WASM bindings with their `api.txt` and `core.d.ts` snapshots. **Relay:** no change.
- **Copy:** `locales/*.json`.
- **Other changes:**
  - `multi-parent-pairings`: its "at most 2 saved" and "fewer than 2 saved parent pairings" texts are superseded here (parent side) and in `baby-hub-five-parents` (baby side).
  - `redesign-calm-ui`: the read-only Settings › Connections while monitoring is superseded: the page is removed (also by `simplify-navigation`); Home shows the labels at night.
  - `simplify-navigation` (branch `docs/simplify-navigation`): the More sheet is limited to session actions; "Rename this connection" is added to them (design "Overlaps").
  - `baby-hub-five-parents`: its baby-side examples and tasks speak of a ⋮ sheet on a parent row (example map "⋮ on B → Forget", "the sheet says Connected now…"). With this change the baby row has pencil and trash instead; that change's texts are aligned when it is next revised (its own rules stay: forget only while not connected).
- **Backlog:**
  - The IDEA "Saved connections as a list … panic button" is picked up and deleted.
  - New `REJECTED` items: swipe-to-delete and 90-day auto-delete.
  - New `IDEA` items: the sealed forgotten notice and the detail page.
- **Dependencies:** none added. **Permissions:** none added.
