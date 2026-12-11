# Design

## Context

See proposal.md for the motivation. Status: draft for the owner; the example map is not confirmed.

What exists today (checked 2026-12-11):

- **Invites come only from the baby unit.** `pairing` "Invite shown by the baby unit" and "Invite payload v4" (`openspec/specs/pairing/spec.md`): QR plus copyable text, 5 minutes, fresh PSK. A second parent device "SHALL join a baby unit only through its own pairing, with its own invite and PSK" (same spec, "One baby unit and one parent unit").
- **A parent can already ask the baby device to reopen links, but only of devices that are already paired.** `ReopenJoin` is a parent-to-baby data message (`crates/guardedsleep-core/src/protocol/data/mod.rs:82`); the hub accepts it at most 6 times per session (`crates/guardedsleep-core/src/hub/mod.rs:548-560`); the platform entry is `letAnotherParentJoin()` (`apps/android/platform/.../link/ParentIntents.kt:165`, `ui-contract/.../UiContract.kt:1181`); spec: `link-supervision` "Join window", "Rejoin limits", scenario "Remote rejoin". It never creates a pairing.
- **The hub's links are fixed at start**: one `LinkConfig` per saved pairing (`HubConfig::links`, `hub/mod.rs:76`, at most 5, `hub/mod.rs:67`); 2 connected places; "places full" is an authenticated outcome (`link-supervision` "Places full").
- **A lock-state fact already exists on the platform**: `TalkGate.deviceUnlocked()` (`apps/android/platform/.../link/Ports.kt:46`), implemented in `AppGraph.kt:216-219` as `!KeyguardManager.isKeyguardLocked`; `ParentIntents.kt:193` drops talk when it is false. The active change `monitor-over-lock-screen` makes the monitor visible over the keyguard and gates every action outside an allowlist ("fail closed").
- **Web**: the web parent can pair by scan or paste; the web baby stays single-parent; there is no way to learn the OS lock state in a browser.

So the question "is this built?" has the answer: no. Parent-initiated rejoin exists, parent-initiated pairing of a new device does not.

## Goals / Non-Goals

**Goals:**

- A connected parent adds a new parent device without touching the baby device, in the same room, with a one-time QR code.
- The inviter's device must be unlocked; the baby unit verifies that the request comes from a trusted parent.
- The new device gets its own pairing; the inviter's secrets never leave it.
- Safety logic (who may ask, limits, pending pin, confirmation, places) lives once in the Rust core; the platform supplies only the lock fact and the screen.

**Non-Goals:**

- Remote pairing (link, code or relay-mediated invite to a device that is not present); `DEFERRED`.
- Web client as inviter; iOS; revocation of other parents by a parent (`DEFERRED`, failure model F-7); babysitter expiry (`IDEA`); an in-app PIN or biometric prompt (`DEFERRED`).
- A change to the join window, grace period or places rules.

## Role perspectives applied

Product Owner, Technical Architect, Security Architect, UX, then the Critical Reviewer (mandatory: this changes the pairing and security model). The agent applied the perspectives itself, no sub-agent was spawned; the findings and answers are under "Critical review".

- **Product Owner:** the job is "take over without walking to the cot at 03:00". Low battery is the trigger, so the inviter's link is usually still up. The cost of the action must be one tap plus one confirmation. Value is high for alpha families with grandparents and babysitters.
- **Technical Architect:** the baby unit is already the only authority for invites, fresh PSKs and mailboxes; tunnelling the existing invite through the verified DataChannel reuses every existing check (codec, expiry, proof, pin). The only new core state is a pending link in the hub.
- **Security Architect:** the parent secret and DTLS pinning make the PSK alone useless after the first pin; the new risk is enrolment of a rogue device by someone who holds an unlocked, connected parent device or who photographs the QR code. Mitigations: unlock rule, confirmation, single use, short expiry, no copy and no screenshots, notices, removal at the cot.
- **UX:** one entry in the monitor's overflow next to "Let another parent device join"; QR screen like the baby's (inverted, bright cap); plain copy ("baby device", "parent device"), no technical terms; the inviter sees what the new device is called before it hears anything.

