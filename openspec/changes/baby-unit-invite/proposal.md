# Proposal

## Why

A new parent device can be added during monitoring only from a connected manager parent's phone (`parent-invite`). The person standing at the baby unit cannot do it. That fails exactly when it matters: the only paired phone is empty or broken, and a friend's phone should take over (the "party case", owner review 2026-12-22, `docs/concept/baby-unit-parent-devices.md` §11). Today the only way is to stop monitoring, pair on Home and start again.

This is step 3 of the concept (§5.4, C1). Step 1 (`baby-parent-devices-list`) and `parent-invites-parent` are archived; step 2 was dropped to `IDEA` (owner, 2026-12-22). The example map is owner-confirmed (2026-12-22).

## What Changes

- **"Add parent device" on the unlocked baby unit while it monitors**, at the top of "Parent devices". It shows a one-use QR code (5 minutes, countdown), and nothing that can be copied, shared or saved.
- **Confirmation at the baby unit:** after a device proved the code, the baby unit shows that device's name and 4-digit check code with "Add" and "Not this device" (2 minutes). Nothing is stored and nothing is sent to the new device before "Add". Only the baby unit can answer an invite it opened.
- **Same rules as the built invite**, from the same core code: one open invite per baby unit (whoever opened it), 10 saved, a second device burns the code, refusal and timeout leave no trace, both places taken means saved and waiting, nobody is disconnected.
- **Kiosk:** code and confirmation show at low brightness (about 10 %, "Make code brighter"), the 30 s auto-lock is paused while they are in front, locking cancels the invite, and there is no sound or vibration.
- **Visible to the parents:** every connected parent device gets the existing name-free notice; the baby unit's row shows "Added today at 19:31" for 24 hours.
- **Baby phone without a screen lock:** adding works with hold-and-slide (owner Q8); with a screen lock the system unlock comes first, as for every kiosk action.

Out of scope: copyable or remote invites (`DEFERRED`), the web baby (single-parent, memory-only, offers nothing new), forgetting a connected parent at the baby unit (`IDEA`), a QR code that opens the web client by itself (it would put the key into a URL, AGENTS.md §7.2), any change to places, grace or windows.

Tier: **T0** (alpha). Personas: the parent at the cot and the helper with a borrowed phone (`docs/concept/personas.md`).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `parent-invite`: the baby unit may open and confirm an invite itself; one open invite across both kinds of inviter; the baby-unit invite screen and its ends.
- `pairing`: a new requirement: no copyable invite text while monitoring, the one exception to "Invite shown by the baby unit".
- `device-setup`: a new requirement for the kiosk during a baby-unit invite (auto-lock pause, low brightness with restore, silent), the one exception to the 30 s lock of "Baby kiosk".
- `link-supervision`: the parent device row on the baby unit shows when a device was added.

## Impact

- **Security model:** a person at the unlocked baby unit can add a listener during monitoring (concept §5.3, risk S1). No new key, key label, MAC input or wire message; the joiner's wire path is unchanged. Mitigations: check-code confirmation, single use, 5 minutes, burn rule, name-free notices on every connected parent, the add time on the row, system unlock first where the baby phone has a screen lock. `docs/concept/threat-model.md` gains S1. AGENTS.md §9 ("Remote pairing" row) names the new exception.
- Rust core `hub/invite.rs`: the inviter becomes `Parent(LinkId) | BabyUnit`; new hub inputs and events for the local invite. FFI API snapshot changes; the WASM surface only if the shared types are exported there (`just api-snapshot`).
- Android `platform`: forwards the local invite and the kiosk lock; stores the add time with the pairing. `ui-contract`: the baby monitor state carries the built `InviteUi`. `app`: button, code screen and confirmation in `ManageParentsScreen`.
- Web: no production change (the joiner path exists); one guard test.
- `locales/*.json`: about 5 new keys in 20 locales; the invite keys are reused.
- Tests: core unit tests, Kotlin acceptance DSL, Robolectric and Roborazzi for the two screens, one gate step in the AC-12 pairing journey.
