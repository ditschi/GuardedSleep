# Design

## Context

See proposal.md, Why. The behaviour is in the specs; the examples are in example-map.md. The hub is read at branch `feat/multi-parent-pairings` 8533c8eb; the Technical Reviews of 2026-12-02 located the code.

- **Hub** (`crates/guardedsleep-core/src/hub.rs`):
  - `MAX_PARENT_LINKS = 2`, `JOIN_WINDOW_MS = 120 s`, `PARENT_GRACE_MS = 300 s`, `RELEASED_PROBE_OPEN_MS = 60 s`, `RELEASED_PROBE_EVERY_MS = 600 s`, `REJOIN_OPEN_MS = 120 s`, `REJOIN_MIN_INTERVAL_MS = 10 s`.
  - `BabyHub::new` rejects more than 2 links.
  - `other_parent` is computed only for `n == MAX_PARENT_LINKS`.
  - `next_probe_at` is set at release or opening time.
- **Trust** (`link.rs`):
  - `trust_parent` / `on_parent_proof` trusts a proven parent inside the `Link`.
  - `on_parent_pin` trusts a first-pin parent without `trust_parent`.
  - `mark_talk_trusted()` runs before any new check could.
  - The hub sees the result only in `evaluate`, from a cached flag.
- **Ids:** hub link ids are indexes into `HubConfig.links`.
- **Parent flags:**
  - `ever_verified` is seeded from the persisted `paired_before`.
  - `verified_in_run` is false after every fresh `Link`, including a resume.
  - `quiet-until-first-connection` adds the persisted `connected_since_start`. This change keys the session rule on it.
- **Wire name:** `busy` is taken by `TalkDenyReason::Busy`.
- **Test fixtures:** `TestPhones` has one baby and one parent phone.
- **LAN:** the Android listener and the room-less admission are `add-offline-lan` (not built). That change caps a PC relay at 4 keys and an Android listener at one pairing.

## Goals / Non-Goals

**Goals:**

- Every rule about places, joining, `places_full` and dropping a link lives in the core hub. The platform executes it and maps it to UI.
- A `places_full` can never silence a parent that was connected since its start, or one that a holder of an old pairing tries to fool.
- After the join window, the baby device searches only for parents that were trusted tonight.

**Non-Goals:** more than 2 connected parents; a per-night choice; a notice to a forgotten parent; building the LAN listener.

## Decisions

### 1. Constants and places

- Split `MAX_PARENT_LINKS` into `MAX_SAVED_PARENT_LINKS = 5` and `MAX_TRUSTED_PARENT_LINKS = 2`.
  - Update the `HubConfig` docs, the `ConfigError::InvalidHub` text and `the_constants_keep_their_documented_relations`.
- **Place rule** (Technical Review round 2 C2): refuse a proven link L when either holds:
  - `trusted_others(L) >= 2`, or
  - L holds no grace claim, and `trusted_others(L) + grace_holders_other_than(L) >= 2`.
- A grace claim exists only while another link is trusted, so with nobody trusted no place is held.
- The inputs come from the live `hub_trusted()` set, not the cached flag. Before every `with_link`, the hub writes them into `BabyShared`, which is already swapped in per call.
- **Where the check runs:**
  - In `trust_parent` and in the first-pin path of `on_parent_pin`, before `mark_talk_trusted()`.
  - When full, it takes `refuse_places_full`: send the outcome, `end_window` for this link, close the attempt after the linger of §2, no `on_trusted`, no `BabyProof`.
  - The link reports `LinkEvent::RefusedPlacesFull`, and the hub marks the member `Released` with `ReleaseReason::PlacesFull`.
- **Option: decide after the fact and release the third.** Pros: no change to `Link`. Cons: a third link is trusted for a moment and may get audio or talk rights. Discarded.

### 2. The `places_full` message

- **Wire:** protocol v3 gets an additive `places_full { mac }`, validated like every message and optional when parsing.
- **The MAC:**
  - `mac` is the `baby_proof_mac` for **this attempt**, the same bytes `BabyProof` would carry.
  - It is keyed by the parent secret's pin subkey and binds the attempt's DTLS fingerprints. The baby generates a fresh DTLS certificate for every attempt, and a test asserts it (Security round 2 I2).
  - So a replay from an earlier attempt fails, a holder of the PSK alone cannot produce it, and neither can a relay.
  - No new HMAC purpose, so AGENTS.md §7.3 stays true.
