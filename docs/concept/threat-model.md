# Threat Model

> STATUS: reference, as built (alpha, 2026-12-11) -- non-normative background. The specs in [`openspec/specs/`](../../openspec/specs/) and [AGENTS.md §7](../../AGENTS.md) are binding; if this file disagrees with them, they win and this file gets a sync fix.
>
> **Why this document exists**: Security claims were spread over ADR-004, ADR-021, nine specs and AGENTS.md §7. This is the one place that says what we protect, from whom, and what is left over. It claims only mitigations that the specs describe as built; the result of the alpha review is in the [security review report](../reviews/security-review-alpha.md). Anything planned or deferred is marked **(unbuilt)**. How the monitor behaves when parts fail (parent phone dead, server down) is in [failure-model.md](failure-model.md) and is not repeated here.

## 1. What we protect

| Asset                        | Why it matters                                                                                              | Where it lives                                                                                                                             |
| ---------------------------- | ----------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| **Audio of the nursery**     | Private, the reason the product exists                                                                      | Microphone of the baby device, then DTLS-SRTP to the parent device                                                                         |
| **PSK and pairing material** | Anyone with the PSK can try to pose as a peer; the parent secret and pin decide who may open the microphone | Android Keystore (AES-GCM, StrongBox if present); browser: memory only, or one pairing in IndexedDB if "Remember this browser" is on (3.9) |
| **Alarm availability**       | A missed alarm is the worst failure. A silent outage is worse than a leak                                   | Core `Link` supervision, parent alert chain (`link-supervision`, `parent-alerts`); each parent's own gate on the baby hub (3.6, 6)         |
| **Metadata**                 | IP addresses, usage times, device names, LAN addresses, room ids                                            | Seen in part by servers, LAN neighbours and alert-output destinations                                                                      |
| **Integrity of the app**     | A tampered build defeats every other control                                                                | Play and GitHub APKs, container images, web bundle                                                                                         |

Priority order when goals clash: availability of the alarm, then confidentiality of audio, then metadata minimisation.

## 2. Components and trust boundaries

```mermaid
flowchart LR
  subgraph Home["Trusted: the family's devices"]
    B["Baby device\n(Android / browser / PC)"]
    P["Parent device(s)\n(Android / browser / PC)"]
  end
  subgraph LAN["Home Wi-Fi: semi-trusted"]
    L["LAN listener on the baby\n(admission challenge)"]
    BR["PC local mode\nloopback bridge"]
  end
  subgraph Net["Untrusted network"]
    S["Project server gs.mydata.rocks\nrelay + STUN + TURN"]
    O["Own relay (optional)"]
  end
  subgraph Out["Parent's own choice"]
    M["MQTT broker / webhook"]
  end
  B <-- "DTLS-SRTP audio\n(direct, or via TURN)" --> P
  B -- "sealed envelopes" --> S
  P -- "sealed envelopes" --> S
  B -- "sealed envelopes" --> O
  P <-- "ws:// + admission" --> L
  P -. "browser parent" .-> BR --> L
  P -- "alert copies, no audio\n(off by default)" --> M
```

What each boundary carries:

- **Baby <-> parent media:** WebRTC DTLS-SRTP and DataChannel. No custom transport crypto (§7.3). Media, alerts and heartbeats never pass a third party except an encrypted TURN the user entered or the project server's own TURN (§7.1).
- **Signaling mailboxes (project server, own relays, LAN):** untrusted relays. Everything on them is a sealed XChaCha20-Poly1305 envelope (`signaling-mailboxes`). Room ids are HKDF-derived, not reversible to the PSK (`pairing`). With the daily pairing count on (off by default; `signaling-relay`), the server also keeps the room ids of the day in memory until 00:00 UTC and writes one line with date and total.
- **LAN listener (Android baby, phone and PC):** binds only while a session is active; admits only after a nonce challenge (`signaling-relay` "Relay admission", `offline-lan`).
- **PC local mode:** web UI and API on loopback only, `Origin`/`Host` checked, per-run page token; the loopback bridge reaches only private LAN literals (`offline-lan`).
- **Alert outputs:** one MQTT broker and one webhook, entered by the parent, copies of alert events only (`alert-outputs`, §7.1 exception).
- **Distribution:** Play closed test and GitHub APK at alpha, an own F-Droid release repository on GitHub Pages as a beta entry condition (and the dev F-Droid repository for debug builds), GHCR images, the static web client (`distribution`).

