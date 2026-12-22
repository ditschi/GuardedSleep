# Design

## Context

See proposal.md for the motivation. Status: reworked after the independent review (answers under "Answers to the independent review"); the example map is not confirmed by the owner.

What exists today (checked 2026-12-11):

- **Invites come only from the baby unit.** `pairing` "Invite shown by the baby unit" and "Invite payload v4" (`openspec/specs/pairing/spec.md`): QR plus copyable text, 5 minutes, fresh PSK. A second parent device "SHALL join a baby unit only through its own pairing, with its own invite and PSK" (same spec, "One baby unit and one parent unit").
- **A parent can already ask the baby device to reopen links, but only of devices that are already paired.** `ReopenJoin` is a parent-to-baby data message (`crates/guardedsleep-core/src/protocol/data/mod.rs:82`); the hub accepts it at most 6 times per session (`crates/guardedsleep-core/src/hub/mod.rs:548-560`); the platform entry is `letAnotherParentJoin()` (`apps/android/platform/.../link/ParentIntents.kt:165`, `ui-contract/.../UiContract.kt:1181`); spec: `link-supervision` "Join window", "Rejoin limits", scenario "Remote rejoin". It never creates a pairing.
- **The hub's links are fixed at start**: one `LinkConfig` per saved pairing (`HubConfig::links`, `hub/mod.rs:76`, at most 5 today, 10 with `parent-manager-role`, `hub/mod.rs:67`); 2 connected places; "places full" is an authenticated outcome (`link-supervision` "Places full").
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
- **Cons:** one more saved pairing on the baby device (counted against the saved cap, 10 with `parent-manager-role`).
- **Recommendation:** adopt. Cloning the inviter's pairing is discarded.

### D4: A pending invite link inside the running hub

A new `HubInput` (name decided in the slice) opens one extra link with the invite's PSK and mailboxes next to the saved links. It is not part of `HubConfig::links` at start; it counts toward the saved cap (10), never toward the 2 connected places, carries a stable `LinkId` the hub never reuses in a session (the baby platform keys its pairings by that id, not by list position), and takes no part in grace, rejoin limits, noise gate fan-out or alert logs until confirmed (`link-supervision` "Pending invite link"). The pin stays in memory until "Add", then the platform persists the pairing through the existing store. Closing the window or restarting the baby unit drops everything unconfirmed.

- **Pros:** one hub, one rule set; unconfirmed device provably hears nothing (a core test).
- **Cons:** the hub stops being fixed-size at start; mutation testing must cover the new edges.
- **Recommendation:** adopt. Cheaper alternatives (the platform opens a second, separate pairing session on the baby device) would move safety logic into the platform and are discarded.

### D4a: The baby always runs the hub (also with one parent)

A baby that monitors builds the hub path for every run, not only with two or more saved
pairings. Why: the invite needs the hub (pending link, shared gate, seat limits), and a baby with
one saved parent (Mum alone) must be invitable by that parent. Building the hub on demand would
restart the live link of the only parent (an outage she sees), so it is built from the start. The
hub also covers the first pairing of a run, so a pairing that turns into monitoring keeps its
link. Single-parent behaviour (alarms, connection stages, pause, talk-back) is unchanged: the hub
with one seat forwards exactly what the single link did. The existing single-parent `:platform`
tests pass without an assertion change; the emulator gate AC-1/3/4/12 proves it on a device.

### D5: "Unlocked" is asked at call time, the core enforces

