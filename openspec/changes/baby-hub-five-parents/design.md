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
  - `on_parent_pin` trusts a first-pin parent without `trust_parent` and answers `PinAck`. The parent trusts itself on a first pin before the baby has decided (`parent_unacked`; `awaits_proof()` is false, so no `proof_due`).
  - `mark_talk_trusted()` runs before any new check could.
  - The hub sees the result only in `evaluate`, from a cached flag.
- **Ids:** hub link ids are indexes into `HubConfig.links`.
- **Parent flags:**
  - `ever_verified` is seeded from the persisted `paired_before`.
  - `verified_in_run` is false after every fresh `Link`, including a resume.
  - `quiet-until-first-connection` adds the persisted `connected_since_start`. This change keys the session rule on it.
- **Wire name:** `busy` is taken by `TalkDenyReason::Busy`.
- **Test fixtures:** `TestPhones` and the sim fixtures support one baby and two parent phones.
- **Key material:** `Link` keeps `psk: Vec<u8>` and the derived seal key without `Drop`/`Zeroize`; `LinkConfig.psk_b64url` is a plain `String`. Only `SecretBytes` wipes on drop.
- **TURN:** `DEFAULT_MAX_LIVE_PER_ADDR = 6` in `guardedsleep-server/src/turn.rs`; the public-server template comments 3.
- **LAN:** the Android listener and the room-less admission are `add-offline-lan` (not built when this design was written). That change caps a PC relay at 4 keys and an Android listener at one pairing. Update 2026-12-09: `add-offline-lan` was archived on 2026-12-08 with 6 listener keys (5 parents plus an invite) and an unregister on forget; task 7.3 adds closing the forgotten handle's sockets.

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
- The rule is one pure function `places(&[SlotView], link, now) -> Decision` over all members, unit-tested with proptest (never more than 2 trusted, a grace claim only while another link is trusted). `other_parent` becomes a set over all members, not a value for `n == 2` (Technical round 3 I7).
- **Where the check runs:**
  - In `trust_parent` and in the first-pin path of `on_parent_pin`, before `mark_talk_trusted()`.
  - When full, it takes `refuse_places_full`: send the outcome, `end_window` for this link, no `on_trusted`, no `BabyProof`, no `PinAck`.
  - The member enters `Phase::Refusing { until }` for the linger of §2. A probe, a rejoin or `run_openings` never reopens a refusing link. Then it becomes `Released` with `ReleaseReason::PlacesFull` (Technical round 3 I2).
  - The link reports `LinkEvent::RefusedPlacesFull`.
- **First pairing while full** (Technical round 3 C1, Security round 3 I1; owner 2026-12-03: keep the pairing):
  - The baby persists the pin (`ParentPinned`), so the invite is used and the pairing is saved, then refuses with `places_full` instead of `PinAck`.
  - The parent no longer trusts itself on a first pin: it holds `trust_parent`, the `connected` state and `connected_since_start` until `PinAck`. A verified `places_full` while `parent_unacked` counts as the acknowledgement of the pin (`pin_unacked = false`, so the raw secret is never sent again) and ends the session as in §2.
  - Accepted risk: a first pin proves only knowledge of the invite. Whoever photographed the code and pins first learns that both places are held; that same person could already pair.
- **Option: decide after the fact and release the third.** Pros: no change to `Link`. Cons: a third link is trusted for a moment and may get audio or talk rights. Discarded.

### 2. The `places_full` message