## 3. Attackers

Each block reads: **can do**, **stopped by**, **residual**.

### 3.1 On-path network attacker (Wi-Fi, ISP, hostile hotspot)

- **Can do:** read or modify traffic, replay or drop packets, block ports.
- **Stopped by:**
  - Internet signaling is `wss://` only; release builds allow cleartext `ws://` only toward private LAN addresses, checked in one place (`pairing` "Signaling transport security", `GuardedConnections`).
  - Audio is DTLS-SRTP. The pairing proof `HMAC(PSK, "gs-pair-proof/3|role|room|fp_sender|fp_receiver")` binds both DTLS fingerprints, and the DTLS certificate is cross-checked against the proven fingerprint (`pairing`). A relayed man in the middle fails the proof.
  - Replayed or reflected envelopes are dropped by session and sequence checks that cover the whole run (`signaling-mailboxes`).
- **Residual:**
  - Can block or degrade the link. This is an availability attack and the answer is supervision, not crypto: the parent escalates on loss (`link-supervision`, [failure-model.md](failure-model.md)).
  - Sees IP addresses, packet sizes and timing of media. SRTP does not hide that a call exists.

### 3.2 Relay or server operator (project server, own relay, TURN)

Includes a compromised or coerced project server.

- **Can do:** see who connects when, from which IP, which derived room id; drop, delay or replay envelopes; forge envelopes; see relayed (encrypted) media bytes through TURN.
- **Stopped by:**
  - The relay sees only the fields on the allow-list: derived room id, role, protocol version, client ids, error codes, and sealed envelopes padded to size buckets. No SDP, ICE candidates, fingerprints, LAN addresses, parent id or device name (`signaling-mailboxes` "Relay-visible data"). The TURN server sees only a random user name, peer addresses and traffic volume.
  - Forged envelopes fail authentication; a forged or replayed stop notice cannot mute escalation, and escalation reaches level 2 on schedule (`link-supervision` "Authenticated signaling stop").
  - A PSK holder cannot open the microphone once the baby has pinned a parent: the parent proof is bound to both fingerprints and the baby proof is checked in return (`pairing` "Parent pin", "Baby proof").
  - TURN credentials are short-lived (about 10 minutes), issued only into two-member rooms, the secret comes from the environment, and an allocation keeps running past expiry (`signaling-relay`). No static TURN credential in any binary (§9).
  - The public deployment logs no client IPs, room ids or credentials in the server, proxy or TURN (`signaling-relay` "Metadata only, no IP logging"; verified by a scenario on all host logs).
  - Parents can switch the project server off ("Only same Wi-Fi or my own server"); each device discloses it in setup (`signaling-mailboxes` "Disclosure and off switch").
- **Residual:**
  - Anyone on the internet can obtain TURN credentials by joining a self-made two-member room; the public TURN server bounds this by quotas (6 allocations per credential, 200 in total, a per-session bandwidth cap) and a denied-peer list. Exhausting the quota makes parents behind symmetric NAT fail to connect, which supervision reports as link loss.
  - The operator can see IP addresses and usage times (disclosed to the user) and can deny service. The operator is the project owner. The no-logging rule is a promise backed by a host-log test, not a property a user can verify from outside.
  - A hostile relay or LAN candidate cannot crash or stall the link with frames: the core drops signaling frames above 64 KiB, caps `members` at 16 and answers `here` at most once per 5 s per peer. The Android client does not negotiate permessage-deflate and closes oversize frames with 1009. OkHttp buffers a whole message before the app sees it, so a counting socket layer under OkHttp fails the read once more than 1 MiB arrived between two complete messages, and the link drops like any other failure. The web client's browser WebSocket still buffers a whole message (accepted, section 7, A1).
  - With the daily pairing count on, whoever can read the server's memory sees which room ids were active since 00:00 UTC, not only the current ones; no address or time is kept with them. The total is an estimate, not evidence: anyone can inflate it with self-made two-member rooms, and at 100,000 rooms a day the server stops counting and marks the day `incomplete`. It changes nothing for the rooms themselves.
  - A relay can force a call through TURN. Media stays encrypted; its volume and timing do not.
  - Before the first pairing, the invite is the only thing that protects the PSK (see 3.8).