- **Android:** the lock fact is not pushed to the core. The platform answers at call time through the same `gated {}` as `monitor-over-lock-screen` (`TalkGate.deviceUnlocked() = !KeyguardManager.isKeyguardLocked`, `AppGraph.kt:216-219`), plus `isDeviceSecure`, and fails closed (unknown is false). Invite request, offer display and "Add" each ask again; a lock, screen off or leaving the invite screen cancels the invite and clears it. The invite screen sets `FLAG_SECURE` (the baby's invite screen already does while the pairing code shows). Over the lock screen the action asks for an unlock and does nothing more: no deferred continuation, no request waits, the user taps again after the unlock (review I5). A device with no secure lock does not offer the action.
- **Web:** not offered (Non-goal). A browser cannot tell a locked device from an idle tab.
- **The baby unit cannot verify the parent's lock state.** It trusts the pinned, verified parent app. A compromised parent app is outside the model (it already hears the child and can pause alerts).
- **Recommendation:** adopt. Alternatives (a biometric prompt per invite, a device-credential `BiometricPrompt`) are listed as an owner question and discarded for now.
- **Spike result (emulator, 2026-12-13; task 0.2, emulator part only):** observed on the gate's emulator image (`docker/android-emulator`, AVD API 35, KVM) with a throwaway one-activity probe APK (not the app; no invite screen exists yet) that polls the same calls as `KeyguardUnlockGate` (`isDeviceSecure && !isKeyguardLocked`, fail closed) and logs them. Commands: `docker compose -f docker/android-emulator/compose.yaml up -d emulator`, `adb install`, `adb shell am start -n p.probe/p.A --ez secure true --ez over true`, `adb shell screencap | od` (raw pixel at a fixed offset), `adb shell locksettings set-pin 1234` / `locksettings clear --old 1234`, `input keyevent 26` (power) / `224` (wake) / `82`, `input text 1234` + `66`, `logcat -s PROBE`, `dumpsys activity activities`.
  - **`FLAG_SECURE`:** `adb shell screencap` of the red probe screen returns red without the flag and black (0,0,0) with it, with and without a lock PIN. So a screenshot taken through `screencap` is blocked on the emulator. Not tested: the system screenshot key, recents thumbnail, screen recording and casting (those need a hardware phone or a UI-driven run).
  - **`isDeviceSecure`:** `false` with no lock, `true` right after `locksettings set-pin`, `false` again after `locksettings clear`. The call is live (no restart), so "no secure lock, the action is not offered" and fail closed behave as designed.
  - **`isKeyguardLocked` / call-time `gated {}`:** `false` while unlocked; `true` after the power key, with the activity process still polling (screen off) and after the wake while the PIN bouncer shows; back to `false` right after the PIN is entered. The allowed result (`secure && !locked`) therefore flips per call, so a call-time check sees a lock that happened after the screen was opened, as D5 needs. A pushed or cached lock fact is not needed.
  - **Over the lock screen:** an activity with `setShowWhenLocked(true)` stays resumed, but the PIN bouncer is drawn on top (raw pixel not red, not black); the gate answers locked there, as `monitor-over-lock-screen` expects.
  - **Limits of this result:** emulator only, stock AOSP image, PIN lock only (no pattern, password, biometrics, Smart Lock or OEM lock screens), and `FLAG_SECURE` only through `screencap`. **The hardware-phone comparison is still open for the owner; since 2026-12-22 it is an entry under "Manual tests (owner, on device)" in `docs/backlog.md`.**

### D6: The inviter confirms the joiner

- **Options:**
  - (a) No confirmation; the first device that scans joins.
  - (b) Inviter confirms the joiner's name before it hears anything.
  - (c) The baby device confirms (needs someone at the cot; defeats the purpose).
- **Pros of (b):** closes the "photographed the QR code" and shoulder-surfing race; the inviter sees which device is joining; unconfirmed leaves nothing on disk.
- **Cons of (b):** one more tap; the inviter must still be present and unlocked for 2 minutes after the scan.
- **Recommendation:** (b), hardened: the joiner shows a 4-digit check code it generated, the inviter's dialog shows the same code next to the name, so the people in the room compare what they see; an empty name is refused; if a second device proves the invite while one is pending, the invite is burned and both are discarded ("Two devices tried to join. Start again."). The code is not cryptographic identity and carries no key material (review I2).

### D7: Limits

Open invite: 1; no per-night limit (owner decision 2026-12-12, see "Discarded alternatives"; the counter stays only for the notices of D9, and a night limit could block adding people in an emergency); saved parents: 10 including the pending one; invite window: 5 minutes; confirmation window: 2 minutes. One open invite replaces the separate caps of the first draft (KISS). A refusal is authenticated and bound to the request like "places full", so a man in the middle cannot fake "no invites" to confuse the inviter. Numbers are a recommendation; the owner may change them (question 6).

### D8: Protocol

New data messages in the core (`invite_request`, `invite_offer {invite}`, `invite_refused {reason}`, `invite_cancel`, `invite_joined {device_name}`, `invite_confirm {accept}`), tsify and UniFFI generated, vectors and negative vectors in every binding. An older baby device ignores `invite_request`, so the baby unit reports a capability bit that `parent-manager-role` also uses; the action is offered only when it is set, otherwise "Update the baby device to use this". The capability bit is the `manager` field of the baby unit's `DeviceStatus` (absent on an older baby unit, `Some(true)` when it builds invites and the connection may manage, `Some(false)` otherwise); the Android entry follows it (`ManageView.entry`, then `InviteView.entry`), and the invite entry says "Update the baby device to use this" when it is absent (review I8). There is no 10 s timer. No new MAC label or HKDF info string is introduced (the messages ride the DTLS DataChannel, §7.3); the refusal is authenticated by the channel, not by a new MAC. Everything crosses only the DTLS DataChannel, never a mailbox.

The joining device's pin carries one optional field, `check` (its 4-digit check code), so the baby unit can show the same code to the inviter. The field is optional so an older joining app still pairs normally through the ordinary join window (an old app's pin is parsed as before); on a pending invite the baby unit refuses a pin without `check` as "unsupported" and never relays an empty code. The code is drawn when the joiner starts, so it is on its screen from the scan on. It is a number people compare, not key material, and is not covered by any MAC beyond the DTLS channel. A device that is not accepted gets an explicit `invite_declined` over the same pinned channel (no new MAC or key), so it says "not accepted" instead of waiting.

