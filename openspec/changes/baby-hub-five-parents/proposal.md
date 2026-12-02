# Proposal

## Why

The owner wants one baby device, for example an old phone, paired with the devices of mum, dad, grandma and grandpa. Depending on where the child sleeps and who looks after it, whoever is on duty connects while the baby device monitors (owner, 2026-12-02). The baby device therefore accepts connections from **every saved parent device**, at most **2 at the same time**, and keeps up to **5 saved parent devices** (owner, 2026-11-29).

`multi-parent-pairings` (built on `feat/multi-parent-pairings`, alpha scope) runs one core `Link` per saved parent pairing, but for at most 2 saved pairings. With 5 saved, three things are missing:

- A rule for who gets the 2 places.
- A clear answer for a further parent device. When mum and dad are connected and grandma starts, the owner wants grandma's device to say "two other parent devices are connected" within seconds, once with a sound and without an alarm (owner, 2026-12-02).
- A way for that answer to arrive in time. Today the hub releases links that never connected and opens them only 60 s every 10 min, so grandma's device would escalate before it could hear anything.

This changes the **security model**: five devices can then hear the nursery, and the baby device answers a further parent device with a new message. It also changes prior decisions of `multi-parent-pairings` (at most 2 saved, the released-link cadence). The Critical Reviewer and the Security Architect therefore apply (AGENTS.md §6).

The owner split this work from `manage-saved-connections` on 2026-12-02. That change delivers the management UI and keeps the baby device at 2 saved parent devices until this change lands.

## What Changes

- **Baby role cap 5:** the baby device keeps up to 5 saved parent devices; the hub runs one link per saved pairing, up to 5.
- **Two places:**
  - At most 2 parent links are trusted at the same time.
  - A place is held by a trusted link, and by a dropped link during its grace period (5 minutes, from `multi-parent-pairings`) while the other place is trusted.
  - When no link is trusted, the first parent device whose pairing proof verifies gets a place.
- **"Places full" outcome:**
  - When both places are held, the baby answers a further parent device after the pairing proof with a "places full" message and releases that link.
  - The message is authenticated like the baby's own proof, so a holder of an old or sold pairing cannot use it to silence a real parent.
  - It gets a new name, because `busy` already means something in talk-back.
- **What the further parent device shows:**
  - A parent device that has not been connected in this session stops monitoring.
  - It shows "Not listening: two other parent devices are connected to {name}." with OK.
  - It plays one notification sound, and the notification stays until OK.
  - It raises no alarm, does not escalate and never retries by itself.
- **No quiet stop for a parent device that was already connected tonight:** if it loses its place, it escalates as a lost connection, as today.
- **Reachable while full:** while both places are held, the links of the other saved parent devices open every 2 minutes for 60 seconds instead of every 10 minutes, so a further parent device gets its answer within about 2 minutes, before its first alarm stage.
- **Who is listening:** after kiosk unlock and on touch-wake, the baby device names the connected parent devices by their local connection names.
- **LAN and TURN:**
  - The baby device's LAN listener admits any of its up to 5 saved parent devices, checking every key without an early exit.
  - The local PC relay's key cap in `add-offline-lan` is aligned.
  - The project server's TURN allocation cap is derived from 2 trusted links plus 1 answering attempt.
- **Copy:** the "places full" notice is a critical key in all locales.

**Out of scope:**

- The management UI (sheet, cap sheet, forget, last used): `manage-saved-connections`.
- More than 2 parent devices connected at the same time.
- Choosing per night which saved parent devices may connect: every saved parent device may connect (owner, 2026-12-02).
- A notice to a parent device that was forgotten on the baby device (backlog IDEA).

**Tier:** T0 (alpha). `multi-parent-pairings` is alpha scope (owner, 2026-11-29).

**Persona impact** (docs/concept/personas.md):

- **B, daily home:** gains the most. One baby device serves the whole family and the babysitter without re-pairing.
- **A, event and travel:** the baby device moves with the child to the grandparents, who connect with their own device.
- **C, old devices:** an old phone becomes the shared baby device.
- **Trade-off:**
  - Five trusted devices can hear the nursery. Mitigations: the cap of 2 connected, the names of who listens on the baby device, and forgetting on the baby device (`manage-saved-connections`).
  - The faster opening cadence while full costs some battery and relay traffic, measured in the emulator gate.

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `pairing`: the baby unit's cap of saved pairings becomes 5.
- `link-supervision`: the baby hub with up to 5 links and 2 places; the "places full" outcome and its authentication; a further parent that was not connected in the session versus one that was; the released-link cadence while full; the exception in "Never give up while monitoring".
- `connection-status`: the baby device names who is listening; the touch-wake status and the other-parent line with up to 5 saved parent devices; the "places full" notice on the parent.
- `device-setup`: "Add parent device" up to 5.

Archive order: after `multi-parent-pairings`, `redesign-calm-ui` and `manage-saved-connections`, whose newest requirement texts the MODIFIED blocks build on.

## Impact

- **Core (Rust):**
  - The hub constants split into 5 saved links and 2 places.
  - The places are computed by the hub before every link step and passed in through the shared baby state.
  - A "places full" message in protocol v3 (additive, carrying the baby proof MAC; no new HMAC purpose).
  - A parent link event and an idle mode for it.
  - The released-link cadence while full.
  - The `other_parent` status for more than 2 links.
  - Vectors, traces, sim scenarios, `ffi`/`wasm` and API snapshots.
- **Relay and server:** a constant-time multi-key LAN admission (with `add-offline-lan`); the TURN per-address cap derived and documented.
- **Platform (Android):** `RoleCaps(baby = 5)`; mapping of the new parent event to the notice and notification; the "who is listening" lines.
- **Test fixtures:** `TestPhones` with N parent phones and a baby with N seeded pairings.
- **Web:** the parent notice (Vitest, Playwright by id); contract mirror.
- **Copy:** `locales/*.json`, `locales/critical.json`.
- **Other changes:** `multi-parent-pairings` (superseded cap and cadence texts), `add-offline-lan` (key cap and multi-key admission).
- **Dependencies:** none added. **Permissions:** none added.