- **Wire:** protocol v3 gets an additive `places_full { mac }`, validated like every message and optional when parsing.
- **The MAC:**
  - `mac` is the `baby_proof_mac` for **this attempt**, the same bytes `BabyProof` would carry.
  - `mac` is an HMAC-SHA256 pin tag with its own purpose: `PinPurpose::PlacesFull`, HKDF info `gs-places-full/1` and message prefix `gs-places-full/1|` in `pairing/pin.rs`, over the attempt's DTLS fingerprints (Security round 3 I2).
  - It is keyed from the parent secret, so a holder of the PSK alone cannot produce it, and neither can a relay. Replay is stopped by the fingerprint binding: a tag for an earlier attempt does not match the current fingerprints. Adapter tests on Android and web assert a fresh DTLS certificate per attempt, because the platform generates it.
  - AGENTS.md §7.3 already allows HMAC for pin tags; task 8 names the new purpose there.
- **Option: reuse the `baby_proof_mac` bytes.** Pros: no new info string. Cons: two statements ("I am the baby", "refused") with identical bytes, told apart only by the unauthenticated type tag. Discarded in round 3.
- **Parent processing order** (Security round 2 I1):
  1. Accept `places_full` only while the baby proof is due on the current attempt, or while a first pin is unacknowledged (`parent_unacked`). `on_peer_message` delivers it in both states; any other state drops it, and an unknown type never resets the proof timer.
  2. Verify the MAC.
  3. A bad MAC goes to the existing `refuse_baby` path (a mismatch, as for a bad `BabyProof`).
  4. With a good MAC, check `connected_once` (`connected_since_start || verified_in_run`):
     - if false, emit `LinkEvent::PlacesFull` and `LinkAction::ClearResume`, and enter `Mode::PlacesFull` (stopped, no escalation, no retry);
     - if true, keep the state, record the cause for the cause line, and escalate as usual.
- **Delivery** (Technical round 2 I6): after sending, the baby keeps the attempt open in `Phase::Refusing` until the parent closes it, or at most 2 s (`REFUSE_LINGER_MS`, below `RELEASE_DEFER_MS`), so a real DataChannel delivers the message. An emulator-gate check covers it (task 9.2).
- **Old parents:** a negative vector proves that an unknown message type before the proof is ignored without closing the link. An old parent then times out and warns quietly (`quiet-until-first-connection`) or escalates if it was connected since its start: noisy at worst, never silent.
- **Option: a plain unauthenticated "busy".** Discarded: any PSK holder could silence a parent.

### 3. Joining: window, rejoin, released links

- **Join window:** unchanged timing (2 minutes after the start and after the first trusted link, whichever is later).
- **When the window closes:**
  - Never-trusted links are released and **stay closed**: no `next_probe_at`.
  - Links trusted in this session and released after grace keep `RELEASED_PROBE_OPEN_MS` every `RELEASED_PROBE_EVERY_MS` (owner, 2026-12-02).
  - The hub keeps a per-link `trusted_in_session` bit for this.
- **Total outage** (owner 2026-12-03): while no link is trusted, only released links with `trusted_in_session` reopen at once. Never-trusted links stay closed, so a parent who never joined cannot take a place during a baby Wi-Fi blip. A new join window opens only for the first trusted link of a session.
- **Baby restart** (Critical round 3 I1, round 4 I1):
  - `trusted_in_session` is a separate non-secret bit per pairing, stored next to the resume flags of `multi-parent-pairings` but not the same bit: the resume flag means "trusted now or in grace" and `release()` clears it. `trusted_in_session` is cleared only by a user start, a user stop or a forget.
  - It is seeded into `HubConfig` on resume. In `start()` with a seeded resume, a link with the resume flag starts as today; a link with only `trusted_in_session` starts `Released` with its probe due at once; a never-trusted link starts `Released` with no `next_probe_at` and no join window. The base puts every non-resumed link into `Joining`, which would let grandma in during a total outage.
  - `reopen_released_when_alone` (base: unreleases every released link) is limited to the `trusted_in_session` subset.
  - A released probe never consumes a place and never resets `REJOIN_OPEN_MS`.
