# Design

## Context

See proposal.md, Why. The behaviour is in the specs; the examples are in example-map.md. The hub is read at branch `feat/multi-parent-pairings` 8533c8eb; the Technical Review of 2026-12-02 (round 1 of `manage-saved-connections`) located the code.

- **Hub constants** (`crates/guardedsleep-core/src/hub.rs`):
  - `MAX_PARENT_LINKS = 2`, `JOIN_WINDOW_MS = 120 s`, `PARENT_GRACE_MS = 300 s`, `RELEASED_PROBE_OPEN_MS = 60 s`, `RELEASED_PROBE_EVERY_MS = 600 s`, `REJOIN_OPEN_MS = 120 s`.
  - `BabyHub::new` rejects more than 2 links (`ConfigError::InvalidHub`).
  - `other_parent` is computed only when `n == MAX_PARENT_LINKS`.
- **Trust decision:** `Link::trust_parent` / `on_parent_proof` (`link.rs`) trusts a proven parent inside the `Link`. The hub sees the result only afterwards, in `evaluate`, so three links proven in one `drive_all` pass would all be trusted.
- **Ids:** hub link ids are indexes into `HubConfig.links` (`Run.slots[link]`, names by position), so removing a link shifts every later id.
- **Parent escalation** (`link.rs`):
  - `LEVEL1_MS = 20 s` (quiet hint), level 2 at `alarm_after_ms = 60 s` (vibration), `LEVEL3_MS = 180 s` (loud alarm).
  - `Link::terminal()` is a no-op for a link that was ever verified.
- **Wire name:** `busy` already exists as `TalkDenyReason::Busy` (`"reason":"busy"`).
- **Test fixtures:** `TestPhones` has one baby and one parent phone, a two-party seeding helper and two hard-coded slots. `manage-saved-connections` task 1.1 derives the slots from the cap; this change needs N parent phones.
- **LAN:** `add-offline-lan` specifies a constant-time loop over at most 4 memory-only keys on the PC relay and one pairing per Android listener.

## Goals / Non-Goals

**Goals:**

- Every rule about places, the "places full" outcome and dropping a link lives in the core hub. The platform executes it and maps it to UI.
- A further parent device learns "places full" before its 60-second escalation stage.
- A "places full" message can never silence a parent that was listening, or a parent fooled by an old pairing.

**Non-Goals:**

- More than 2 connected parent devices.
- A per-night choice of which saved parent devices may connect.
- A notice to a forgotten parent device.

## Decisions

### 1. Constants and places

- Split `MAX_PARENT_LINKS` into `MAX_SAVED_PARENT_LINKS = 5` and `MAX_TRUSTED_PARENT_LINKS = 2`. Update `HubConfig` docs, the `ConfigError::InvalidHub` text and `the_constants_keep_their_documented_relations`.
- **A place** is held by a trusted link, and by a link that is down with its grace running. Grace runs only while another link is trusted (unchanged rule of "Parent grace period"). With nobody trusted, no place is held, and the first link whose proof verifies wins.
- **Where the decision is made:**
  - Before every `with_link` call, the hub computes `places_taken` from the live trusted set plus the grace members and puts it into `BabyShared`, which is already swapped in per call.
  - `trust_parent` reads it. When the places are full, it takes a new path, `refuse_places_full`: send the outcome, `close_live`, no `on_trusted`, no `BabyProof`.
  - The hub then marks the member `Released` with `ReleaseReason::PlacesFull`.
  - This keeps the rule in the core and the `Link` free of hub knowledge, and it cannot trust three links in one pass.
- **Option: the hub decides after the fact and releases the third.** Pros: no change to `Link`. Cons: a third link is trusted for a moment and may already get audio. Discarded.

### 2. The "places full" message

- Protocol v3 adds an additive message `places_full { mac }`. It is validated like every message and optional when parsing, so an older parent ignores it and escalates, which is fail-safe.
- `mac` carries the same `baby_proof_mac` bytes as `BabyProof` for this attempt. No new HMAC purpose, so AGENTS.md §7.3 stays true.
- The parent verifies it like `BabyProof`. Only a parent whose pin and baby proof check out accepts it. A holder of the PSK alone, such as a sold phone, cannot produce it, and neither can a relay. A stranger without a valid pairing proof never gets it, because the baby sends it only on the `trust_parent` path.
- **Parent side:**
  - The core emits `LinkEvent::PlacesFull` and enters a new idle mode `PlacesFull`, only when the link was never verified in this session.
  - A link that was verified in this session ignores the message: no state change, normal escalation.
  - This mode is separate from `terminal()`, which does nothing for verified links.
- **Option: a plain unauthenticated "busy".** Pros: simpler. Cons: any PSK holder could silence a parent quietly, which is worse than today's attacker, who can only cause an alarm (Security C1/C2, Technical I3). Discarded.