Every first-pairing parent now sends `check`, not only an invited one, and the 4-digit code is drawn at the start of the pairing, so the random stream of the simulation shifted and the recorded traces were re-blessed once (reviewed by hand; the review is I1 of the core review). The code is part of the ordinary join, which is why every parent emits `CheckCode`.

Redaction rule for the invite text (review M9): the core's `InviteText` redacts its `Debug`, but across UniFFI it is a plain String. The platform keeps it only in `InviteUi.Showing`, whose `toString` is fixed text, never in a log, Intent, notification or store; `InviteJoinerTest` guards it. A wrapper record in the FFI is not worth the binding churn for one String that never leaves the contract state.

### D9: Notices

After "Add" the core emits an info event to the baby unit and every other connected parent: a banner that stays until acknowledged, one quiet notification, "Tonight: N changes" on the baby kiosk; no alert chain, no names on the lock screen (review I1). This is not telemetry (nothing leaves the pairing). A permanent join history is the existing backlog `IDEA` "audit log of joins and leaves" and stays there.

### D10: A device that is not accepted is told so (owner decision 2026-12-12, review I2)

- **Options:**
  - (a) The baby unit sends `invite_declined` over the already authenticated, pinned DataChannel; the joining device deletes its prepared pairing and says "not accepted".
  - (b) Status quo: the joining device learns only from a disturbance or a timeout.
- **Pros of (a):** keeps the promise of the spec ("not accepted"); the device does not keep a dead pairing; no new MAC, key or HKDF info string (D8).
- **Cons of (a):** one more data message; **Pros of (b):** nothing new; **Cons of (b):** the spec promises the hint and the device would keep a dead pairing.
- **Recommendation:** (a), decided by the owner 2026-12-12. Reversible. Specs: `parent-invite` "Decline, timeout and cleanup", `pairing`.

### D11: The check code is random, not derived (agent decision, owner review pending)

- **Options:**
  - (a) A random 4-digit number from the core CSPRNG, not derived from any key.
  - (b) Derived from the PSK by HKDF.
- **Pros of (a):** no new info string, no key material near the display, matches "carries no key material" (D6, D8). **Cons of (a):** not bound to the pairing (it is a human comparison only).
- **Pros of (b):** binds the code to the pairing. **Cons of (b):** a new HKDF info string and key-derived material shown on a screen.
- **Recommendation:** (a). Reversible: the wire field `check` is optional (D8).

## Discarded alternatives