- **Rejoin:** the existing `reopen_join` (from a trusted parent link or the unlocked baby UI) opens every released link for 2 minutes, never-trusted ones included. `places_full` can be answered in that window.
  - **Limits** (Security round 3 I6): a request while a rejoin window is open is ignored (`REJOIN_MIN_INTERVAL_MS` is replaced by "no overlap"); parent requests are accepted at most `MAX_PARENT_REJOINS = 6` times per session; the unlocked baby UI is not limited. An ignored request shows nothing on the parent (owner kept the counter, 2026-12-03 round 4).
- **Answer limit:** after a `places_full`, that link's window ends (`end_window`), so a retrying parent costs one handshake per window, not one per backoff step (Technical round 2 I5, Security M2).
- **Discarded:**
  - The faster cadence while full (60 s every 90 s, first draft of this change): it searches all night for parents who may never come and shows the relay when both places are held (Security round 2 I3). The owner chose window plus request (2026-12-02).
  - Opening all night, or a 10-minute cadence for never-joined links: the same cost.

### 4. Parent presentation

- **`Mode::PlacesFull`** maps to `ParentState.PLACES_FULL`. The platform:
  - stops monitoring;
  - shows the notice screen;
  - clears the resume state, so a process restart never resumes this run (Critical round 3 I4);
  - posts one notification with the soft stage-1 tone on a normal channel (no Do Not Disturb bypass, owner 2026-12-02), kept until OK, with one text that never names the connection (owner 2026-12-03, Security round 3 I5; one string instead of a private and a public version, owner round 4);
  - ends the reminder timer and the "Not monitoring" notification of `quiet-until-first-connection` (round 4 M6);
  - stores the pin: a verified `places_full` while `parent_unacked` runs the same path as `on_pin_ack` (`pin_unacked = false`, `LinkEvent::ParentPinned { secret }`, which the platform persists), so a restart never resends the raw pin secret (round 4 M7);
  - clears it on OK and returns to Home.
- **Cause line:** a parent connected since its start that received a verified `places_full` shows "Two other parent devices are using the baby device." in its connection alarm. The alarm shows over the lock screen (`parent-alerts`), so the line carries no name (round 4 I2). Level, sound and escalation are unchanged.
- **Join hint after a loss** (round 4 I3): the troubleshooter of a connection alarm also lists `askToJoin`, because a parent connected since its start can miss the window after a manual baby restart while the other place is taken.
- **Copy:** says "are using", because during grace one of the two may be briefly away (owner, 2026-12-02).

### 5. Forgetting a parent link that is not connected

- **Hub input:** `ForgetLink(link)` is valid in every phase except trusted, and is refused for a trusted link.
  - It closes the live attempt, the mailboxes and the project-server room for good, without a stop notice.
  - It emits `LinkForgotten { link }` or `ForgetRefused { link }`.
  - The member gets the tombstone `Phase::Forgotten`. `evaluate`, `sync_links`, `rejoin`, `run_openings` and the status `total` skip it, and ids stay stable.
- **Key material** (Security round 3 I3): the member's `link` becomes `Option<Link>`; on forget the hub takes and drops it. `Link` gets a `Drop` that zeroizes `psk` and the seal key, and `psk_b64url` becomes `Zeroizing<String>`. `drive_all` and `shared_input` skip a forgotten member too. A unit test asserts that a forgotten member holds no `Link`.
- **LAN admission** (Security round 3 I4, owner round 4): here the forget only drops the link's admission key with its key material. The authoritative `AdmissionKeys` set and socket revocation move to `add-offline-lan`, which builds the listener.
- **Pairing id** (Technical round 3 I4): every sealed pairing record gets a random 16-byte `pairing_id` at pairing time; a record without one gets it at the first start (the app is not released). The slot index can be reused by `RolePairings.freeId`, so it is never a key.
- **Platform order** (Security round 2 I6, Technical round 2 M1, Critical round 3 I7):
  1. Send `ForgetLink`. On `ForgetRefused` the sheet shows the "Connected now …" note and nothing is written.
  2. On `LinkForgotten`, write the marker "forgetting <pairing_id>" synchronously, before any other action of that call.
  3. Delete the record, the key, `connected_since_start`, `trusted_in_session`, the resume flag and the per-pairing settings; clear the marker.
  - At start, a pending marker is completed before the hub starts, only for the record with that `pairing_id`. A crash before the marker leaves the pairing saved, which the user sees and can forget again; a refused forget never leaves a marker.