- **Option: a separate purpose `gs-places-full/1`.** Pros: domain separation. Cons: a new HKDF info string and a guardrail edit. The MAC is only ever accepted in the one state where `BabyProof` would also be accepted, so cross-use gains an attacker nothing. Recommendation: reuse. The Security Architect may still ask for the purpose in round 3.
- **Parent processing order** (Security round 2 I1):
  1. Accept `places_full` only while the baby proof is due on the current attempt.
  2. Verify the MAC.
  3. A bad MAC goes to the existing `refuse_baby` path (a mismatch, as for a bad `BabyProof`).
  4. With a good MAC, check `connected_once` (`connected_since_start || verified_in_run`):
     - if false, emit `LinkEvent::PlacesFull` and enter `Mode::PlacesFull` (stopped, no escalation, no retry);
     - if true, keep the state, record the cause for the cause line, and escalate as usual.
- **Delivery** (Technical round 2 I6): after sending, the baby keeps the attempt open until the parent closes it, or at most 2 s, so a real DataChannel delivers the message. An emulator-gate check covers it.
- **Old parents:** a negative vector proves that an unknown message type before the proof is ignored without closing the link. An old parent then times out and warns quietly (`quiet-until-first-connection`) or escalates if it was connected since its start: noisy at worst, never silent.
- **Option: a plain unauthenticated "busy".** Discarded: any PSK holder could silence a parent.

### 3. Joining: window, rejoin, released links

- **Join window:** unchanged timing (2 minutes after the start and after the first trusted link, whichever is later).
- **When the window closes:**
  - Never-trusted links are released and **stay closed**: no `next_probe_at`.
  - Links trusted in this session and released after grace keep `RELEASED_PROBE_OPEN_MS` every `RELEASED_PROBE_EVERY_MS` (owner, 2026-12-02).
  - The hub keeps a per-link `trusted_in_session` bit for this.
- **Rejoin:** the existing `reopen_join` (from a trusted parent link or the unlocked baby UI, at most once every 10 s) opens every released link for 2 minutes, never-trusted ones included. `places_full` can be answered in that window.
- **Answer limit:** after a `places_full`, that link's window ends (`end_window`), so a retrying parent costs one handshake per window, not one per backoff step (Technical round 2 I5, Security M2).
- **Discarded:**
  - The faster cadence while full (60 s every 90 s, first draft of this change): it searches all night for parents who may never come and shows the relay when both places are held (Security round 2 I3). The owner chose window plus request (2026-12-02).
  - Opening all night, or a 10-minute cadence for never-joined links: the same cost.

### 4. Parent presentation

- **`Mode::PlacesFull`** maps to `ParentState.PLACES_FULL`. The platform:
  - stops monitoring;
  - shows the notice screen;
  - posts one notification with the soft stage-1 tone on a normal channel (no Do Not Disturb bypass, owner 2026-12-02), visible on the lock screen and kept until OK;
  - clears it on OK and returns to Home.
- **Cause line:** a parent connected since its start that received a verified `places_full` shows "Two other parent devices are using {name}." in its connection alarm. Level, sound and escalation are unchanged.
- **Copy:** says "are using", because during grace one of the two may be briefly away (owner, 2026-12-02).

### 5. Forgetting a parent link that is not connected

- **Hub input:** `ForgetLink(link)` is valid in every phase except trusted, and is refused for a trusted link.
  - It closes the live attempt, the mailboxes and the project-server room for good, without a stop notice.
  - It emits `LinkForgotten { link }` or `ForgetRefused { link }`.
  - The member gets the tombstone `Phase::Forgotten`. `evaluate`, `sync_links`, `rejoin`, `run_openings` and the status `total` skip it, and ids stay stable.
