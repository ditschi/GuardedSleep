# Proposal

## Why

The owner wants one baby device, for example an old phone, paired with the devices of mum, dad, grandma and grandpa. Depending on where the child sleeps and who looks after it, whoever is on duty connects (owner, 2026-12-02). The baby device keeps up to **5 saved parent devices** (owner, 2026-11-29). Any of them may connect, but at most **2 at the same time**.

`multi-parent-pairings` (built on `feat/multi-parent-pairings`, alpha scope) runs one core `Link` per saved parent pairing, for at most 2 saved pairings. With 5 saved, three things are missing:

- a rule for who gets the 2 places;
- a clear answer for a further parent device;
- an answer to when a parent device that did not join at the start may still join.

The owner decided on 2026-12-02:

- **Joining at the start, otherwise on request.** When the baby device starts, every saved parent device may join for a while (the join window of `multi-parent-pairings`). After that, a parent device that has not joined gets in only when a connected parent device or the unlocked baby device asks for it ("Let another parent device join", the rejoin of `multi-parent-pairings`). The baby device does not keep searching for parent devices that never joined.
- **A clear answer when both places are taken.** When mum and dad are connected and grandma joins in such a window, grandma's device says that two other parent devices are using the baby device. It plays one sound, raises no alarm and does not retry.
- **Loud alarms only after a first connection** (`quiet-until-first-connection`, which this change builds on). A parent device that never got in warns only quietly. A parent device that was connected since its start escalates as usual, also after a restart.

This changes the **security model** (five devices can hear the nursery, and a new protocol message tells a parent device it is not listening). It also changes prior decisions of `multi-parent-pairings` (at most 2 saved, released links reopening by themselves). The Critical Reviewer and the Security Architect therefore apply (AGENTS.md §6).

The owner split this work from `manage-saved-connections` on 2026-12-02. That change delivers the management UI and keeps the baby device at 2 saved parent devices until this change lands.

## What Changes

- **Baby role cap 5:** the baby device keeps up to 5 saved parent devices; the hub runs one link per saved pairing, up to 5.
- **Two places:**
  - At most 2 parent links are trusted at the same time.
  - A link that dropped keeps its place for 5 minutes (grace), but only while the other place is trusted.
  - When nobody is trusted, no place is held, and the first parent device that proves its pairing gets in.
  - The place check applies to every trust decision, including the first one after pairing.
- **Joining:**
  - All saved parent devices may join in the join window at the start.
  - After the window, links that were never trusted stay closed until a rejoin opens them for 2 minutes. The rejoin comes from a connected parent device or from the unlocked baby device.
  - Links that were trusted in this session and dropped still reopen by themselves (60 s every 10 minutes, at once while nobody is trusted, also after a baby restart), so the parent on duty comes back without help (owner, 2026-12-02 and 2026-12-03).
  - Rejoins are limited: none while a window is open, at most 6 per session from parent devices.
- **"Places full" outcome:**
  - When both places are held, the baby answers a further parent device that proved its pairing with a "places full" message, then closes that link's window.
  - The message is bound to the attempt and authenticated with a MAC under the parent's pinned secret. The parent accepts it only after checking that MAC, so a holder of an old or sold pairing cannot silence a real parent.
  - A parent device paired a moment ago while both places are taken keeps its pairing on both sides and connects later without a new code (owner, 2026-12-03).
  - It gets a new name, because `busy` already means something in talk-back.
- **What the further parent device shows:**
  - "Not listening: two other parent devices are using {name}." with OK.
  - One notification sound, and a notification that stays until OK.
  - No alarm, no retry.
  - It stops monitoring and clears its resume state, so it does not retry after a restart.
  - The lock-screen notification does not name the connection (owner, 2026-12-03).
- **No quiet stop for a parent device that was connected since its start:**
  - Such a device ignores the message and escalates as a lost connection, as today. This holds after a restart too, using the persisted flag of `quiet-until-first-connection`.
  - Its alarm names the cause ("Two other parent devices are using {name}").