- **Discarded:** deleting first (a refusal would leave a running hub without its record); a stop notice to the forgotten parent; forgetting a connected parent in place (owner, 2026-12-02).

### 6. Who is listening

- Touch-wake shows only the count ("2 of 2 parent devices connected"), because it is the unauthenticated surface (Security round 2 M1; owner, 2026-12-02).
- After kiosk unlock, the connection list maps hub link ids to local connection names and marks the connected ones.
- Names never appear on the lock screen, in a notification, in the connection alarm's cause line, in a log line or in a `toString`; the notice screen after unlock and Home show it.
- The other-parent line on the parent uses `n >= 2`.

### 7. TURN and LAN

- **TURN** (Security round 2 I4): the baby is a member of up to 5 rooms and gets a credential in each room that forms.
  - Worst case behind one address (Technical round 3 I5): every device of the household on one NAT. 2 trusted rooms × 2 sides × 2 credentials during overlap = 8, plus 1 answering room × 2 sides = 2, plus a reconnect burst of the trusted rooms (2 × 2) = 4, so 14. The cap is set to 16: the code default rises from 6 to 16, the public-server template follows.
  - A server test covers two households behind one CGNAT address (Security round 3 minor).
  - Renewals of an existing allocation never count as new.
  - A server test runs 5 rooms of one baby device and asserts that the two trusted links can always renew.
- **LAN:** no listener code here.
  - Task 7 aligns `add-offline-lan`: up to 5 admission keys per baby device, all checked with no early exit; admission only for links whose window is open or that are trusted; the key of a forgotten link fails; the "fifth pairing refused / 4 keys" lines are updated.

### 8. Copy (English master)

| Key                                       | English                                                                                                                | Critical |
| ----------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- | -------- |
| `native.ui.parent.placesFull`             | Not listening: two other parent devices are using {name}.                                                              | yes      |
| `native.ui.parent.placesFullNotification` | Not listening: two other parent devices are using the baby device.                                                     | yes      |
| `native.ui.troubleshoot.askToJoin`        | If the baby device is on and other parent devices are connected, ask one of them, or the baby device, to let you join. | yes      |
| `native.ui.parent.placesTakenCause`       | Two other parent devices are using the baby device.                                                                    | yes      |
| `native.ui.connections.connectedLocked`   | Connected now. You can forget it when it is not connected.                                                             |          |
| `native.ui.connections.letAnotherJoin`    | Let another parent device join                                                                                         |          |

`native.ui.connections.babyMonitoringLocked` from `manage-saved-connections` is removed: forgetting a parent that is not connected is allowed while monitoring. The "Let another parent device join" action exists in `multi-parent-pairings`; the key is listed only if that change named it differently.

The count reuses the existing row "Parent devices" with `native.ui.kiosk.parentDevicesValue` ("{connected} of {total} connected", total 2), which reads the same as "1 of 2 parent devices connected"; no new key (planner, 2026-12-09).

### Privacy and layers

| Part                                                            | Layer                                             |
| --------------------------------------------------------------- | ------------------------------------------------- |
| Places, joining rules, `places_full`, `ForgetLink`, parent mode | Core (`hub.rs`, `link.rs`, protocol v3), bindings |
| TURN cap                                                        | Server                                            |
| Forget marker and order, count and names, notice, cause line    | Platform, UI                                      |

Effect on the §7 guardrails:

- §7.3: `places_full` is a pin tag with its own HKDF info string, bound to the attempt; no new primitive.
- §7.4: the message is validated and authenticated, and a stranger gets nothing.
- §7.6: canary scenarios include `places_full` (accepted and refused) and forget; log reasons are fixed strings. That key material is gone is proven by the unit test of §5, not by the canary.
- **Relay-visible data:** up to 5 rooms per household during the join window and at most 6 parent rejoins, and only the trusted-tonight rooms otherwise, also in a total outage.
- No new host, permission or dependency.

## Discarded alternatives

- **A per-night choice or a per-parent switch:** every saved parent device may connect (owner, 2026-12-02).
- **A faster opening cadence (60 s every 90 s, whenever full or always):** searches all night and reveals "both places held"; replaced by window plus request (owner, 2026-12-02).
- **A plain unauthenticated "busy"; reusing the baby proof MAC** (§2).
- **No "places full" at a first pairing, letting the code expire:** the user would have to pair again once a place is free (owner, 2026-12-03).
- **Reopening never-joined links in a total outage:** a parent who never joined could take mum's or dad's place (owner, 2026-12-03).
- **The connection name on the lock screen:** it may be the child's name (owner, 2026-12-03).
- **Writing the forget marker before the hub accepts:** a crash could complete a forget the hub refused (Critical round 3 I7).
- **Showing every rejoin request on the baby device:** more UI for a rare abuse case; the limit is enough (Security round 3 I6).
- **Deciding places after the fact** (§1).
- **The quiet notice for a parent connected since its start:** it would silence the parent on duty (owner, 2026-12-02).
- **Do Not Disturb bypass for the notice:** inconsistent with the quiet phase before a first connection (owner, 2026-12-02).
- **Names on touch-wake:** visible to anyone in the room (owner, 2026-12-02).
- **Forgetting a connected parent in place, with or without the device credential; a stop notice to a forgotten parent; deleting before the hub confirms; a slot-keyed marker** (§5).

## Risks / Trade-offs

- [Five devices can hear the nursery; a stale or stolen phone can take a place] → at most 2 connected, joining after the start only on request, the count on touch-wake, names after unlock, forgetting a not-connected parent at any time. Remote revocation stays `DEFERRED`. A backlog IDEA tracks "baby device shows an unfamiliar or long-unused parent taking a place".
- [A parent who did not join at the start must ask a connected parent or the baby device] → the troubleshooter before the first connection and of a connection alarm says so (connection-status "Join hint before the first connection"); the owner accepts that the family agrees who joins at the start.
- [Dad's grace ends and a parent who never joined takes his place in a rejoin window before dad's next probe (up to 10 minutes)] → first come, first served; dad escalates with the cause line and can ask for a rejoin once a place is free (round 4 M9).
- [A parent who never joined stays out during a total outage, even if mum and dad do not come back] → it can still join through a rejoin from the unlocked baby device; owner decision 2026-12-03.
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