### 3.3 LAN neighbour (guest, compromised IoT device, rogue AP client)

- **Can do:** browse mDNS/NSD, port-scan the baby phone, connect to the LAN signaling port, replay captured traffic, run a fake listener.
- **Stopped by:**
  - The listener binds only while a session is active, admits only after a single-use nonce challenge answered with `HMAC(HKDF(PSK, "guardedsleep relay admission v1"), "gs-relay-admit/2|nonce|role")`, closes unauthenticated sockets after 5 s, and no frame carries a room id (`signaling-relay` "Relay admission", `offline-lan`).
  - Discovery advertises nothing derived from the PSK. A fake responder cannot exhaust the discovery budget (`offline-lan` "Opaque discovery", "Discovery limits"). A discovered listener is proven by the peer, not trusted for being found.
  - Cleartext is allowed only toward RFC 1918 and ULA literals (alert outputs: also 100.64/10, link-local, and names that resolve only locally).
  - Even a LAN attacker who relays admission still faces the pairing proof and DTLS fingerprint binding. LAN signaling is treated as an untrusted relay (§7.8).
- **Residual:**
  - A rogue device on the same Wi-Fi that a parent dials can forward the baby listener's admission challenge and get admitted, because the admission MAC does not bind the address (accepted, section 7, A2).
  - A guest can tell that a GuardedSleep unit exists, on which port, and when it is active (documented in `offline-lan`).
  - The LAN port can be flooded or blocked. Unauthenticated sockets sit in their own pool with a per-source cap (IPv6 grouped by /64), the oldest is evicted, and a socket is promoted only after the relay confirmed admission. Availability falls back to supervision.
  - On a LAN with a hostile device that knows the PSK (see 3.8) the admission step alone does not help; the pin and proofs do.

### 3.4 Other app on the same phone

- **Can do:** try to read app storage, call exported components, read logs, send Intents, record audio itself.
- **Stopped by:**
  - Pairing material is encrypted under a Keystore key, never in Intents, Bundles, URLs, logs or saved UI state, and app backup is disabled (`pairing` "Encrypted storage"; AGENTS §7.2). Output secrets use their own Keystore alias and are excluded from backup (`alert-outputs` "Output secrets").
  - Release APKs contain no debug launch activity, audio-injection receiver or test hooks; a release-surface check fails the build otherwise, and compares permissions with an allow-list (`distribution`).
  - No trackers; no telemetry (§7.5; the daily pairing count of the server is built from data it already receives).
  - The log canary fails CI if the PSK appears in any log in any encoding (§7.6).
- **Residual:**
  - The pairing code (it contains the PSK) can be copied on purpose; it is marked sensitive and cleared after 60 s on Android and web, but clipboard managers and cross-device clipboard sync are outside our control.
  - Android sandbox weaknesses, a malicious accessibility service, or a root app can read the screen or the process memory. See non-goals.
  - Any app with the microphone permission can record the room independently of us.
  - Exported-component hygiene has no dedicated spec scenario; the release-surface check covers only the debug hooks and the permission list.

### 3.5 Malicious web page

Two cases: a page that attacks the hosted web client, and a page that attacks the local PC binary.

- **Can do:** script injection into the web client; cross-origin requests to `localhost`; WebSocket to the LAN port.
- **Stopped by:**
  - Web client: strict CSP with Trusted Types, no inline scripts, same-origin resources, and `connect-src` limited to its own origin and configured signaling origins; no blanket `wss:` (`web-client` "Browser security"). Pairing material is in memory only unless the user turns on "Remember this browser" (section 3.9), never in `localStorage`, `sessionStorage`, the Cache API or cookies, enforced by tests (`web-client` "Pairing material in memory only").
  - Signaling server: refuses to start in production without an origin allowlist and refuses upgrades from other origins (`signaling-relay` "Origin allowlist").
  - Local PC mode: loopback bind, `Origin` and `Host` checks on every request, a 128-bit per-run page token handed out once as a `SameSite=Strict; HttpOnly` cookie (without it the admission API, `/lan`, `/lan/candidates` and `/lan-bridge` answer 403). The LAN port rejects every request that carries an `Origin` header (`offline-lan`).
  - The bridge targets only private IP literals on the LAN port or 8789, holds no key, closes unless the target sends a valid challenge within 3 s, allows 4 sockets, and logs no address (`offline-lan`).
