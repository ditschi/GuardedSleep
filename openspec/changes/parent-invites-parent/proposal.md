# Proposal

## Why

A parent device that is monitoring may be about to die (low battery) or leave, and another adult wants to take over. Today a new parent device can only be paired with an invite that the baby device shows (`pairing`, "Invite shown by the baby unit"), so someone has to walk into the nursery and use the baby device. The existing "let another parent device join" action (`link-supervision`, "Join window", "Rejoin limits") helps only devices that are already paired: it opens their links again and never adds a new device (owner request, 2026-12-11).

The owner asks that a parent can invite another parent from the parent device, without touching the baby device, and only while the inviting device is unlocked.

This changes the pairing and security model: a parent device hands out admission to the baby device. AGENTS.md §9 lists "Remote pairing (invite code)" as `DEFERRED` with "MVP requires a physical QR scan". This change keeps the scan physical (the QR code is on the inviting parent's unlocked screen and is scanned by the new device in the same room); it is not remote pairing. The Product Owner, Technical Architect, Security Architect, UX and Critical Reviewer perspectives were applied (design.md); the owner decisions are still open (example-map.md, "Questions for the owner"). **Dependency:** only a manager parent may invite, so this change is stacked on `parent-manager-role` (built first, same PR).

## What Changes

- **A connected, trusted parent device with the manager permission can ask the baby device for a one-time invite** ("Invite a parent device"). The baby device generates the invite itself (fresh PSK, 5 minutes, its own mailboxes) and hands it to that parent over the verified, pinned DataChannel. The parent shows it as a QR code; nothing else leaves the parent device (no copy, no share, no storage).
- **Unlocked only.** The invite can be requested and stays visible only while the inviting device is unlocked and its screen is on; locking, screen off or leaving the screen cancels it. The web client does not offer invites (a browser cannot know the lock state of the device).
- **The new parent device gets its own pairing** through the existing flow (scan or paste, own PSK, own room, own parent secret pinned by the baby). It never receives a copy of the inviter's PSK or parent secret.
- **The inviter confirms the joiner.** After the new device proved the pairing and sent its name, the inviter sees "<device name> wants to join" with "Add" and "Not this device". Until "Add", the baby device keeps the pin in memory only, opens no microphone path and stores nothing; "Not this device", a timeout of 2 minutes or the end of the session leave no trace.
- **Visibility.** After "Add", the baby device and every other connected parent device show a plain notice ("A parent device was added"), without names on the lock screen. "Not my device" on the baby device removes it as today.
- **Limits.** One open invite at a time, one shared per-night budget of 3 manage actions with removals, at most 10 saved parent pairings including a pending one, a connected inviter with a trusted link and the manager permission is required. The joiner shows a 4-digit check code that the inviter compares; the invite is burned if two devices race. Over the lock screen the action asks for an unlock and the user taps again. "Places full" (2 connected) is unchanged: the new device connects when a place is free.
- Remote invites (a link or code sent over a messenger) are discarded for this change and stay `DEFERRED`.

Out of scope: the web client as inviter; the web baby device (stays single-parent); remote revocation by a parent (`DEFERRED`); babysitter expiry (`IDEA`); an in-app PIN or biometric prompt (`DEFERRED`); invites to a device that is not physically present.

Tier: **T0** (alpha). Owner exception to the WIP limit, 2026-12-11.

## Capabilities

### New Capabilities

- `parent-invite`: who may ask for an invite, the unlocked-device rule, the QR-only hand-out, confirmation by the inviter, the notices and the limits.

### Modified Capabilities

- `pairing`: a trusted parent device can obtain the invite from the baby device; the invite stays single-use, 5 minutes and one fresh PSK per parent device; the baby keeps the pin in memory until the inviter confirmed.
- `link-supervision`: the running hub accepts one pending invite link next to its saved parent pairings, counts it against the saved places (10), and keeps an unconfirmed pin away from the microphone path and the noise-alert fan-out.

## Impact

- Rust core: new data messages (`invite_request`, `invite_offer`, `invite_refused`, `invite_cancel`, `invite_joined`, `invite_confirm`), a pending-invite state in `BabyHub` (a new `HubInput`) and in the parent `Link`; vectors and traces; sim scenarios; `ffi` and `wasm` `api.txt` snapshots.
- Android `platform` (`ParentIntents`, `LinkCore`, a lock-state port next to `TalkGate`), `ui-contract` (invite models and intents), `app` (invite screen with `FLAG_SECURE`, confirm dialog, notices); `locales/*.json` copy.
- Web client: renders the notice and can be invited (existing scan or paste); no inviter UI.
- Overlaps with the active `monitor-over-lock-screen` (gating of actions over the keyguard, `ParentIntents`, `UiContract.kt`, `Entry.kt`): stack on its branch, or on `main` once it is archived.
- AGENTS.md §9 gets a note when this is built; "Remote pairing" itself stays `DEFERRED`.
