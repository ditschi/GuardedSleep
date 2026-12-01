# Proposal

## Why

In the owner's second field test (2026-11-28/29) a parent device with two saved baby devices could not add a third, and nothing said why: "Set up new devices" disappears at the cap. Removing a saved connection also seemed impossible. "Forget" exists only under Settings › Connections, that page is hidden while monitoring, and Home has no way to it.

The owner decided (2026-11-29):

- A device keeps up to **5 saved connections in each role**, on the parent device (5 baby devices) and on the baby device (5 parent devices).
- Users must be able to manage and delete saved connections.

Today the cap is 2 per role. `multi-parent-pairings` also caps the baby device at 2 parent devices, and that change is built but not yet archived (branch `feat/multi-parent-pairings`).

Five saved parent devices on one baby device changes the **security model**: five devices can then hear the nursery, and a sold or lost phone keeps a valid pairing until the baby device forgets it. It also changes a prior decision (the cap of 2 in `multi-parent-pairings`) and the stop-confirmation style of `redesign-calm-ui`. The Critical Reviewer and the Security Architect therefore apply (AGENTS.md §6).

The concept was drafted by three independent UX designers and merged by a UX expert. The merged concept is the basis of `design.md`.

## What Changes

- **Cap 5 per role.**
  - Each role keeps up to 5 saved pairings, each still sealed with its own Keystore key.
  - On the baby device, up to 5 parent devices are saved, but **at most 2 are connected at the same time**, as in `multi-parent-pairings`. The first two trusted parent devices get the places (owner D1, 2026-11-29).
  - A third parent device gets a calm "Not listening: two other parent devices are listening" screen. The baby device sends this "busy" outcome only after the pairing proof, and it raises no escalation.
- **Manage from every connection row.**
  - Every row on Home and in Settings › Connections gets a visible ⋮ button that opens one sheet: Rename, "Connect automatically" (parent only; it replaces the per-connection "Open at start" wording, which collides with the start mode), and Forget.
  - Tapping the row still starts the connection.
  - There is no detail page, no swipe and no long press.
- **"Last used"** per connection.
  - It is shown on the rows, in the sheet and in the cap sheet ("Used today", "12 days ago", "Never used").
  - It is stored as a day number inside the sealed pairing record, never sent and never logged.
- **Cap reached.**
  - "Set up new devices" (parent) and "Add parent device" (baby) never disappear. When the role is full, a quiet "5 of 5 saved" line appears.
  - The button then opens a cap sheet. It lists the saved connections, least recently used first. The user can forget one there through the normal confirmation and then set up the new device.
- **Managing while monitoring.**
  - Parent device:
    - Connections that are not in use can be renamed and forgotten at any time.
    - The connection in use is locked: "In use now. Stop monitoring to forget it." The sheet offers Stop, which opens the existing stop confirmation.
  - Baby device, after kiosk unlock:
    - Renaming is always possible.
    - A parent device that is connected right now can be forgotten in place, so a lost phone can be cut off without stopping the other parent's night (owner D2, 2026-11-29). The confirmation names who keeps listening.
    - Forgetting the only connected parent device offers "Stop and forget" next to "Keep monitoring".
- **Forget confirmation in the owner's style.**
  - Every forget confirmation shows "Keep" and "Forget" side by side and equal in size.
  - Its text says honestly that the other device still knows this one.
  - Settings › Connections adds a lost-phone hint: "To stop a lost device from listening, forget it on the baby device."
- **"Forget all connections"** (owner D3, 2026-11-29).
  - It sits at the bottom of Settings › Connections and is blocked while monitoring.
  - One confirmation names the counts.
  - It deletes every pairing record and its Keystore key, including records that cannot be read right now. App settings stay.
- **Troubleshooter step** for "the other device isn't online": if the other device was reset or forgot this connection, forget it here too and set it up again.
- **Copy**: new keys in all locales (`machineTranslated`). The busy notice is a critical key. User copy says "device", never "phone".