- **Residual:**
  - A script that runs inside our origin (a bug in our own code or a hostile browser extension) can read the in-memory PSK. CSP and Trusted Types reduce the chance, they do not remove it.
  - Another process on the PC (another OS user, or a same-user process that polls the port) can win the race for the first HTML navigation and obtain the page token. The real UI then gets 403 on every API call, which is visible. The token protects only against processes that start later; the spec wording says so. Local PC mode assumes a single-user trusted desktop.
  - Browsers throttle background tabs and may suspend audio; see [failure-model.md](failure-model.md) and `web-client` ("Background loss is reported").

### 3.6 Thief or finder of a phone

- **Locked phone:** reads nothing useful. Pairing material is Keystore-encrypted and never shown. The baby unit still opens its microphone only for the pinned parent.
- **Unlocked phone:** out of scope (section 5). There is **no in-app lock (unbuilt, DEFERRED Phase 2, ADR-001)**; the product relies on the OS screen lock.
- **Stolen baby device that keeps running:** it is a live microphone for whoever holds the phone. Forgetting the pairing on the baby device deletes its pin, but that needs the unlocked phone; from our side a thief without screen access cannot be stopped. **Residual; user advice: remote-wipe or lock via the OS.**
- **Stolen parent device:** holds the parent secret. The baby unit accepts it until the baby forgets the pairing. **Forget on the baby device deletes the pin** (`pairing` "Parent pin"). Key rotation is **unbuilt (DEFERRED Phase 2)**; the pairing lives until manual re-pair.
- **Stolen parent device and the sensitivity setting:** a pinned parent can set the threshold and hold of **its own link** on the baby device (`parent-adjusts-sensitivity`, AGENTS §9). A thief with an unlocked parent phone can therefore make that parent's alerts insensitive and blind that one link; it cannot change another parent's gate or any other baby setting (the message carries only those two fields, on a trusted, pinned link, size-bounded and rate limited). Mitigations: the risky chip stays on that parent's screen, the baby shows an "Own setting" chip per deviating parent until "Reset all parents", and forgetting the pairing on the baby deletes the parent's values. The link-loss alarm is unchanged. **Residual:** section 6.
- Multi-parent: each parent device has its own pairing with its own PSK and pin, so losing one does not expose the others (`link-supervision` "Baby hub", AGENTS §9).

### 3.6a Someone at the unlocked baby unit (S1, `baby-unit-invite`)

A person who holds the unlocked baby unit during monitoring (babysitter, older sibling), also on a phone without a screen lock, can open "Add parent device" and add a listener (accepted by the owner, `baby-unit-invite` Q8).

- **Mitigations:** the code is a QR only (no text, link or copy); it is single use, valid 5 minutes, and a burned invite ends it; the baby unit shows a check code and the new device's name and asks before it adds anything; the unit sends a 15 s alive sign while the code is in front, and leaving the front ends the invite; every connected parent device gets a name-free notice; the added device shows its add time on the row; where a screen lock exists the system unlock comes first.
- **Residual:** nobody is connected at that moment, so nobody is told until a parent connects and reads the count; the nightly count resets when the app restarts. A person who already holds the unlocked unit can also stop monitoring, which is unchanged.

### 3.7 Supply chain

- **Can do:** malicious dependency, tampered build, compromised CI or release signing, poisoned container image.
- **Stopped by:**
  - cargo-deny (advisories, AGPL-compatible licences, crates.io only), a dependency-count guard on `core`, cargo-deny bans of tokio, mio, getrandom and sockets in `core` and `relay`, `pnpm audit`, SHA-pinned Actions with `permissions: {}`, Renovate with a 3-day minimum release age and no automerge for runtime or crypto dependencies (§5.2, §7.9).
  - Release APK assertions: no trackers, expected permissions, backup exclusion, `debuggable=false` (§7.9). The direct-distribution signing key is generated offline and never kept in CI (§7.7).
  - RustCrypto only; `forbid(unsafe_code)` in the core.