## Decisions

### D1: The invite stays physical: a QR code on the inviter's unlocked screen

- **Options:**
  - (a) QR on the inviting parent's screen, scanned by the new device in the same room.
  - (b) A link or code sent by messenger or mail (remote).
  - (c) A relay-hosted invite lookup by a short code.
- **Pros of (a):** matches AGENTS.md §9 ("MVP requires a physical QR scan"), the unlock rule has a visible meaning, no third party sees the invite, the baby's existing scan flow and codec are reused.
- **Cons of (a):** both people must be in one room; a photo of the QR code can still travel (see D6).
- **Recommendation:** (a). (b) and (c) are discarded (see "Discarded alternatives").

### D2: The baby unit builds the invite; the parent only relays and shows it

- **Options:**
  - (a) The baby unit builds the invite (fresh PSK, mailboxes, expiry) and sends it to the requesting parent over the DataChannel.
  - (b) The inviting parent generates the PSK and sends it to the baby unit.
  - (c) The inviting parent shows its own pairing's invite so the new device clones it.
- **Pros of (a):** one CSPRNG and one place that knows its mailboxes (including LAN); the baby can enforce limits before any secret exists; parent code only displays.
- **Cons of (a):** a new data message pair and a pending state in the hub; the inviter's device sees the PSK (inevitable with a QR code).
- **Recommendation:** (a). The inviter learns the PSK of the new pairing but never gains anything from it: it is already trusted, and the new parent's parent secret (D3) keeps the PSK alone useless.

### D3: The new parent gets its own pairing, with its own parent secret

The new device runs the existing parent flow against the invite: it proves the pairing, sends its own random 32-byte parent secret and device name over the DTLS DataChannel, and the baby unit pins it (`pairing` "Parent pin"). Nothing of the inviter's PSK, room, parent secret or pin is reused. Forgetting one parent does not affect the other (`pairing` "Forget pairing").

- **Pros:** per-device revocation, per-device places and names, no change to the existing proofs.
- **Cons:** one more saved pairing on the baby device (counted against 5).
- **Recommendation:** adopt. Cloning the inviter's pairing is discarded.

### D4: A pending invite link inside the running hub

A new `HubInput` (name decided in the slice) opens one extra link with the invite's PSK and mailboxes next to the saved links. It is not part of `HubConfig::links` at start; it counts toward 5, never toward the 2 connected places, and takes no part in grace, rejoin limits, noise gate fan-out or alert logs until confirmed (`link-supervision` "Pending invite link"). The pin stays in memory until "Add", then the platform persists the pairing through the existing store. Closing the window or restarting the baby unit drops everything unconfirmed.

- **Pros:** one hub, one rule set; unconfirmed device provably hears nothing (a core test).
- **Cons:** the hub stops being fixed-size at start; mutation testing must cover the new edges.
- **Recommendation:** adopt. Cheaper alternatives (the platform opens a second, separate pairing session on the baby device) would move safety logic into the platform and are discarded.

### D5: "Unlocked" is a fact the platform reports, the core enforces