- **Platform order** (Security round 2 I6, Technical round 2 M1):
  1. Write a marker "forgetting pairing <local id>" synchronously into settings. It is keyed by the pairing's opaque local id, never by slot or hub index.
  2. Send `ForgetLink`.
  3. On `LinkForgotten`:
     - revoke the LAN admission key and close any admitted socket for that pairing (once `add-offline-lan` exists);
     - delete the record, the key, `connected_since_start`, the resume flag and the per-pairing settings;
     - clear the marker.
  - On `ForgetRefused`, clear the marker; the sheet shows the "Connected now …" note.
  - At start, a pending marker is completed before the hub starts, so a crash never brings the forgotten parent back and never touches a later pairing in the same slot.
- **Discarded:** deleting first (a refusal would leave a running hub without its record); a stop notice to the forgotten parent; forgetting a connected parent in place (owner, 2026-12-02).

### 6. Who is listening

- Touch-wake shows only the count ("2 of 2 parent devices connected"), because it is the unauthenticated surface (Security round 2 M1; owner, 2026-12-02).
- After kiosk unlock, the connection list maps hub link ids to local connection names and marks the connected ones.
- Names never appear in a notification, a log line or a `toString`.
- The other-parent line on the parent uses `n >= 2`.

### 7. TURN and LAN

- **TURN** (Security round 2 I4): the baby is a member of up to 5 rooms and gets a credential in each room that forms.
  - The per-address cap is derived as 2 trusted links × 2 sides, plus 1 answering attempt × 2 sides, plus 2 for renewal overlap = 8. That equals the compose default; the code default of 3 rises to 8.
  - Renewals of an existing allocation never count as new.
  - A server test runs 5 rooms of one baby device and asserts that the two trusted links can always renew.
- **LAN:** no listener code here.
  - Task 7 aligns `add-offline-lan`: up to 5 admission keys per baby device, all checked with no early exit; admission only for links whose window is open or that are trusted; the key of a forgotten link fails; the "fifth pairing refused / 4 keys" lines are updated.

### 8. Copy (English master)

| Key | English | Critical |
| --- | --- | --- |
| `native.ui.parent.placesFull` | Not listening: two other parent devices are using {name}. | yes |
| `native.ui.parent.placesFullNotification` | Not listening to {name}: two other parent devices are using it. | yes |
| `native.ui.parent.placesTakenCause` | Two other parent devices are using {name}. | yes |
| `native.ui.baby.status.listeningCount` | {connected} of 2 parent devices connected | yes |
| `native.ui.connections.connectedLocked` | Connected now. You can forget it when it is not connected. | |
| `native.ui.connections.letAnotherJoin` | Let another parent device join | |

`native.ui.connections.babyMonitoringLocked` from `manage-saved-connections` is removed: forgetting a parent that is not connected is allowed while monitoring. The "Let another parent device join" action exists in `multi-parent-pairings`; the key is listed only if that change named it differently.

### Privacy and layers

| Part | Layer |
| --- | --- |
| Places, joining rules, `places_full`, `ForgetLink`, parent mode | Core (`hub.rs`, `link.rs`, protocol v3), bindings |
| TURN cap | Server |
| Forget marker and order, count and names, notice, cause line | Platform, UI |

Effect on the §7 guardrails:

- §7.3: `places_full` reuses the baby proof MAC, bound to the attempt; no new crypto.
- §7.4: the message is validated and authenticated, and a stranger gets nothing.
- §7.6: canary scenarios include `places_full` and forget, with a check that the PSK and parent secret of a forgotten pairing are gone; log reasons are fixed strings.
- **Relay-visible data:** up to 5 rooms per household during the join window and rejoins, and only the trusted-tonight rooms otherwise. Fewer openings than in the first draft.
- No new host, permission or dependency.

## Discarded alternatives

- **A per-night choice or a per-parent switch:** every saved parent device may connect (owner, 2026-12-02).
- **A faster opening cadence (60 s every 90 s, whenever full or always):** searches all night and reveals "both places held"; replaced by window plus request (owner, 2026-12-02).
- **A plain unauthenticated "busy"; a separate HMAC purpose** (§2).
- **Deciding places after the fact** (§1).
- **The quiet notice for a parent connected since its start:** it would silence the parent on duty (owner, 2026-12-02).
- **Do Not Disturb bypass for the notice:** inconsistent with the quiet phase before a first connection (owner, 2026-12-02).
- **Names on touch-wake:** visible to anyone in the room (owner, 2026-12-02).
- **Forgetting a connected parent in place, with or without the device credential; a stop notice to a forgotten parent; deleting before the hub confirms; a slot-keyed marker** (§5).