- **Residual:**
  - **Unbuilt until beta (T1):** cargo-vet, SBOM, attestation, cosign, CodeQL. Releases are not yet signed with verifiable provenance.
  - Prebuilt libwebrtc (`io.github.webrtc-sdk:android`) and JNA are trusted binaries.
  - Gradle dependencies are not hash-verified yet; the owner decided to verify the two prebuilt-binary groups (webrtc-sdk, JNA) by checksum, planned for beta entry (accepted, section 7, A6).
  - A compromise of the Play account, GitHub account or the project server host defeats the controls above. There is a single maintainer and no second-person release approval. No required reviews are configured (AGENTS §8).

### 3.8 Someone who obtained the invite or the PSK

The invite is shown on the baby unit and scanned by the parent. It holds the PSK and the mailbox list.

- **Can do:** photograph the QR, shoulder-surf the code, intercept a shared code.
- **Stopped by:**
  - The invite closes once the baby has pinned the first parent, and the relay refuses a second parent (`PARENT_CAP`). The parent secret is sent only over the verified DTLS DataChannel and only while the invite is valid (`pairing`).
  - After pinning, a PSK holder cannot open the microphone path or silence escalation (`pairing` scenarios "Attacker holds the PSK" and "PSK holder poses as the baby"). Nor can it change a gate: the gate request is accepted only from a trusted, pinned link (`link-supervision` "parent-message-cannot-change-another-setting-attack").
  - Parent secret persists before it can be sent, so a restart cannot lose the pin (`pairing` "Parent secret persistence").
  - An invite whose relay host is a single label or `localhost` is accepted, because local development, tests and local PC mode need it. Signaling to it is `wss://` only and the pairing proof protects the content (accepted, section 7, A4).
- **Residual:**
  - **Window before the first parent pins:** an attacker who scans the invite first becomes the pinned parent. Mitigation is physical: QR on the baby device screen, remote pairing is **unbuilt (DEFERRED Phase 2)**. The legitimate parent then sees `baby_unrecognised` or fails to pair.

### 3.9 Someone with the browser profile, an extension or same-user malware (Remember this browser)

Applies only if the user turned on "Remember this browser" (off by default, web client only; not in local PC mode).

- **Stored:** one pairing (role, PSK, mailbox URLs, parent secret, pin end, name, last-used day) in IndexedDB `guardedsleep-remembered`, as AES-256-GCM ciphertext under a non-extractable WebCrypto key, a fresh IV per write and an AAD per record. One tab uses it (Web Lock). No auto-start after a reload: the user taps the remembered row. No expiry.
- **Can do:** anyone who can run the page in this browser profile can resume monitoring: a person with the profile, an extension at any time, same-user malware, or script injected into our origin on any visit.
- **Stopped by:** opt-in; Off, Forget, Forget all and a role change delete the whole database; an unreadable store is deleted; a transient error keeps the data and makes the switch unavailable for that page; no loopback origins.
- **Encryption buys** Safari Keychain wrapping of the key, ciphertext under casual inspection of the profile, and parity with Android. It is **not** crypto-shredding and does not protect against the attackers above, because the page can always use the key.
- **Web baby and remote gates:** a web baby is memory-only and single-parent. It takes no parent's gate request into storage: a remote change of its gate is never written, also not into the remembered record (`audio-monitoring` "web-baby-keeps-nothing-after-closing"). A web parent keeps no gate value either; it reads the baby's status.
- **Residual:** accepted for alpha by the owner on 2026-12-12 (`remember-this-browser`, D4). A shared computer or a profile other people use is the case to avoid.

## 4. Availability

A missed alarm is the worst failure, and many attackers above can cause one by simply blocking traffic. Controls are in the core, once (AGENTS §5.1):