### 3. Reachability while full

The outcome can only be sent while the third parent's link has its mailboxes open. Never-trusted links are released at the end of the join window and open only 60 s every 10 min.

The owner chose a faster cadence while full (2026-12-02):

- **Option A, a faster cadence while 2 places are held (chosen).** Released links open for `RELEASED_PROBE_OPEN_MS = 60 s` every `FULL_PROBE_EVERY_MS = 90 s`. The worst case is a parent that starts just after an opening closed: it waits 30 s, plus the attempt (well below 10 s on a working path). That is about 40 s, before the parent's 60 s vibration stage, so "never the alarm" holds.
  - Pros: the answer always arrives before the alarm.
  - Cons: while full, every other saved pairing's mailbox is open two thirds of the time. That costs battery and relay traffic, and the project server can link the rooms of one household. The cost is measured in the gate (task 10.2).
- **Option B, open all night while full.** Pros: an instant answer. Cons: up to 3 extra relay connections all night.
- **Option C, accept the delay with a parent-side rule that suppresses escalation for a session that never connected.** Pros: no extra openings. Cons: new core logic that delays a real alarm.
- **Discarded:** the owner's literal "every 2 minutes": 60 s every 120 s could deliver the answer after about 65 s, past the vibration stage. The owner's "never the alarm" decides.

While fewer than 2 places are held, the cadence stays 60 s every 10 min.

### 4. Parent presentation

- `LinkEvent::PlacesFull` maps to a contract state `ParentState.PLACES_FULL`.
- The platform:
  - stops monitoring (the foreground service ends);
  - shows the notice screen;
  - posts one notification with the quiet tone of connection stage 1, visible on the lock screen and kept until OK;
  - clears it on OK and returns to Home.
- It is not an alarm channel, so it does not bypass Do Not Disturb. A parent in Do Not Disturb sees the notification without the sound. That is acceptable, because nothing was being monitored yet.
- Until the answer, the parent shows the normal neutral "Connecting…" and, after about 20 s, the quiet hint.

### 5. Forgetting a parent link that is not connected

- **Hub:**
  - A new hub input `ForgetLink(link)` is valid in every phase except trusted. It closes the live attempt and the mailboxes for good, without a stop notice: release semantics, so the forgotten parent escalates (Security I1).
  - The member is marked with a tombstone `Phase::Forgotten`. `evaluate`, `sync_links`, `rejoin`, `run_openings` and the status `total` skip it. The ids stay stable (Technical I4).
  - Events: `HubEvent::LinkForgotten { link }` and `HubEvent::ForgetRefused { link }`. A trusted target is refused.
- **Platform order:**
  1. Write a non-secret marker "forgetting slot N" into settings.
  2. Send `ForgetLink`.
  3. On `LinkForgotten`, delete the record, the key, the resume flag and the per-slot settings, then clear the marker.
  - On `ForgetRefused` (the parent connected meanwhile), the platform clears the marker and the sheet shows the "Connected now …" note.
  - At every start, a pending marker is completed before the hub starts, so a crash between the steps never brings the forgotten parent back (Security I3).
- **Discarded:**
  - Deleting first and then closing: a refusal would leave a running hub without its record.
  - A stop notice to the forgotten parent: a wrongly forgotten parent would sit calm and unmonitored (Security I1, Critical C2).
  - Forgetting a connected parent in place: owner, 2026-12-02.

### 6. Who is listening

The hub status already lists the links with their state. The platform maps the link ids to the local connection names, which never leave the device. Touch-wake shows "N of 2 parent devices connected: names". The other-parent line on the parent uses `n >= 2` instead of `n == 2`.

### 7. LAN and TURN

- **Android listener:**
  - It admits any of the up to 5 saved parent pairings. A constant-time loop checks every admission key without an early exit, and the socket is bound to the matching link.
  - Keys stay in memory only.
  - The `add-offline-lan` design and tasks are aligned: a PC relay hosting a baby device holds up to 5 keys for it, and a further pairing is refused with a plain message.
- **TURN:**
  - The server's per-address allocation cap is derived from 2 trusted links plus 1 answering attempt: 6 holders, as already set for two parents in `multi-parent-pairings`.
  - It is documented with the numbers, not scaled with the number of saved pairings.

### 8. Copy (English master)

| Key | English | Critical |
| --- | --- | --- |
| `native.ui.parent.placesFull` | Not listening: two other parent devices are connected to {name}. | yes |
| `native.ui.parent.placesFullNotification` | Not listening to {name}: two other parent devices are connected. | yes |
| `native.ui.baby.status.listeningCount` | {connected} of 2 parent devices connected | yes |
| `native.ui.baby.status.listeningNames` | {connected} of 2 parent devices connected: {names} | yes |
| `native.ui.connections.connectedLocked` | Connected now. You can forget it when it is not connected. | |