- **Who is listening:**
  - Touch-wake on the baby device shows the count ("2 of 2 parent devices connected").
  - After kiosk unlock, the baby device names the connected parent devices (owner, 2026-12-02).
- **Forget while monitoring:** after kiosk unlock, a parent device that is not connected can be forgotten while the baby device monitors. Its link is closed for good, together with its LAN admission key, its admitted sockets and its project-server room.
- **TURN:** the project server's per-address allocation cap is derived with real arithmetic for up to 5 rooms of one baby device (worst case 14, cap 16), and renewals never count as new allocations.
- **LAN:** `add-offline-lan` is aligned to admit any of 5 saved parent devices per baby device. The listener is built there, not here.
- **Copy:** the notice and the cause line are critical keys in all locales.

**Out of scope:**

- The management UI (`manage-saved-connections`).
- Quiet escalation before a first connection (`quiet-until-first-connection`).
- More than 2 connected parent devices.
- A per-night choice of which saved parent devices may connect.
- A notice to a forgotten parent device (backlog IDEA).
- Building the LAN listener (`add-offline-lan`).

**Tier:** T0 (alpha).

**Persona impact** (docs/concept/personas.md):

- B (daily home) gains the most: one baby device serves the whole family and the babysitter without re-pairing.
- A (travel) can take the baby device to the grandparents, who connect with their own device.
- C (old devices) can turn an old phone into the shared baby device.
- Trade-off: five trusted devices can hear the nursery. The mitigations are: at most 2 connected, joining after the start only on request, the count on touch-wake and names after unlock, and forgetting on the baby device.

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `pairing`: the baby unit's cap of saved pairings becomes 5.
- `link-supervision`:
  - the baby hub with up to 5 links and 2 places;
  - the join window and released links (never-trusted links stay closed until a rejoin);
  - the "places full" outcome, its authentication and the session rule;
  - forgetting a parent link that is not connected.
- `connection-status`:
  - the count on touch-wake, and the names after unlock;
  - the other-parent line with up to 5 saved;
  - the "places full" notice and the cause line on the parent.
- `device-setup`: "Add parent device" up to 5; forgetting a not-connected parent while monitoring.

Archive order: after `multi-parent-pairings`, `redesign-calm-ui`, `quiet-until-first-connection` and `manage-saved-connections`, whose newest requirement texts the MODIFIED blocks build on.

## Impact

- **Core (Rust):**
  - The hub constants split into 5 saved and 2 places.
  - The places are computed from the live trusted set before every link step and passed through the shared baby state.
  - A refusal path that runs before `mark_talk_trusted`, in `trust_parent` and `on_parent_pin`.
  - A `places_full` message in protocol v3: additive, with a MAC under the pinned parent secret for this attempt (new pin purpose `gs-places-full/1`).
  - A parent link event and a `PlacesFull` mode.
  - Never-trusted released links no longer reopen by themselves; rejoin limits; `trusted_in_session` persisted across a baby restart.
  - Link key material zeroized on forget.
  - `ForgetLink` with a tombstone.
  - `other_parent` for more than 2 links.
  - Vectors, traces, sim scenarios, `ffi`/`wasm` and API snapshots.
- **Server:** the TURN cap arithmetic (default 6 → 16) and a test with 5 rooms behind one address.
- **Platform (Android):**
  - `RoleCaps(baby = 5)`.
  - Mapping of the new event to the notice and the notification.
  - The cause line.
  - A forget marker keyed by the pairing's local id, written synchronously.
  - The count and the names.
- **Test fixtures:** `TestPhones` with N parent phones; the test graph uses the cap of the slice under test.
- **Web:** the parent notice (Vitest, Playwright by id); contract mirror.
- **Copy:** `locales/*.json`, `locales/critical.json`.
- **Other changes:**
  - `multi-parent-pairings`: superseded cap and released-link texts.
  - `add-offline-lan`: key cap, multi-key admission, revocation on forget.
- **Dependencies:** none added. **Permissions:** none added.