- Bidirectional heartbeat, loss detection and escalation levels run in the core `Link`; the parent notices an unobservable baby, never the reverse (`link-supervision`, [failure-model.md](failure-model.md)).
- The core never gives up while monitoring, and recovery is a new attempt (`link-supervision`).
- Stop notices are authenticated and session-bound, so a mailbox cannot mute an alarm (3.2).
- The project server is a convenience, not a dependency: LAN listener and own relays use the same mailboxes in parallel, with no mode switch (`signaling-mailboxes`, `offline-lan`). If the server dies while monitoring is verified, monitoring continues.
- Alert outputs are copies and never delay or replace the alert (`alert-outputs` "An output never delays the alert").
- A parent's sensitivity change never counts as an alert and never acknowledges one; it cannot lengthen or cancel the link-loss alarm (`parent-adjusts-sensitivity`). A request that does not arrive within 11 s is shown as failed and changes nothing.
- Crying with pauses adds up inside the window (`alarm-on-intermittent-crying`), so a baby who cries in bursts still raises the alarm. The price is false alarms: at the defaults (5 s hold, 20 s window) background sound that is loud for a quarter of the time (about 25 % duty) alerts, where only continuous sound did before. This is the accepted trade, because a missed alarm is the worse failure; a parent can shorten the window or raise the hold. A re-report inside a running event is a short cue, never a silent drop: a silenced parent stays calm, a full alarm still rings.
- Relay limits and per-room caps bound abuse (`signaling-relay` "Resource and rate limits"). Further rate limits are an `IDEA`.

**Residual:** a denial of service on the project server, the home Wi-Fi or the parent's phone settings (battery optimisation, Do Not Disturb) still stops audio. The design goal is to make that visible quickly and loudly on the parent, not to prevent it. A sophisticated attacker who jams the home network and the parent's mobile data at once cannot be stopped.

## 5. Out of scope (non-goals)

- **Compromised operating system, rooted or bootloader-unlocked device, malicious firmware.** If the OS is hostile it has the microphone.
- **An attacker holding an unlocked phone.** No in-app lock is built (unbuilt, DEFERRED Phase 2).
- **Hardware attacks** on the Keystore or StrongBox.
- **A malicious parent or baby device that is paired by the user.** The paired peer is trusted by definition. A paired parent may blind its own link through the Sensitivity setting; it cannot affect another parent's link (section 6). A modified paired client that keeps confirming "Still with the child?" can hold "Staying with the child" and so keep the other parent device silent for noise. The hub ceilings, the question during long noise with an alert on the other parent device after 5 min without an answer, the question after 8 h (it repeats every 8 h) and "Alerts on" on the other device bound it (`one-quiet-rule`).
- **Traffic analysis** by a global network observer: call existence, duration and rough volume are visible.
- **Anonymity from the project server operator.** IP addresses and usage times reach it; users who object use "Only same Wi-Fi or my own server".
- **Third-party alert outputs.** An MQTT broker or webhook the parent configures is a third party by the parent's own decision. The payload carries no audio, names or pairing ids, but event types and times (`alert-outputs` "Payload identifies no one").
- **Video.** There is none (§9).
- **iOS, desktop apps, in-app lock, key rotation, remote pairing, application-level end-to-end encryption on top of DTLS (ADR-004, DEFERRED Phase 2).**

## 6. Residual risk summary

| Risk                                                                                 | Level  | Handled by                                                                                   |
| ------------------------------------------------------------------------------------ | ------ | -------------------------------------------------------------------------------------------- |
| Invite captured before the first parent pins                                         | Medium | Physical pairing; remote pairing unbuilt                                                     |
| Stolen parent or baby phone without OS lock                                          | Medium | OS screen lock; no in-app lock, no key rotation                                              |
| Operator sees IPs and usage times                                                    | Low    | Disclosure; off switch; no-IP-logging test                                                   |
| Network or server denial of service                                                  | Medium | Supervision and escalation; failure model                                                    |
| Single maintainer, signing and CI trust                                              | Medium | Offline signing key; SHA-pinned CI; T1 attestation planned                                   |
| In-origin script in the web client reads the PSK                                     | Low    | CSP, Trusted Types; memory-only unless remembered                                            |
| Remembered browser pairing resumed by a profile user, extension or same-user malware | Medium | Opt-in, off by default; one pairing; Forget; no auto-start; see 3.9                          |
| Alert output destination on the internet                                             | Low    | Off by default; TLS; parent confirms warning                                                 |
| A calm parent is protected only by its own sensitivity setting                       | Medium | Risky chip, "Own setting" chips, own-setting statement, "nobody else was alerted"; see below |