**Out of scope:**

- A sealed "forgotten" notice to the other device. It goes to the backlog as an IDEA: the baby device would forget automatically, and the parent device would only mark the row.
- A detail page per connection, and showing how a connection connects.
- Monitoring several baby devices at once from one parent device (backlog IDEA, use case UC-5). This change only labels saved baby devices that are not monitored.
- Remote revocation and key rotation (`DEFERRED`, AGENTS.md §9).
- Automatic deletion of unused connections and swipe-to-delete. Both become `REJECTED` in the backlog.
- Saved connections in the web client. The web keeps one pairing in memory only (AGENTS.md §7.2).

**Tier:** T0 (alpha). `multi-parent-pairings` is alpha scope (owner, 2026-11-29), and this change builds on it.

**Persona impact** (docs/concept/personas.md):

- **B, daily home:** gains the most. Two children, a partner's device, a babysitter and the grandparents fit, and stale entries can be cleaned up.
- **A, event and travel:** gains a travel-cot or venue connection without losing the home ones.
- **C, old devices:** gains the most from "Forget all" when a device is handed on.
- **Trade-off:** more saved parent devices mean more devices that can listen. The mitigations are the lost-phone hint, the "last used" line, forgetting on the baby device even while it monitors, and the cap of 2 connected at a time.

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `pairing`: cap 5 saved per role; a sealed "last used" day; forgetting a connection that is not in use without stopping; "Forget all connections".
- `device-setup`: the ⋮ connection sheet on Home and in Settings; cap line and cap sheet instead of a hidden add button; management rules while monitoring; equal-weight forget confirmations; lost-phone hint; "Connect automatically" naming.
- `link-supervision`: the baby hub runs links for up to 5 saved parent devices with at most 2 trusted; the "busy" outcome for a third parent device; forgetting a connected parent device in place.
- `connection-status`: troubleshooter step for a peer that forgot this connection; "Not monitored" on another saved baby device while monitoring.

Archive order: after `multi-parent-pairings` and `redesign-calm-ui`, whose newest requirement texts the MODIFIED blocks build on.

## Impact

- **Core (Rust):**
  - The baby hub (`multi-parent-pairings`) allows up to 5 links with at most 2 trusted.
  - A "busy" message (protocol v3, additive), sent only after the pin proof.
  - A hub operation to release and delete one link while monitoring.
  - Vectors, traces, sim scenarios, `ffi`/`wasm` and API snapshots.
- **Relay:** no change. Each pairing has its own room with one parent; `max_parents_per_room` stays.
- **Platform (Android):**
  - `PairingStore.MAX_PER_ROLE` 2 → 5, a "last used" day in the sealed record, forget-all over every slot.
  - `LinkController` (forget rules while monitoring, the hub forget, the busy outcome).
  - LAN admission tries up to 5 keys (`add-offline-lan`).
  - TURN allocation cap per address re-sized.
- **UI (Android):** `RoleHomeScreens.kt`, `SettingsScreen.kt` (ConnectionsPage), a new connection sheet and cap sheet, the forget confirmation, and the busy screen in `AlertScreens`.
- **ui-contract:** `ConnectionUi` gains the last-used day and an in-use flag; `AppState` gains the role cap; a busy parent state.
- **Web:** the troubleshooter step and the busy screen only.
- **Copy:** `locales/*.json`.
- **Other changes:**
  - `multi-parent-pairings`: its "at most 2 saved", "fewer than 2 saved parent pairings" and "at most 2 links" texts are superseded here.
  - `redesign-calm-ui`: the read-only Settings › Connections while monitoring is superseded.
  - `add-offline-lan`: admission keys.
- **Backlog:**
  - The IDEA "Saved connections as a list … panic button" is picked up and deleted.
  - New `REJECTED` items: swipe-to-delete and 90-day auto-delete.
  - New `IDEA` items: the sealed forgotten notice and the detail page.
- **Dependencies:** none added. **Permissions:** none added.