| Finding                                                                | Resolution                                                                                                                                                                                       |
| ---------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Critical C1: late joiner waits 10 min with false alarms                | Owner model: join window plus rejoin on request; a never-connected parent warns only quietly (`quiet-until-first-connection`); faster cadence dropped (§3)                                       |
| Critical C2: no cause on mum's alarm                                   | Cause line (§4), owner-confirmed                                                                                                                                                                 |
| Security C1, Technical C1: "never verified in session" lost on restart | Keyed on the persisted `connected_since_start` (§2)                                                                                                                                              |
| Technical C2: place rule contradicts its scenario                      | New rule from live trusted and other grace holders (§1)                                                                                                                                          |
| Critical I1: DND and screen-off                                        | Notification kept until OK; no DND bypass, owner-confirmed (§4)                                                                                                                                  |
| Critical I2: proposal contradicts the cadence                          | Proposal rewritten                                                                                                                                                                               |
| Critical I3, Technical I4: missing MODIFIED deltas                     | Join window, Released link and device-setup "Adding a second parent device" modified; "Never give up" exception stated in the ADDED requirement (a MODIFIED block would exceed the length limit) |
| Critical I4, Security M5: old parser                                   | Negative vector (§2)                                                                                                                                                                             |
| Critical I5, Technical I5: one answer per opening                      | `end_window` after the answer (§3)                                                                                                                                                               |
| Critical I6: grace edge cases                                          | Covered by the place rule and its scenarios                                                                                                                                                      |
| Critical I7, Security I4: TURN cap                                     | Derived arithmetic, renewals not counted, 5-room test (§7)                                                                                                                                       |
| Security I1: processing order, first-pin bypass                        | §2 order; check in `on_parent_pin` too; scenario "New parent paired a minute ago"                                                                                                                |
| Security I2: replay                                                    | Attempt-bound MAC, fresh certificate per attempt asserted; scenario "Replayed places full"                                                                                                       |
| Security I3: cadence reveals full places                               | Cadence dropped                                                                                                                                                                                  |
| Security I5: stale phone takes a place                                 | Risks and backlog IDEA                                                                                                                                                                           |
| Security I6, Technical M1: forget marker, LAN and room on forget       | Marker by local id, synchronous; revoke LAN key and sockets, close room (§5)                                                                                                                     |
| Security M1: names on touch-wake                                       | Count only; names after unlock (owner)                                                                                                                                                           |
| Technical I1: Android tests before cap 5                               | Test graph caps (Migration Plan, task 1)                                                                                                                                                         |
| Technical I2: `next_probe_at` not recomputed                           | No cadence change on full; never-trusted links have no `next_probe_at` (§3)                                                                                                                      |
| Technical I3: 40 s margin                                              | Moot without the cadence                                                                                                                                                                         |
| Technical I6: message lost on close                                    | Linger up to 2 s; gate check (§2)                                                                                                                                                                |
| Technical I7: refusal signal, `mark_talk_trusted` order                | `LinkEvent::RefusedPlacesFull`; the check runs before `mark_talk_trusted` (§1)                                                                                                                   |
| Technical I8: LAN listener not built                                   | Task 7 aligns `add-offline-lan` only                                                                                                                                                             |
| Technical M2: copy false during grace                                  | "are using" (owner)                                                                                                                                                                              |

**Round 4 (2026-12-03):** Critical Reviewer 8/10, approve with changes, no CRITICAL. Owner decisions the same day: a failing write of `connected_since_start` is an accepted risk (`quiet-until-first-connection`); `AdmissionKeys` moves to `add-offline-lan`; the rejoin counter stays; one name-free "places full" notification.

| Finding                                                | Resolution                                                                                                                   |
| ------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------- |
| I1: resume path opens never-joined links               | Separate `trusted_in_session` bit; `start()` with a seeded resume; `reopen_released_when_alone` limited (§3); tasks 3.1, 3.2 |
| I2: name in the cause line over the lock screen        | Cause line without name (§4, §8)                                                                                             |
| I3: mum locked out after a manual baby restart         | Join hint also in the alarm's troubleshooter; scenario "Mum missed the window after a baby restart"                          |
| I4: write failure then kill                            | Accepted risk in `quiet-until-first-connection` (owner)                                                                      |
| M5: "resumed run" inexact                              | Reworded                                                                                                                     |
| M6: reminders after places full                        | Notice ends them (§4, spec)                                                                                                  |
| M7: pin ack not persisted                              | Same path as `on_pin_ack`, `ParentPinned` (§4); task 4.1                                                                     |
| M8: silent ignored rejoin                              | Spec says the parent shows nothing                                                                                           |
| M9: dad's place after grace                            | Risks                                                                                                                        |
| M10: `pairing_id` for old records                      | Assigned at first start (§5)                                                                                                 |
| KISS: `AdmissionKeys`, counter, two notification texts | Moved to `add-offline-lan`; counter kept; one text (owner)                                                                   |

**Round 3 (2026-12-03):**