Since `parent-adjusts-sensitivity` a parent device sets the threshold and hold of its own link. No parent can make another deaf. The residual is that a calm parent gets no alert for quiet crying that wakes a sensitive one, and a stolen unlocked parent phone can blind its own link (3.6). The owner accepted this on 2026-12-13, with these mitigations:

- the parent screen states "This device alerts at its own setting" and names the other parent's relation (more, same or less sensitive), never values or names;
- a risky value keeps a persistent chip on the parent's own screen, also after an app restart;
- the acknowledgement result says "nobody else was alerted" when only this parent's gate opened;
- the baby device keeps an "Own setting" chip per deviating parent and a line for the last change, until "Reset all parents";
- the change is rate limited, never an alert, and the link-loss alarm is untouched.

A parent without the manager permission (`parent-manager-role`) may change its own gate: a deliberate exception, because the setting touches only that parent's own link (owner, 2026-12-13).

## 7. Accepted risks

Decisions that leave a known weakness in place. Each has a reason; the review report holds the finding ids.

| ID  | Risk                                                                                                                                                                                                                                                 | Why it is accepted                                                                                                                                                            | Review id    |
| --- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------ |
| A1  | The web client's browser WebSocket buffers a whole message before the app can check its size, so a rogue relay or LAN candidate makes one browser tab hold as many bytes as it sends. (The Android client is bounded by a receive byte budget, C19.) | The browser offers no hook below the message; the effect is one tab's memory, not the Android monitoring service. Owner decision 2026-12-12.                                  | C19 residual |
| A2  | LAN admission can be relayed by a rogue device on the same Wi-Fi that a parent dials. Effect: loud link loss for that parent; no eavesdropping, the rogue fails the pairing proof.                                                                   | Owner accepted 2026-12-11. A stronger MAC (`gs-relay-admit/3`, binding the dialed address) is an `IDEA`.                                                                      | C21          |
| A3  | A spoofed STUN source can drain a victim address's STUN budget.                                                                                                                                                                                      | UDP source spoofing is inherent; the impact is slower NAT discovery for that address only.                                                                                    | C16          |
| A4  | Invites accept `localhost` and single-label relay hosts.                                                                                                                                                                                             | Needed by local development, tests and local PC mode; the pairing proof protects the content.                                                                                 | C7           |
| A5  | The log canary covers the PSK only, not TURN passwords, seeds or split values.                                                                                                                                                                       | Real log surface is tiny and logs redact secrets; extending the canary is a later test improvement.                                                                           | C17          |
| A6  | No Gradle dependency verification for the whole build.                                                                                                                                                                                               | Owner decided checksums for webrtc-sdk and JNA only, `PLANNED` for beta entry. Renovate would regenerate hashes in the same PR, so human review of that PR stays the control. | C12          |
| A7  | The WASM core returns the derived admission key to JavaScript.                                                                                                                                                                                       | Documented; the key is a bearer secret in the page's memory, the same trust boundary as the PSK in memory.                                                                    | R5-8         |
| A8  | No independent human security audit.                                                                                                                                                                                                                 | The alpha review used agents only. A human audit is an `IDEA` in the backlog.                                                                                                 | report       |
| A9  | A parent can set its own alerts insensitive (also a thief with an unlocked parent phone); the other parent is not told in values.                                                                                                                    | Per-parent gates keep one parent from blinding another; the mitigations in section 6 apply. Owner decision 2026-12-13 (`parent-adjusts-sensitivity`).                         | S-I5         |

## 8. Keeping this file honest

- Each mitigation names a spec or a §7 rule. If the spec changes, update here in the same PR (`chore(docs): sync`).
- New data flows (a new third party, a new listener, telemetry) need an OpenSpec change first; add a row to section 2 and an attacker entry when it lands.
- Vulnerabilities are reported privately as described in [`SECURITY.md`](../../SECURITY.md).
- Review history: [security review of the alpha](../reviews/security-review-alpha.md).