- **Android:** the platform port next to `TalkGate` reports `unlocked && screen on` (`KeyguardManager.isKeyguardLocked == false` and the display interactive; the same source as `AppGraph.kt:216-219`). The core takes it as an input (like the clock). Invite request, offer display and "Add" need it true; a change to false cancels the invite and clears it. The invite screen sets `FLAG_SECURE` (the baby's invite screen already does while the pairing code shows) and ends the invite when it stops being the front activity. Over the lock screen (`monitor-over-lock-screen`) the action is outside the allowlist, so it asks for an unlock first; if that change has not landed, the port alone gives the same result.
- **Web:** not offered (Non-goal). A browser cannot tell a locked device from an idle tab.
- **The baby unit cannot verify the parent's lock state.** It trusts the pinned, verified parent app. A compromised parent app is outside the model (it already hears the child and can pause alerts).
- **Recommendation:** adopt. Alternatives (a biometric prompt per invite, a device-credential `BiometricPrompt`) are listed as an owner question and discarded for now.

### D6: The inviter confirms the joiner

- **Options:**
  - (a) No confirmation; the first device that scans joins.
  - (b) Inviter confirms the joiner's name before it hears anything.
  - (c) The baby device confirms (needs someone at the cot; defeats the purpose).
- **Pros of (b):** closes the "photographed the QR code" and shoulder-surfing race; the inviter sees which device is joining; unconfirmed leaves nothing on disk.
- **Cons of (b):** one more tap; the inviter must still be present and unlocked for 2 minutes after the scan.
- **Recommendation:** (b). Note that a device name is user-chosen and can be empty or spoofed; the confirmation relies on the people being in one room, not on cryptographic identity.

### D7: Limits

Open invite: 1; per session: 3 requests (cancelled and expired ones count); saved parents: 5 including the pending one; invite window: 5 minutes; confirmation window: 2 minutes. A refusal is authenticated and bound to the request like "places full", so a man in the middle cannot fake "no invites" to confuse the inviter. Numbers are a recommendation; the owner may change them (question 6).

### D8: Protocol

New data messages in the core (`invite_request`, `invite_offer {invite}`, `invite_refused {reason}`, `invite_cancel`, `invite_joined {device_name}`, `invite_confirm {accept}`), tsify and UniFFI generated, vectors and negative vectors in every binding. An older baby device ignores `invite_request`; the parent shows "This baby device needs an update" after 10 s without an answer. The baby unit announces that it can build invites (a capability flag in its device status, to be added with the messages), and the action is offered only when it does. Everything crosses only the DTLS DataChannel, never a mailbox.

### D9: Notices

After "Add" the core emits an info event to the baby unit and every other connected parent; no sound, no alert chain, no names on the lock screen. This is not telemetry (nothing leaves the pairing). A permanent join history is the existing backlog `IDEA` "audit log of joins and leaves" and stays there.

## Discarded alternatives

- **Remote invite by messenger link or code (b of D1):** needs the baby unit to accept an unauthenticated joiner from the internet with a code that travels over a third party; contradicts §9 until a decision; the unlock rule would be meaningless. Stays `DEFERRED` ("Remote pairing by invite code").
- **Relay-hosted short code lookup (c of D1):** a relay would learn and could replay invite material; AGENTS.md §7.1 allows only sealed envelopes. Discarded.
- **Inviter generates the PSK (b of D2):** parent code would own key generation and the baby unit could not enforce limits first; discarded.
- **Cloning the inviter's pairing (c of D2):** two devices with the same secrets cannot be revoked separately, break "Forget one parent device" and places accounting, and a copied parent secret is a copy of a credential. Discarded.
- **Second parent confirms instead of the inviter:** the other parent may be asleep; discarded, but the notice informs them.
- **Fresh biometric prompt per invite:** needs a new dependency and an owner decision; open question 2.
- **Reusing the join-window mechanism for new devices (opening an unrestricted join window on the baby device):** a window that accepts any scan lets anyone who knows the PSK of a shared QR in; the dedicated invite has a fresh PSK, one use and a confirmation. Discarded.

## Critical review

Perspective of the Critical Reviewer on the first draft (one round). Verdict of the first pass: NEEDS REWORK; after the answers below: APPROVED WITH CONCERNS (the open owner questions and the residual risks in R1 and R2).

- **CRITICAL: A stolen, unlocked, connected parent phone can enrol a permanent listener.** Unlock does not prove the holder is a parent.
  - Answer: the same phone can already pause alerts and talk to the child; the new capability is persistence. Mitigations adopted: unlock rule (D5), confirmation (D6, but note a thief confirms too), plain notice on the baby device and every other connected parent (D9), "Not my device" at the cot. Residual risk R1 stays and is listed for the owner (question 2). A fresh unlock per invite is the escalation path.
- **CRITICAL: The invite spec forbids remote pairing but a QR is a photo.** Anyone can send a screenshot.
  - Answer: no technical measure stops a photo of a screen. Adopted: no copy or share, `FLAG_SECURE`, 5 minutes, single use, inviter confirmation shows the joining device before it hears anything (D6), the spec says "No remote pairing" only about what the app does, and the example map names the photo attack. Residual risk R2.
- **IMPORTANT: Interaction with `monitor-over-lock-screen`.** That change shows the monitor with no unlock; a new action could slip in as "allowed".
  - Answer: the action is outside the allowlist, therefore gated (D5); a scenario "Monitor over the lock screen" in `parent-invite` pins it. Implementation stacks on that change (overlap check, AGENTS.md §10.3).
- **IMPORTANT: Hub stops being static; the "unconfirmed hears nothing" claim must be provable.**
  - Answer: D4 and the scenarios "Pending link is silent" and "Waiting device hears nothing" need a core test and a simulation scenario with a canary; the pending link is a distinct state, not a normal link with a flag.
- **IMPORTANT: Places confusion.** Grandma joins and immediately gets "places full".
  - Answer: allowed (question 4); the inviter's screen says it before the scan, and the new device already gets the existing places-full notice. No change to places logic.
- **IMPORTANT: Abuse and denial of service.** A compromised parent could burn invites or fill the five places with junk.
  - Answer: D7 limits; junk needs the inviter's own "Add"; a full set blocks the legitimate use until the person at the cot forgets one (accepted; revocation by a parent is `DEFERRED`).
- **IMPORTANT: Old baby devices, web baby, version skew.**
  - Answer: D8 offers the action only when the baby reports support; the web baby is single-parent and never reports it.
- **IMPORTANT: Process.** Pairing is P0: the scenarios need acceptance tests at core, simulation or the DSL seam; the tooling pause forbids new CI jobs.
  - Answer: tasks use only existing seams; no new CI job; `docs/ci-gates.md` unchanged.
- **SUGGESTION:** Compare with commercial monitors, which share one account; GuardedSleep has no accounts, so a physical invite is the equivalent. Noted, no change.
- **SUGGESTION:** Keep an audit log of joins and leaves; stays a backlog `IDEA`.

## Risks / Trade-offs

- **R1:** An unlocked, connected, stolen manager phone can add a device within the limits (see CRITICAL 1). Accepted for alpha unless the owner asks for a fresh unlock prompt.
- **R2:** A photo or screen share of the QR code can be forwarded; the confirmation by the inviter and the 5-minute expiry bound it, they do not remove it.
- **R3:** The confirmation shows a user-chosen device name; two similar names can be confused.
- **R4:** A baby unit with 5 saved pairings refuses invites; a manager can remove a non-manager parent device (`parent-manager-role`), otherwise forgetting is on the baby device.
- **R5:** `FLAG_SECURE` and the keyguard behaviour differ across OEMs; the emulator gate covers one build only.
- **R6:** A larger hub state machine; mitigated by mutation testing on the core (`just mutants`).

## Open Questions

The six owner questions are in example-map.md ("Questions for the owner"), each with a recommended answer. The design assumes all six recommendations.

## Testing seams

- **Core and simulation:** who may ask, unlock input, limits, pending link, confirmation, no audio before "Add", canary scan, places (scenarios of `parent-invite`, `pairing`, `link-supervision`).
- **Kotlin acceptance DSL (TestPhones):** the lock fact, cancel on lock, invite screen has no copy or share, notices, confirm dialog, names off the lock screen.
- **Emulator gate:** real keyguard and `FLAG_SECURE` once at full length.
- **Web:** Vitest and Playwright only for the notice and the invited-device flow.