## Risks / Trade-offs

- [Five devices can hear the nursery; a stale or stolen phone can take a place] → at most 2 connected, joining after the start only on request, the count on touch-wake, names after unlock, forgetting a not-connected parent at any time. Remote revocation stays `DEFERRED`. A backlog IDEA tracks "baby device shows an unfamiliar or long-unused parent taking a place".
- [A parent who did not join at the start must ask a connected parent or the baby device] → the copy of the quiet warning (`quiet-until-first-connection`) points to "Let another parent device join"; the owner accepts that the family agrees who joins at the start.
- [An older parent app ignores `places_full`] → it warns quietly or escalates, never silently.
- [Overlapping changes] → archive after `multi-parent-pairings`, `redesign-calm-ui`, `quiet-until-first-connection` and `manage-saved-connections`.

## Migration Plan

The app is not released. The baby cap rises from 2 to 5 in task 5, after the hub accepts 5 links. The Android tests of earlier slices use a test graph with their own caps (Technical round 2 I1). Old parent builds ignore `places_full`.

## Review history

**Round 1 (2026-12-02, combined first version):** answered in the first version of this design; superseded where round 2 changed the approach.

**Round 2 (2026-12-02):**

- Critical Reviewer: 6.5/10, approved with concerns.
- Security Architect: conditionally approved.
- Technical Architect: not ready for slice 2.

| Finding | Resolution |
| --- | --- |
| Critical C1: late joiner waits 10 min with false alarms | Owner model: join window plus rejoin on request; a never-connected parent warns only quietly (`quiet-until-first-connection`); faster cadence dropped (§3) |
| Critical C2: no cause on mum's alarm | Cause line (§4), owner-confirmed |
| Security C1, Technical C1: "never verified in session" lost on restart | Keyed on the persisted `connected_since_start` (§2) |
| Technical C2: place rule contradicts its scenario | New rule from live trusted and other grace holders (§1) |
| Critical I1: DND and screen-off | Notification kept until OK; no DND bypass, owner-confirmed (§4) |
| Critical I2: proposal contradicts the cadence | Proposal rewritten |
| Critical I3, Technical I4: missing MODIFIED deltas | Join window, Released link and device-setup "Adding a second parent device" modified; "Never give up" exception stated in the ADDED requirement (a MODIFIED block would exceed the length limit) |
| Critical I4, Security M5: old parser | Negative vector (§2) |
| Critical I5, Technical I5: one answer per opening | `end_window` after the answer (§3) |
| Critical I6: grace edge cases | Covered by the place rule and its scenarios |
| Critical I7, Security I4: TURN cap | Derived arithmetic, renewals not counted, 5-room test (§7) |
| Security I1: processing order, first-pin bypass | §2 order; check in `on_parent_pin` too; scenario "New parent paired a minute ago" |
| Security I2: replay | Attempt-bound MAC, fresh certificate per attempt asserted; scenario "Replayed places full" |
| Security I3: cadence reveals full places | Cadence dropped |
| Security I5: stale phone takes a place | Risks and backlog IDEA |
| Security I6, Technical M1: forget marker, LAN and room on forget | Marker by local id, synchronous; revoke LAN key and sockets, close room (§5) |
| Security M1: names on touch-wake | Count only; names after unlock (owner) |
| Technical I1: Android tests before cap 5 | Test graph caps (Migration Plan, task 1) |
| Technical I2: `next_probe_at` not recomputed | No cadence change on full; never-trusted links have no `next_probe_at` (§3) |
| Technical I3: 40 s margin | Moot without the cadence |
| Technical I6: message lost on close | Linger up to 2 s; gate check (§2) |
| Technical I7: refusal signal, `mark_talk_trusted` order | `LinkEvent::RefusedPlacesFull`; the check runs before `mark_talk_trusted` (§1) |
| Technical I8: LAN listener not built | Task 7 aligns `add-offline-lan` only |
| Technical M2: copy false during grace | "are using" (owner) |

**Round 3: pending** (task 0.2).