- Critical Reviewer: needs another round (no CRITICAL).
- Security Architect: approved with changes (no CRITICAL).
- Technical Architect: not ready for slice 2 (one CRITICAL).

| Finding                                                                                                                                                       | Resolution                                                                                                                                                                                                 |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Technical C1, Security I1: first pairing while full                                                                                                           | Baby keeps the pin, sends `places_full` instead of `PinAck`; parent trusts only on `PinAck`, accepts `places_full` while `parent_unacked` as the acknowledgement (§1, §2); owner chose to keep the pairing |
| Critical I1: baby restart loses `trusted_in_session`                                                                                                          | Persisted with the resume flags; scenario "Baby app killed at 03:00" (§3)                                                                                                                                  |
| Critical I2: total outage contradicts "stay closed"                                                                                                           | Only trusted-tonight links reopen (owner); Join window text fixed; scenarios "Baby device Wi-Fi blip", "Last parent drops" (§3)                                                                            |
| Critical I3, M12: wrong help after a missed window                                                                                                            | ADDED "Join hint before the first connection", critical key                                                                                                                                                |
| Critical I4: places full and process restart                                                                                                                  | `ClearResume`; scenario "Grandma's app killed on the notice" (§2, §4)                                                                                                                                      |
| Critical I5: "Grace keeps dad's place" ambiguous                                                                                                              | Reworded: grandma starts again in another rejoin window                                                                                                                                                    |
| Critical I6: count during grace                                                                                                                               | Count of connected only; scenario "Dad in grace"                                                                                                                                                           |
| Critical I7, Technical I4: forget marker                                                                                                                      | Marker after `LinkForgotten`, keyed by a random `pairing_id` (§5)                                                                                                                                          |
| Security I2: MAC without domain separation                                                                                                                    | `PinPurpose::PlacesFull`, `gs-places-full/1` (§2)                                                                                                                                                          |
| Security I3: key material after forget                                                                                                                        | `Option<Link>`, zeroizing `Drop`, skipped in `drive_all`/`shared_input` (§5)                                                                                                                               |
| Security I4: LAN revocation depends on the platform                                                                                                           | Authoritative `AdmissionKeys` set (§5); task 7.3                                                                                                                                                           |
| Security I5: name on the lock screen                                                                                                                          | Public version without name (owner) (§4, §8)                                                                                                                                                               |
| Security I6: rejoin all night                                                                                                                                 | No overlap, at most 6 parent rejoins per session; ADDED "Rejoin limits" (§3)                                                                                                                               |
| Security I7: unbounded quiet phase                                                                                                                            | Owner keeps it quiet; accepted risk in `quiet-until-first-connection`                                                                                                                                      |
| Technical I2: linger vs release                                                                                                                               | `Phase::Refusing { until }`, `REFUSE_LINGER_MS` (§1, §2)                                                                                                                                                   |
| Technical I3, I6, I8, I10                                                                                                                                     | Answered in `quiet-until-first-connection` (write path, resume seeding, web, reminder timer)                                                                                                               |
| Technical I5: TURN arithmetic                                                                                                                                 | Worst case written out, cap 16, CGNAT test (§7)                                                                                                                                                            |
| Technical I7: grace inputs for 5 slots                                                                                                                        | Pure `places` function with proptest; `other_parent` as a set (§1)                                                                                                                                         |
| Technical I9: slicing and missing tasks                                                                                                                       | Sim fixture for N parents, vectors, adapter tests and gate checks added to tasks                                                                                                                           |
| Technical M14: requirement over 500 characters                                                                                                                | Not reproduced; `openspec validate --strict` checks the limit and passes                                                                                                                                   |
| Minor items (canary for `places_full`, unknown type and proof timer, refused pin persisted, `ReleaseReason::PlacesFull` vector, probe never consumes a place) | Folded into §2, §3 and tasks 2, 4                                                                                                                                                                          |