`native.ui.connections.babyMonitoringLocked` from `manage-saved-connections` is removed: forgetting a parent that is not connected is allowed while monitoring.

### Privacy and layers

| Part | Layer |
| --- | --- |
| Places, `places_full`, cadence while full, `ForgetLink`, parent idle mode | Core (`hub.rs`, `link.rs`, protocol v3), bindings |
| Multi-key LAN admission | Relay (`guardedsleep-relay`), platform sockets |
| TURN cap | Server |
| Forget marker and order, names in the status, notice and notification | Platform, UI |

Effect on the §7 guardrails:

- §7.3: `places_full` reuses the baby proof MAC; no new crypto.
- §7.4: the message is validated and authenticated; a stranger gets nothing.
- §7.8: the LAN admission loop is constant-time over memory-only keys.
- **Relay-visible data:** while full, the other saved rooms open more often, so the project server sees more rooms of one household with related timing. Accepted for the alpha and measured (task 10.2).
- No new host, permission or dependency.

## Discarded alternatives

- **A per-night choice on the baby device** ("who listens tonight?") or **a per-parent "may connect" switch:** the owner wants every saved parent device to be able to connect (2026-12-02).
- **A plain unauthenticated "busy":** silences a parent for any PSK holder (§2).
- **Deciding places after the fact:** a third link is trusted for a moment (§1).
- **Opening all night while full, or suppressing escalation until the answer** (§3, options B and C).
- **60 s every 2 minutes:** the answer could arrive after the vibration stage (§3).
- **The quiet notice also for a parent that was already connected tonight:** it would silence the parent on duty (owner, 2026-12-02).
- **Forgetting a connected parent in place, with or without the device credential:** owner, 2026-12-02.
- **A stop notice to a forgotten parent; deleting the record before the hub confirms** (§5).
- **Showing only the count of listening devices:** a stale or lost phone that took a place would go unnoticed (owner, 2026-12-02).

## Risks / Trade-offs

- [Five devices can hear the nursery] → at most 2 connected, the names of who listens on touch-wake, forgetting any not-connected parent on the baby; remote revocation stays `DEFERRED`.
- [Battery and relay traffic while full, linkable rooms] → the faster cadence only while both places are held; measured in the gate with 5 saved and 2 connected over 30 minutes; the alpha's pass threshold is recorded with the measurement (task 10.2).
- [An older parent app ignores `places_full`] → it escalates as today: noisy, not silent.
- [A parent in Do Not Disturb hears no notification sound] → nothing was monitored yet; the notice stays on the lock screen.
- [Overlapping changes] → archive after `multi-parent-pairings`, `redesign-calm-ui` and `manage-saved-connections`; `add-offline-lan` is aligned in task 8.

## Migration Plan

The app is not released. The baby cap rises from 2 to 5 only in the slice that also makes the hub accept 5 links (task 6), so no build in between holds pairings that the hub ignores. Old parent builds ignore `places_full`.

## Review history

**Round 1 (2026-12-02, on the combined first version of `manage-saved-connections`):** the hub findings are answered here.

| Finding | Resolution |
| --- | --- |
| Technical C1: busy cannot arrive in time | Cadence while full (§3); scenario "Answer before the vibration stage" |
| Technical C2, Critical C1: busy silently ends a session | Only a session that never connected ends; one sound and a lock-screen notification until OK; a parent that was connected escalates (§2, §4) |
| Security C1/C2, Technical I3: unauthenticated busy, PSK proof vs pin proof, name clash | `places_full { mac }` with the baby proof MAC, accepted only after verification; renamed (§2) |
| Technical I1, Critical I3: place undefined when nobody is trusted | Definition in §1 and "Parent grace period"; scenario "Nobody listening, first one wins" |
| Technical I2: trust decided inside `Link` | `places_taken` in `BabyShared`, `refuse_places_full` (§1) |
| Technical C3/I4, Security I1/I3/I4: forget order, states, ids, stop notice | `ForgetLink` for every non-trusted phase, tombstone, events, marker, no stop notice (§5) |
| Technical I5: `n == 2` | `n >= 2`; MODIFIED "Other parent status" and "Baby unit status on touch-wake" |
| Technical I6, Critical I4: baby cap before the hub | Cap 5 only in task 6, together with the hub |
| Technical I7: TestPhones with one parent | Task 1 |
| Security I5: stale phone takes a place | Names on touch-wake (§6) |
| Security S3, Technical: LAN keys and TURN cap | §7, task 8 |
| Security minor: released link after places full probes without need | It follows the normal cadence; repeated `places_full` answers are limited to one per opening per link (§3) |

**Round 2: pending** (task 0.2): Security Architect, Technical Architect and Critical Reviewer on this change.