- **Night budget of 3 manage actions (removals and invites together), or a separate own budget for invites:** removed by owner decision 2026-12-12 because managers are trusted and a limit could block adding people in an emergency. A separate budget (more room) would add state and attack surface. The notice (D9) still counts the changes. Reversible.
- **Status quo for a refused device (no `invite_declined`) and a check code derived from the PSK:** see D10 and D11.
- **Remote invite by messenger link or code (b of D1):** needs the baby unit to accept an unauthenticated joiner from the internet with a code that travels over a third party; contradicts §9 until a decision; the unlock rule would be meaningless. Stays `DEFERRED` ("Remote pairing by invite code").
- **Relay-hosted short code lookup (c of D1):** a relay would learn and could replay invite material; AGENTS.md §7.1 allows only sealed envelopes. Discarded.
- **Inviter generates the PSK (b of D2):** parent code would own key generation and the baby unit could not enforce limits first; discarded.
- **Cloning the inviter's pairing (c of D2):** two devices with the same secrets cannot be revoked separately, break "Forget one parent device" and places accounting, and a copied parent secret is a copy of a credential. Discarded.
- **Second parent confirms instead of the inviter:** the other parent may be asleep; discarded, but the notice informs them.
- **Fresh biometric prompt per invite:** needs a new dependency and an owner decision; open question 2.
- **Separate per-feature caps (3 invites, 3 removals):** two counters and two refusal texts for one idea; replaced by one shared counter (KISS cut 3).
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

## Answers to the independent review

- **C1 tombstone contradicts "forget is not told"; C2 silent removal; C3 untrusted places-full session:** all three belong to `parent-manager-role` (tombstone as a scoped exception, persistent notices, session cut by owner decision); this change adds no session of its own.
- **I1 takeover persistence:** a stolen unlocked manager phone needs the manager permission, an unlocked device and the QR in person for an invite, and every change leaves an acknowledged banner and a kiosk line (D7, D9). Residual R1.
- **I2 name spoof and QR race:** check code, non-empty name, burn rule (D6).
- **I3 undeclared MAC/HKDF:** none introduced (D8).
- **I4 device names versus the pairing spec:** the joiner's own name travels in its pin; the baby's local connection name never leaves (`pairing` delta of `parent-manager-role`).
- **I5 pushed lock fact versus call-time `gated {}`, `isDeviceSecure`:** call-time, fail closed, secure lock required, no deferred continuation (D5).
- **I6 baby platform and `LinkId`:** the pending link has a stable id, the platform keys by it (D4, task 1.0).
- **I7 new device cleanup:** a refused device deletes its prepared pairing and offers "Try again" at most 3 times.
- **I9 coherent limits:** 2 connected, 10 saved, one open invite, no night limit, invite 5 min, confirmation 2 min.
- **I10 slice and spec-check gaps:** each scenario is named in a slice in tasks.md with a unique slug.
- **I11 old clients:** capability bit (D8).
- **M-items and KISS cuts:** cut 1 (places-full session) lives in `parent-manager-role`; cut 3 applied (D7).

## Risks / Trade-offs

- **R1:** An unlocked, connected, stolen manager phone can add a device within the limits (see CRITICAL 1). Accepted for alpha unless the owner asks for a fresh unlock prompt.
- **R2:** A photo or screen share of the QR code can be forwarded; the confirmation by the inviter and the 5-minute expiry bound it, they do not remove it.
- **R3:** The confirmation shows a user-chosen device name; two similar names can be confused.
- **R4:** A baby unit with 10 saved pairings refuses invites; a manager can remove a non-manager parent device that is not connected (`parent-manager-role`), otherwise forgetting is on the baby device.
- **R5:** `FLAG_SECURE` and the keyguard behaviour differ across OEMs; the emulator gate covers one build only.
- **R6:** A larger hub state machine; mitigated by mutation testing on the core (`just mutants`).

## Open Questions

The six owner questions are in example-map.md ("Questions for the owner"), each with a recommended answer. The design assumes all six recommendations.

## Testing seams

- **Core and simulation:** who may ask, unlock input, limits, pending link, confirmation, no audio before "Add", canary scan, places (scenarios of `parent-invite`, `pairing`, `link-supervision`).
- **Kotlin acceptance DSL (TestPhones):** the lock fact, cancel on lock, invite screen has no copy or share, notices, confirm dialog, names off the lock screen.
- **Emulator gate:** real keyguard and `FLAG_SECURE` once at full length.
- **Web:** Vitest and Playwright only for the notice and the invited-device flow.
