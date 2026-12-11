# Backlog

Everything that is not current behaviour: decided work not started yet, ideas, deferred and rejected items. Current behaviour lives in [`openspec/specs/`](../openspec/specs/); work in progress lives in `openspec/changes/`.

- **STATUS tags:** `PLANNED` (decided, not started; has a target), `IDEA` (captured, not evaluated; no target unless the owner sets one), `DEFERRED` (reason + target phase), `REJECTED` (reason; never deleted).
- **Picking an item up:** start an OpenSpec change (`/openspec-propose <change-id>`), link the item from its proposal, and delete the item here in the same commit.
- **New ideas** go here as `IDEA`, under the matching capability.
- **Origin:** most items came from the former feature docs and ADRs when they were migrated to OpenSpec (2026-10-22, see the [decision archive](../openspec/changes/archive/README.md)). Agent guardrails for off-limits features stay in `AGENTS.md` §9.

## In progress (WIP limit, AGENTS.md §6)

Owner, 2026-12-08: `alpha-connection-model`, `quiet-link-no-rtp` and `add-android-release` (the T0 release path); `add-offline-lan` and `speed-up-ci` were archived 2026-12-08. Changes with only a few tasks left may be finished and archived; every other open change waits until one of the three is archived. `add-watch-and-assistive-alerts` was finished and archived 2026-12-08 on the owner's request. Owner request, 2026-12-08: `manage-saved-connections` (archived 2026-12-09), then `baby-hub-five-parents` and `simplify-navigation`, in series. Update 2026-12-10: `quiet-link-no-rtp` archived 2026-12-10; the WIP is now `alpha-connection-model`, `add-android-release` and `baby-hub-five-parents` (owner series, followed by `simplify-navigation`). Later 2026-12-10: `simplify-navigation` is built on a branch stacked on `baby-hub-five-parents`; owner, 2026-12-11: archived 2026-12-11 ahead of `alpha-connection-model` (task 8.3 aligned the shared settings requirement). `baby-hub-five-parents` archived 2026-12-11 (gate 9.2 green, PR #277). Owner exception, 2026-12-10: `talk-then-listen` (no talk cooldown, 60 s after-talk listening that does not acknowledge, a pause closes the gentle window) ran in addition to the three and was archived 2026-12-11. Owner request, 2026-12-11: `monitor-over-lock-screen` (the normal monitor over the lock screen without names; Pause and talk without an unlock) takes the third place next to `alpha-connection-model` and `add-android-release`. `alpha-connection-model` was archived 2026-12-11 (owner decision of the same day, project server on in release builds); the WIP is now `add-android-release` and `monitor-over-lock-screen`.

## Planned

### libwebrtc CVE decision by 2026-11-19

`PLANNED` (deadline 2026-11-19, owner: project owner) Chrome 156 (156.0.8078.47, 2026-10-20) fixed **CVE-2026-113303**, a critical memory corruption in WebRTC (Chrome Releases post and NVD agree; the subcomponent is not public, so whether our audio/DTLS/SRTP/SCTP/ICE/SDP path is affected is unknown). `io.github.webrtc-sdk:android` 150.7871.01 (2026-08-31) predates it, and the vendor has published nothing newer. Per the libwebrtc patch policy (dev-toolchain spec; check recorded in the `swap-webrtc-sdk` design, which moves to `openspec/changes/archive/` on archive): if no vendor build carries the fix by 2026-11-19, propose a change that switches vendor, patch-builds libwebrtc, or disables the affected feature.

The adoption check (2026-10-22) covered M151–M156: no other critical or exploited WebRTC CVE, so no earlier deadline applies. Seven High WebRTC fixes from M152–M156 are also missing from 150.7871.01; they do not trigger the policy but should weigh in the decision.

**CVE watch log** (monthly, `docs/ci-gates.md`): record each check here as one line (date, Chrome stable version, new critical/exploited WebRTC CVEs with fix date + 30 days, newest webrtc-sdk release).

- 2026-10-22: Chrome 156.0.8078.47; new trigger CVE-2026-113303 (due 2026-11-19); webrtc-sdk 150.7871.01.

### Security audit before alpha

`PLANNED` — target: before the first `android-v*` alpha tag (owner, 2026-10-21; ADR-004 amendment).

A deep security audit of everything an attacker on the network, the relay or a nearby device can reach: pairing proof and PSK-derived room id, fingerprint parsing and the DTLS cross-check, relay admission, signaling validation and the parsers, key storage (Keystore/StrongBox, web memory-only), the LAN listener rules, the log canary, and the release APK surface. Open: who performs it (independent reviewer or agent-based review roles) and how findings gate the tag. Known gap to include: the Android client uses public STUN by default without telling the user who sees the IP address (AGENTS.md §7.1); fixed by `add-rust-signaling-server`. Also include the public project server (`alpha-connection-model`, 2026-11-02): the TURN credential issuer, the `ice` parsing and host binding in the core, the coturn profile (denied peers, quotas) and the `docker/public-server/` stack.

### Baby-unit self-tests

`PLANNED` — target: detailed design after wave 3 (owner, 2026-10-21; amends ADR-010).

Trust the baby unit because the fundamentals keep working, not because of a hardware minimum:

- A gentle warning during the first few uses that an old phone is fine as long as these checks keep passing.
- Regular self-tests on the baby unit: the microphone still receives sound and is not disabled or muted (the core already reports `mic_silent` after 30 s without audio), the link and signaling work, battery and charging state where available.
- A safe alert on the parent for any potential issue; the parent checks manually and decides whether a phone is too old.
- Battery safety copy stays (ADR-010 Decision 3).

Design as an OpenSpec change touching `audio-monitoring` and `parent-alerts`.

### Detection quality at the baby unit

`PLANNED` — target: after [`rework-noise-alerting`](../openspec/changes/archive/2026-12-06-rework-noise-alerting/proposal.md) (owner, 2026-12-04; archived 2026-12-06). The start volume of the alert in a loud room is handled separately by [`adapt-alert-volume-to-surroundings`](../openspec/changes/archive/2026-12-09-adapt-alert-volume-to-surroundings/proposal.md). Sensitivity correction (a higher or adaptive threshold for loud rooms) and filtering of steady background noise (a fan, a TV), so that an alert means that the baby is awake as reliably as possible. The app still detects loudness only and never names a cause. Constant loud noise is a detection problem, not an alert-display problem; it is therefore not solved in the alert screen. Separate OpenSpec change touching `audio-monitoring`.

### Alert audio routing UX

`PLANNED` — target: after wave 3 (owner, 2026-10-21; ADR-011).

ADR-011 is decided as the baseline. Re-evaluate speaker or headphone routing, call interruption and the volume settings with real users on the native app, to make sure the experience is good. Decided in ADR-011 but not built yet: the "Speaker + default device" dual route, a minimum gain during alerts, and automatic resume of alert or listen audio after a phone call with a banner if resume fails (ADR-018 T2).

### Connection model re-evaluation

`PLANNED` — target: after wave 3 (owner, 2026-10-21; ADR-012).

The goals of ADR-012 are fixed. During waves 1–3 the current logic stays as implemented. Afterwards, reconsider the state machine, path ranking and live handoff (ADR-012 §1, §2, §4) on the new base: the native app, the Rust `Link` (`link-supervision`) and the Rust relay, and fold the result into `link-supervision` and `offline-lan`.

### Connection-status UI review

`PLANNED` — target: after the rework (owner, 2026-10-21; ADR-013).

Concept and goals of ADR-013 are decided. The UX review of the ambient bar, the copy and the baby-side indicator is picked up by [`redesign-calm-ui`](../openspec/changes/redesign-calm-ui/proposal.md) (2026-11-14); what remains here is onboarding on indicator loss and the items below. Decided but not built yet: the network-mode banner ("Now on mobile data", "Local — no data leaves your network") with a "Show connection details" setting (ADR-013 §4, ADR-018 T2); indicator-loss training in onboarding with the same components as in reality, followed by the test alert, and a reminder once per 30 days (ADR-013 §5, ADR-018 onboarding); a quality indicator with good/medium/poor (built: only a "weak connection" chip); a user-facing diagnostics view for technical details.

### Alpha exit criteria

`PLANNED` — target: before hardware tests (ADR-018 §5). Measured in the emulator gate and host simulation: noise → parent alert ≤ 2 s; outage ≤ 30 s → no level 2; outage ≥ 60 s → level 2 within 62 s of last contact and `link_restored` afterwards; one-tap start of a saved pairing → connected ≤ 15 s; wrong key and reflection attack rejected; automated baby-silence checks green (Android and web baby); role reviews (UX with screenshots, Security, Critical Reviewer) without open CRITICAL findings; hardware checklist written (`docs/contributing/alpha-hardware-test.md`). The first hardware round is a real-device smoke test (pairing, overnight foreground service, Wi-Fi flap, link-lost alarm).

## Manual tests (owner, on device)

Checks that need a human and real hardware. They do not block an archive; tick or delete an entry once done.

- `PLANNED` Connection alarm tone audibility (from `add-connection-alarm-tone`): on at least one Android phone, set the alarm volume to mid, put the phone on its speaker, and play each of the five tones (Classic, Low, Beacon, Rising, Chime) from Settings › Alerts › Connection alarm tone, both the preview and the test. Judge: each alarm tone is clearly audible from across a room and wakes you from a doze, the soft tone is noticeable but not startling, and Low stays audible when you hear high tones poorly. Repeat on a second, small-speaker phone if available; a tone that fails goes back to the recipe table in the change's design (400–1 200 Hz fundamentals, alarm peak ≥ 0.70).
- `PLANNED` Quick Settings tile (from `add-quick-settings-tile` task 2.2, archived): on the emulator or a phone, add the "Pause" tile, check that it shows the parent session state and that a tap pauses noise alerts for 10 minutes (and on the lock screen asks to unlock first).
- `PLANNED` Talk-back device spike (from `add-talk-back` task 2.1, archived; design §7 of that change): (a)–(c) are covered by the entry "Talk-back audible on real phones" below (from `alpha-field-test-feedback` task 7.2). Still open: (d) a connected Bluetooth headset, (e) whether the baby's playout runs outside a talk with an idle receiving line, its battery cost over 8 h and whether gate levels shift while playout runs, (f) the playback check's level rise for the chime at each volume level, with and without Bluetooth, with current and raw capture, to tune `TALK_HEARD_MIN_DB` and the chime's audible floor. Record results in the archived design §7 or a follow-up change.
- `PLANNED` Dev F-Droid repository in clients (from `add-dev-fdroid-repo` tasks 4.3 and 5.4, archived): add `https://ditschi.github.io/GuardedSleep/fdroid/dev/repo` in Neo Store, install "GuardedSleep Dev" and pair; after the next `main` build check that Neo Store offers the update, the pairing survives, the listing shows the dev icon and the "What's new" text, and the previous build keeps its text; add the repository in Obtainium and check it shows the same version; check that the themed icon shows the dev badge. (Server side checked 2026-12-07: the index lists the icon and `whatsNew` on all three kept builds.)
- `PLANNED` Alert start volume calibration (from `adapt-alert-volume-to-surroundings` task 11.2, archived 2026-12-09): on two Android parent phones, check that the measured start band matches the room (quiet bedroom → quiet, kitchen with the tap running at 1 m → normal, TV or music at party level → loud), three test alerts per room 60 s apart; a band off on both phones moves `BAND_EDGES` and its vectors in a light-track PR. Procedure: [alpha hardware test S-ambient-calibration](contributing/alpha-hardware-test.md#5c-round-7--calibration-and-field-checks-of-archived-changes); record in the archived design "Calibration". Target: before alpha ships.
- `PLANNED` Default noise threshold (from `alpha-field-test-feedback` task 7.1, archived 2026-12-09): on the owner's baby phone with raw capture, record the levels of a quiet room, talking at the table at about 2 m, a crying recording at 1 m and a TV; pass: the default fires on talking at 2 m and on crying and never in the quiet room. Record the numbers in the archived design §3 and change the provisional −36 dBFS (0.016) in `UiContract.kt` and `apps/web/src/lib/contract/models.ts` in a light-track PR. Procedure: [S-noise-threshold](contributing/alpha-hardware-test.md#5c-round-7--calibration-and-field-checks-of-archived-changes). Target: before alpha ships.
- `PLANNED` Talk-back audible on real phones (from `alpha-field-test-feedback` task 7.2, archived 2026-12-09; covers `add-talk-back` task 2.1 a–c): two Android phones (`just install-android`), no headset, talk-back volume 50 %; pass: the voice is audible across the room, the logs show `talk_route` = speaker, the target alarm index and an unreduced gain; repeat with the baby's ringer off and with the app's DND rule active. Record in the archived designs (`alpha-field-test-feedback` §4, `add-talk-back` §7). Procedure: [S-talk-audible](contributing/alpha-hardware-test.md#5c-round-7--calibration-and-field-checks-of-archived-changes).
- `PLANNED` Field-test re-run (from `alpha-field-test-feedback` task 7.3, archived 2026-12-09): owner, two Android phones, one night setup. Pass per item: first-start permissions asked once and no later prompt; device check shows the plain internet line with hosts only in Details; test alert shows "Test alert received" and no "Sound detected"; one baby battery indicator; "OK, stop here too" after a deliberate baby stop returns the parent to Home; QR code stays dim until "Make code brighter"; the baby refuses to show a code or start without the microphone; the stop confirmation has two equal buttons; after a parent stop the baby says it keeps listening and waits, and reconnects without baby input. Procedure: [S-field-rerun](contributing/alpha-hardware-test.md#5c-round-7--calibration-and-field-checks-of-archived-changes).
- `PLANNED` Headphones and the alert output (from `alpha-field-test-feedback` task 7.4, archived 2026-12-09): parent phone with Bluetooth headphones, then wired; run the test alert and let a connection alarm start (switch the baby off), once with "System default" and once with "Always on the phone speaker". Record per case whether the sound comes from the speaker, the headphones or both (alert tones and the room sound separately) and whether the readiness item "Alerts will play in your headphones" appears. Pass: with "Always on the phone speaker" the alert tones and the connection alarm are heard from the speaker. Record in the archived design §7 and decide whether the headphones item stays a warning with a fix or becomes a hint. Procedure: [S-headphones-route](contributing/alpha-hardware-test.md#5c-round-7--calibration-and-field-checks-of-archived-changes).
- `PLANNED` Capture while detached on a real phone (from `quiet-link-no-rtp` task 2.1, archived 2026-12-10; the emulator half passed in CI gate run 48352401500): on one real Android baby phone in a quiet room, start the baby, let it stay quiet (track detached) for 60 s and count the record buffers (`scripts/poc/capture-detached.sh`, `mic_buffers` in the log). Pass: `mic_buffers` keeps growing for the whole 60 s and no RTP packets leave the baby; then a noise alert still fires. Record in the archived design §0. Procedure: [S-capture-detached](contributing/alpha-hardware-test.md#5c-round-7--calibration-and-field-checks-of-archived-changes).
- `PLANNED` Opus listening test (from `quiet-link-no-rtp` task 6.1, archived 2026-12-10): record crying, babbling, coughing, rustling and white noise and play them through the baby at 16, 24 and 32 kbit/s. Pass: the owner confirms 24 kbit/s is good enough for every kind of sound (else name the rate); decide on the audio quality setting (the existing `IDEA`). Procedure: [S-opus-listening](contributing/alpha-hardware-test.md#5c-round-7--calibration-and-field-checks-of-archived-changes).
- `PLANNED` Noise threshold with raw capture on two devices (from `quiet-link-no-rtp` task 6.2, archived 2026-12-10; related to the default noise threshold entry above): on at least two Android baby phones with raw capture, check the default threshold, including noise after an hour of quiet. Pass: talking at 2 m and crying fire an alert on both phones, also after the quiet hour, and the quiet room never does. Procedure: [S-noise-quiet-hour](contributing/alpha-hardware-test.md#5c-round-7--calibration-and-field-checks-of-archived-changes).
- `PLANNED` Mobile-data round (from `quiet-link-no-rtp` task 6.3, archived 2026-12-10): baby on Wi-Fi, parent on mobile data, then both on a congested cell, 2 h. Pass: the NAT binding stays alive by ICE consent only (no extra reconnects), the 15 s liveness gives no extra reconnects, and the slow chip appears with its cause when the cell is congested and goes away when it recovers. Procedure: [S-mobile-data](contributing/alpha-hardware-test.md#5c-round-7--calibration-and-field-checks-of-archived-changes).
- `PLANNED` Live log search after a relayed test call (from `alpha-connection-model` task 10.3, moved here by the owner 2026-12-11; target: before alpha ships): with one phone on mobile data and one on Wi-Fi against the project server, repeat the test call until the connection path line says "relayed through the server". Then search `docker logs` of every container on the Contabo host (Traefik, signaling, web, coturn) and the kernel and system journals (`journalctl -k`, `journalctl`) for the test client's address (IPv4 and IPv6). Pass: no line contains it. Background: the 2026-12-10 call produced 0 log lines (coturn logs to /dev/null, Traefik runs at `log.level: FATAL`, signaling writes nothing), so no call can log an address; the search confirms that for a relayed call.
- `PLANNED` libwebrtc SDP sizes (from `alpha-connection-model` task 5.3, moved here 2026-12-10; cannot run in JVM tests): on one Android baby phone and one Android parent phone (`just install-android`, debug build), pair over the project server or a local server and log the byte length of each sealed signaling message (offer, answer, candidates) for a real libwebrtc call, once on Wi-Fi with all candidate types and once with TURN configured. Pass: the largest message stays below the 4,026-byte message limit of the Description class (Chrome 152 reference: the offer is 1,940 bytes without and 2,460 with candidates, `crates/guardedsleep-core/tests/link_pair/handshake.rs`), and an oversized seal shows the visible `signal_oversized` status. Record the sizes in the `alpha-connection-model` design or archived notes. Procedure: [S-sdp-size](contributing/alpha-hardware-test.md#5c-round-7--calibration-and-field-checks-of-archived-changes).
- `PLANNED` Sound classifier phone bench (from `spike-sound-classification` task 9.1, archived): cross-build `sound-lab bench` for aarch64-linux-android in the build image, add a `just sound-bench` recipe that pushes it with the winner model to every adb device (SKIPPED without a device), and record latency (p50/p95 per 10 s), peak RSS, device model and Android version in the spike's `results/bench.md`. Target: before any decision to take sound classification beyond the dev-build spike.

## By capability

### pairing

- `IDEA` Redact the PSK in `Debug` for `LinkConfig`/`SessionConfig` and in the Kotlin `toString` of the generated config types (AGENTS.md §7.2; found in the `add-core-facades` security review). Candidate for the pre-alpha security audit.
- `REJECTED` Swipe-to-delete or long press on a saved connection: invisible to TalkBack, easy to trigger by accident and a second path next to the trash button (`manage-saved-connections`, owner 2026-12-06).
- `REJECTED` Automatic deletion of a connection after 90 days without use: it would remove seasonal connections such as the grandparents', and an unattended baby device cannot show the warning (`manage-saved-connections`).
- `IDEA` Sealed "forgotten" notice: when one side forgets a connection it tells the other through a sealed envelope; the baby device then forgets automatically, the parent device only marks the connection as forgotten (`manage-saved-connections` "Discarded alternatives").
- `IDEA` The baby device flags an unfamiliar or long-unused parent device that takes one of the two places, for example on the unlocked baby screen (`baby-hub-five-parents`).
- `IDEA` A detail page per saved connection (name, last used, mailboxes, forget).
- `IDEA` A star toggle on the row instead of the ⋮ menu item "Connect automatically".
- `IDEA` A "Not used since …" hint on connections unused for a long time, as the gentle form of the rejected automatic deletion.
- `IDEA` Web parent: name the connection after the baby device's own name (`baby_connected` event, carried at the first verification since `manage-saved-connections`); today the browser shows the default name until the user renames it.

- `DEFERRED` (Phase 2) Failover of alerts to another parent when one stops responding (failure model F-1a). Multi-parent itself is decided: up to 5 saved parent pairings per baby, 2 connected at once (`multi-parent-pairings`, `manage-saved-connections`, `baby-hub-five-parents`; owner 2026-12-06).
- `DEFERRED` (Phase 2) Remote revocation of a device with re-keying, so a lost or stolen device cannot reconnect (failure model F-7).
- `DEFERRED` (Phase 2) In-app App-Lock (PIN or biometrics); the MVP relies on the OS screen lock (ADR-001).
- `DEFERRED` (Phase 2) Application-level end-to-end layer with HKDF-derived keys on top of DTLS (ADR-004 §3).
- `DEFERRED` (Phase 2) Remote pairing by invite code; the MVP requires a physical QR scan.
- `IDEA` Babysitter mode: a time-limited invite (6–24 h) whose pairing expires without manual revocation.
- `IDEA` Join notification to all paired devices; with more than two devices a second device confirms the join; audit log of joins and leaves.
- `IDEA` Key rotation of the pairing key (e.g. every 30 days), distinct from re-keying after revocation; `DEFERRED` per AGENTS.md §9.
- `IDEA` Forward secrecy with an ephemeral Diffie-Hellman exchange per connection.
- `IDEA` Emoji fingerprint shown on both units for an optional visual check (ADR-018 T2).
- `IDEA` Post-pairing key change so a shared code is single-use; then a Web Share action for the invite.
- `IDEA` Carry the TURN entry (address, user name, password) in the QR invite, so the user enters it on one device only; needs a v3 invite extension in the core and both bindings (discarded in `add-turn-credentials` while `alpha-connection-model` reworks pairing).

### signaling-relay

- `IDEA` Open minor items from the `add-rust-signaling-server` reviews: constant-time compare and zeroize of the admission key in the server (security MINOR-5), make `DeterministicEntropy` test-only (MINOR-8), architect M-1, M-6, M-7. Candidates for the pre-alpha security audit.

- `PLANNED` (T1) Trivy image scanning (ADR-020 §6), and a Caddy variant of the self-hosting bundle for users without Traefik. (The HMAC TURN credentials, the server + TURN compose bundle and the project-hosted default instance were picked up by `alpha-connection-model`, owner 2026-11-02.)
- `IDEA` A second project instance (for example on the owner's Oracle host) as a second `r:` entry in the default invite, so one server outage no longer stops internet recovery; decide for beta with the alpha's uptime data (`alpha-connection-model` design §3).
- `IDEA` `turns:` on port 443 through Traefik's TCP router with SNI or ALPN routing, for networks that allow only HTTPS; the alpha offers `turns:` on 5349.
- `IDEA` An optional, user-entered Nostr relay as a mailbox kind (Advanced), only if the single project server proves a problem; would need a new change, a security review and the removed codec back (`alpha-connection-model` "Discarded alternatives"). The curated public relay set stays `REJECTED`.
- `IDEA` Signaling rate limits beyond ADR-020 §6 (per room, per message; reverse proxy or in-process; mobile IP churn). Design first.
- `IDEA` Refuse legacy v2 rooms on the public server (`SIGNALING_ACCEPT_V2=0`) once the last v2 client is gone: v2 room ids are not HKDF-derived and can be squatted (review of `add-rust-signaling-server`). Key IPv6 rate limits by /64 prefix instead of the /128 address.
- `REJECTED` Signaling-free VPN mode (Tailscale/Headscale treated like LAN): cleartext signaling toward 100.64/10 is refused (ADR-021 §1); VPN works transparently through the normal relay (owner, 2026-10-21).

### audio-monitoring

- `IDEA` Close the `baby_trusted` hole: when a link becomes trusted the baby sends its status before the platform has reported one, so a native baby can briefly look like a web client to the parent (no ringer, Do Not Disturb or access reported). Found by the review of `complete-scenarios-audio-monitoring` (2026-12-06); that change guards only the answer to silence requests. A separate change decides the fix (for example no status until the first platform status).
- `IDEA` Talk-back in full duplex (a call), left out of `add-talk-back`: needs echo cancellation against the raw capture of the noise gate.
- `IDEA` Talk-back to several baby devices at once (a parent with two children), left out of `add-talk-back`.
- `IDEA` "Tap to talk" as an accessibility setting for talk-back (tap starts, tap or the 30 s limit stops), not chosen by the owner on 2026-11-11 because accidental taps make sound in the baby room.
- `IDEA` (Phase 3+) Sound categorisation in the product: let a classifier hold back or label noise alerts (crying, adult speech, music, doors). The measuring part is picked up by the dev-build spike `spike-sound-classification` (owner 2026-12-05: Rust `tract`, shadow mode, never changes an alert); this item is the product decision that follows from its numbers, under the wording rule of 2026-12-04 (the app names no cause). Risks: missed cries, TV, pets, appliances. Owner direction (2026-12-05): alert when a child sound is detected **or the classifier is unsure**; hold back only when the noise is probably TV, adults, music or a door. Draft policy to measure: score every frame while the gate is loud; any child-like frame or a child share in a sliding window means alert; hold back only after several confidently non-child frames and keep re-checking during the held-back noise, so a baby who starts crying later inside TV or party noise still alerts on time; a deadline (no verdict by the end of the hold time means alert), an escalation for long loud periods, and fail-safe on any model problem. The decision is a sans-IO state machine in the core; the measurements are task 12 of the spike.
- `IDEA` Timed-talk accessibility action "Talk for up to 30 s" (an Android custom action and a web button, with a visible Stop), from `redesign-calm-ui` design §15: reachable only through the screen reader's actions menu, so accidental use is unlikely, but it is a talk without a hold; the owner kept it out of the alpha on 2026-12-05.
- `IDEA` (Phase 3+) Community data contribution for model training; privacy and legal questions first.
- `IDEA` Several alert levels (soft alert at a low threshold, urgent alert at a high one).
- `IDEA` Roaming cost warning when the internet path is first used on cellular data while roaming (communication.md "MVP", ADR-018 T2; not built).
- `IDEA` Session data estimate (heartbeat, silence frames, listen bursts) and, later, an optional per-session data ceiling that keeps the safety path.
- `IDEA` Audio quality setting on the parent (Data saver / Standard / Clear) and its data info sheet; show the audio delay in the parent UI. Measured levels (`quiet-link-no-rtp` design §3, Opus mono wideband, 60 ms packets, one relayed leg): Data saver 16 kbit/s, about 20 kbit/s on the wire, about 9 MB per hour of audio, about 6 MB per typical night; Standard (alpha default) 24 kbit/s, about 26 kbit/s, 12 MB, 7 MB; Clear 32 kbit/s, about 34 kbit/s (estimate), 15 MB, 8 MB. The parent's value would decide, because the receiver's SDP binds the sender; waits for the listening test (task 6.1 of that change).
- `IDEA` Pre-roll: send the last seconds before the noise gate opened, so the parent hears the start of a cry (`quiet-link-no-rtp`).
- `IDEA` Periodic short audio probe as an end-to-end check of the audio pipeline while the room is quiet (`quiet-link-no-rtp`, discarded as the quality source).
- `IDEA` Optional steady-noise reduction for listening (a fan, a white-noise machine), after the listening test; capture stays raw for the noise gate. Detection filtering is the `PLANNED` item above.
- `IDEA` Nightlight mode on the baby unit (very dim warm glow), only if it cannot wake the child.
- `IDEA` Temperature and humidity display when the baby phone has such sensors.

### parent-alerts

- `DEFERRED` (Phase 2) With multi-parent: failover banner and escalation to another parent when the primary parent stops acknowledging heartbeats.
- `IDEA` Name the claiming parent in the other phone's "going to the child" line (the spec allows the pairing name; today it reads "The other parent device"). Needs a protocol field in `noise_acked_elsewhere`, which carries only the event id and time; open owner question from `multi-parent-pairings` (2026-12-07).
- `IDEA` Configurable alert behaviour beyond the built chain (which combination of sound, vibration and screen per alert type), vibration strength or pattern, and a cool-down between repeated alerts. Built (`add-connection-alarm-tone`): the choice of the connection alarm tone; open here: a separate noise-alert sound, per-alert-type choice of sound, vibration pattern and cool-down.
- `IDEA` Connection-context alert policy: full alert chain on unmetered Wi-Fi, a lighter chain on metered or cellular data.
- `IDEA` Opt-out of the Do Not Disturb override with a clear warning that alerts will be silent when the phone is muted.
- `IDEA` Change the baby unit's sensitivity remotely from the parent (ADR-018 T2).
- `IDEA` Re-prompt the test alert after an app update and before the first use on mobile data (alpha-ux-flows §3.9; built: readiness warns after 30 days).
- `IDEA` Louder reminders while the connection alert is at the "Your phone is vibrating" stage (from 1 min), for parents who are hard of hearing or sleep deeply; today that stage repeats vibration and a soft tone every 10 s until the loud alarm at 3 min. Left out of `redesign-calm-ui` (owner, 2026-11-14) because it changes alert behaviour, not presentation.
- `IDEA` "Turn sound back on now" on the acknowledged connection alert: end an "I'm checking" acknowledgment early. Needs a new core input next to `acknowledge_alarm`; left out of `redesign-calm-ui` (mockup frame 26).
- `IDEA` From the `redesign-calm-ui` reviews (2026-11-14), not in the specs: a 1-hour option for pausing noise alerts, and resetting "Vibrate only" to "Sound" the next morning.
- `IDEA` Pre-warning before a pause ends (a short buzz or a banner line about 30 s before the end), from the `rework-noise-alerting` reviews (2026-12-04); owner to decide.
- `IDEA` Named custom alert profiles (for example "Party", "Home") with a quick switch between them; left out of `rework-noise-alerting`, which ships five presets and one "Custom" setting (owner, 2026-12-04).
- `IDEA` Touching the alert screen ducks the live audio, as feedback when the parent walks into the nursery (the speaker would otherwise howl); from the `rework-noise-alerting` persona walk-through (2026-12-04).
- `IDEA` Noise event tracking (2-minute quiet rule, snooze-end restart) once in the core and reported to the platforms; today the core keeps its own copy for the escalation timer (`add-discreet-alert-profile` design.md).
- `IDEA` What the test alert answer does: "Yes" counts the test as passed; "No" leads to the readiness checks (alarm volume, Do Not Disturb, headphones). Today `LinkController.reportTestResult` is an explicit no-op (found by `ui-journey-tests`, 2026-11-14); owner to decide.
- `IDEA` Settings → "Test alert" while not monitoring: show "Connect to the baby device first" instead of doing nothing (today the probe sheet appears later, when monitoring starts; found by `ui-journey-tests`, 2026-11-14); owner to decide.

- `IDEA` Smart home outputs from the web client (`add-local-alert-outputs` builds them on Android only; a browser has no raw TCP for MQTT and an HTTPS page cannot post to a cleartext LAN webhook, so it needs its own design).
- `IDEA` Inbound smart home commands (for example start a pause or acknowledge an alert from Home Assistant). Out of scope for `add-local-alert-outputs`, which sends copies only; an inbound path touches the alert chain and needs its own security review.
- `IDEA` Named cloud services as output destinations (presets for a push service or a hosted automation tool). Today any internet destination is the parent's own entry, over TLS after a warning (AGENTS.md §7.1 exception).
- `IDEA` Wear OS app with a "parent device lost" alarm, so the wrist also alerts when the parent phone itself fails or leaves range; out of scope for `add-watch-and-assistive-alerts`, which only makes the phone's notifications reach a watch (owner, 2026-12-05).
- `IDEA` Voice control of Pause (for parents with motor limits; accessibility analysis of `add-watch-and-assistive-alerts`), if asked for.
- `IDEA` Make the Kotlin level meter (`meterFraction` in `UiContract.kt`) delegate to the core's `meter_level`, so the meter and the output payload share one mapping. Both use the same -60 to -10 dBFS scale today; the delegation needs a design decision because `ui-contract` must not depend on `core-bindings` (from `add-local-alert-outputs` task 0.3, 2026-12-08).

### device-setup

- `DEFERRED` Auto-resume baby monitoring after a reboot: Android 14+ does not let a microphone foreground service start from the background (ADR-017 §9, ADR-018); "baby phone reboots overnight" stays a must-pass hardware scenario where the parent reaches level 2. `IDEA` (Phase 2) the same for the parent, more conservative.
- `IDEA` Tell the parent when the baby kiosk is unlocked ("Baby unit was unlocked"); with multi-parent, show "Add device" on the baby unit only after kiosk unlock and confirmation.
- `IDEA` Move the baby device-check rules into the Rust core as one pure facts → result function (missing facts are skipped), exposed through `ffi` and `wasm`, with vectors, and with the result types generated for the web. Decided 2026-11-14: not now. The rules stay in Kotlin (`DeviceCheckRules`, PR #60). The check is a one-shot advisory before monitoring starts. It never blocks monitoring, raises no alarm and changes no link or alert behaviour, so it is not safety logic in the AGENTS.md §5.1 sense. There is also only one implementation so far, and moving it now would add binding surface, three API snapshots, vectors and a mapping layer without any parity gain. Where the check overlaps with something the core owns (`mic_silent`, mailbox reachability), the core's definition wins and the check stays advisory. Pick this up as soon as any of these happens: the web baby device check is built (see `web-client`); the baby-unit self-tests (Planned) let these findings drive parent alerts; or a parent shows device-check results. When moving, align the check's silence rule (RMS < 0.0002 over a 1.5 s sample) with the core's live `mic_silent` rule (exact zero for 30 s). Rejected alternative: keeping two copies of the rules, one in Kotlin and one in TypeScript.
- `IDEA` OEM check: count heartbeats for about 30 minutes after battery-optimisation setup and warn if the OS seems to kill the app (ADR-018 T2 "30-minute heartbeat self-check").
- `IDEA` Estimated remaining runtime of the baby unit on the parent; tune screen-off and CPU throttling on the baby unit.
- `IDEA` Several baby units (one per child or room) with one parent app switching between them (use case UC-5). Since `manage-saved-connections` a parent saves up to 5 baby devices and monitors one at a time; the monitor always names the monitored device, so monitoring several at once would also need a way to show which ones are not monitored.
- `IDEA` A web baby unit that serves two parent devices, like the Android baby since `multi-parent-pairings` (the web baby keeps one pairing).
- `IDEA` About/FAQ: hardware vs software baby monitors and range expectations (Wi-Fi, hotspot, internet).
- `IDEA` Responsive layout for tablets.
- `IDEA` First-run coach marks on the parent monitoring screen (alpha-ux-flows §3.2 step 4): designed and screenshotted, never wired (`coachPending` is never set, `dismissCoach` is an explicit no-op; found by `ui-journey-tests`, 2026-11-14). Owner to decide: build or remove.
- `IDEA` Cleanup: Android `AppState.paired` is redundant with `connections.isNotEmpty()` since saved connections per role (#56) and the one Home (`redesign-calm-ui`); remove it or keep it for parity with the web contract, which has no saved connections yet. Decide together with the web parity question.

### ui-appearance

- `IDEA` Automatic night mode from the ambient light sensor, in addition to the time window. Left out of `redesign-calm-ui` (owner, 2026-11-14): sensor noise in a dark room can flip the scheme, not every device or browser has the sensor, and it needs more testing. Night mode would still never apply to alerts, warning banners or safety colours.

### link-supervision

- `IDEA` Recovery by ICE restart on the existing peer connection, to save the DTLS handshake; measure new-attempt recovery over TURN on hardware first (ADR-017 Option A).
- `IDEA` Per-peer rate limit for `request_offer`: a ghost room member can keep replacing the baby's unverified attempt (verified attempts are unaffected) (ADR-017 §3a, open).
- `IDEA` An "own relay outdated" hint when the user's own relay refuses the protocol while the project server works; today the core retries every 30 s without a hint, because one relay says nothing about the app version (`complete-scenarios-link-supervision`, D10).

### offline-lan

- `IDEA` Automatic LAN ↔ internet handoff in the same session (prefer the cheaper or local path again when it returns); switching is manual (AGENTS.md §9). Part of the "Connection model re-evaluation".
- `IDEA` Out-of-home and venue Wi-Fi: detect captive portals and client isolation after pairing or on reconnect, and suggest mobile data on both phones in plain words (use case UC-3).
- `IDEA` Exchange current address lists over the DataChannel on network changes (labels instead of full IPs, short TTL, never logged), and measure path quality to prefer the best path.
- `IDEA` Show "Secure local mode" when media stays on the local network (part of the connection-status UI review).

- `IDEA` PC ↔ PC without internet: a second PC in local mode forwards the parent page to the baby PC's LAN relay (`add-offline-lan` covers Android ↔ Android and Android ↔ PC only; AGENTS.md §9).
- `IDEA` Chrome Local Network Access as a way for an HTTPS page to reach a LAN relay (ADR-021 §1 keeps HTTPS web ↔ phone listener `REJECTED`).
- `IDEA` Installer or packaged distribution of the local PC-mode binary (`guardedsleep-server` local mode) per OS: on Windows pre-create the firewall rule for the LAN signaling port on the Private profile only; on macOS sign and notarize so the Local Network permission prompt appears and sticks; on Linux a distro package or AppImage. The UI stays in the browser; this is not the desktop app (see `platforms`). Owner, 2026-12-07; no phase.

### web-client

- `IDEA` Discreet alert style in the browser once the browser can vibrate (today a browser parent always plays the child's audio; `add-discreet-alert-profile` offers the style on Android only).
- `IDEA` Baby device check in the browser (microphone level, mic permission, battery where the Battery Status API exists, mailbox reachability). The `device-setup` spec is scoped "as built on Android", and the web contract has only a no-op `runDeviceCheck`. Building this triggers moving the device-check rules into the core (see `device-setup`).
- `IDEA` Web-client parity for the Android role model (`alternate-roles-and-apk-size`): session role with "Start mode" and "Switch mode", and one pairing per role. The web client keeps its current role flow and holds pairings in memory only.
- `IDEA` Settings parity between Android and web (owner, 2026-12-10): same sections, order and wording where both platforms have the setting, and one documented list of platform-only settings. Known difference to settle first: on Android an own signaling server supplements the project server, on web it replaces it in new invites.

### i18n

- `PLANNED` (T1) Weblate for volunteer translators (ADR-021 §2).
- `PLANNED` (owner, no date) Owner review of the German catalogue: reviewed keys go into `de.json` `$meta.reviewed`, and the catalogue check accepts the list. Review improves a locale and does not gate shipping (ADR-021). Moved from `expand-locales` task 4.3 on 2026-11-10 so the change could archive (review 2026-11, finding D2).
- `IDEA` A "translation feedback" link next to machine-translated copy.
- `IDEA` Cleanup: the `pt` catalogue mixes European (pt-PT) and Brazilian (pt-BR) Portuguese; decide one variant and align the catalogue (found in the `redesign-calm-ui` copy review, 2026-11).

### distribution

- `PLANNED` (T1) Release Please with the components `app` (one product version for Android and web), `server` and `core`; fastlane metadata for Play and F-Droid clients; CycloneDX SBOMs, `actions/attest` provenance and cosign-signed images; a build-twice reproducibility check (apksigcopier, diffoscope) (ADR-020 §10).
- `PLANNED` (beta) IzzyOnDroid (developer-signed, reproducibility-verified) (ADR-021 §3).
- `DEFERRED` F-Droid main repository until a from-source build of libwebrtc and JNA is sized; public wording says "via IzzyOnDroid" (ADR-021 §3).
- `PLANNED` (owner) Play organisation account with D-U-N-S if easy, otherwise a 14-day closed test with at least 15 testers as the beta; register developer verification now (ADR-021 §3).

### dev-toolchain

- `IDEA` Kani proof for "alarm within T after link loss".
- `IDEA` Shared acceptance runner: execute the acceptance subset of `gs-scenario` files on `TestPhones` too, and align the `gs-scenario` action names with `openspec/glossary.md` (size M; decide after the first change that uses the Kotlin DSL, archived change `2026-11-29-add-spec-by-example-workflow` Q30/Q49).
- `IDEA` Device runner for the same acceptance subset on emulators (size M–L, wall-clock tolerances; when the gate's AC checks are reworked).
- `IDEA` Stryker mutation testing for the web logic (`apps/web`), report only.
- `IDEA` Adversarial spec review: two fresh subagents (content, structure) check new delta specs; evaluate after 2–3 `spec-by-example` changes.
- `IDEA` Move the `spec-by-example` schema and the `example-mapping` / `atdd` skills into their own repository for other OpenSpec projects, after 2–3 changes have used them.
- `IDEA` Backfill `spec:` markers for the non-P0 capabilities after the P0 audit changes.
- `IDEA` `examples/` folder with PoC reproductions.
- `IDEA` Cache the emulator AVD and boot snapshot of the gate (about 3 min gain for several GB), measured against the 10 GB repository cache budget; left out of `speed-up-ci` until the shard and probe changes have CI timings.
- `IDEA` Shorten the critical path of the PR check: `ci-ok` waits on browser E2E (6–8 min per shard after the project split in PR #274); `test` (4–7 min) and `lint (code)` (4–5 min) finish earlier, so making them faster does not make PRs green sooner (owner, 2026-12-11, who decided against `test-affected` on PRs for that reason). The `android` job is split by `one-dev-apk` into `android-build` and `android-test` (about 5.5 min); this item covers E2E, and the Android jobs only beyond that split. First measure where E2E spends its time (setup and caches, WASM and core builds, Playwright workers and the `just dev` start), then decide.
- `IDEA` Open minor items from the `add-core-facades` architecture review (A-F6, A-F7, A-F8, A-F10; see the archived change's design): small binding and snapshot refinements, none blocking.
- `UNDER DISCUSSION` refactor-scout items: a shared `docker run` helper; YAML anchors for the duplicated CI path filters; whether `stack-up` prints `SKIPPED` without Docker.
- `PLANNED` (wave 2/3) The generated Dev Container from ADR-020 §2; complete the ktfmt and uv pins once `reuse` ships a wheel.
- `DEFERRED` Share the debug APK between the `android` job and the gate job (test-efficiency review 2026-12-11, proposal 8): the gate builds its own debug APK for 6–8 min of every gate run. Reason: the two builds differ today (the gate embeds the test CA with `GS_TEST_CA=1`); unify the dev builds first (one-dev-APK change), then upload one artifact and reuse it. Target: after that change and the tooling pause (2027-01-04).
- `PLANNED` AC-12 UI journey on CI by default (from `gate-ui-journeys` task 4, archived; its design §6a): today the gate runs the Maestro journey only when `android-native` is dispatched with `ui_journey`, because the hosted runner dropped an emulator off adb. Get one dispatched run with `ui_journey` green, then make the journey default in the nightly gate and record the last catch in `docs/ci-gates.md`. Target: before the alpha hardware tests.

### platforms

- `DEFERRED` (Phase 2) iOS: no Swift or Xcode code until the iOS gate; only `cargo check --target aarch64-apple-ios` in CI (AGENTS.md §9).
- `IDEA` (later, no target; owner, 2026-12-05) Video on alert: when the core decides the child is awake and raises a noise alert, the baby unit starts video next to the audio, so the parent sees and hears what is happening; the picture ends with the alert. Never a continuous feed (that stays `REJECTED`), opt-in. Open: the dark-room problem (a phone camera filters infrared; same evaluation as the camera motion sensing item under "later product ideas"), data and battery during the alert, and how the parent screen shows picture, level meter and connection status together. Reasoning: [why-guardedsleep.md](concept/why-guardedsleep.md#why-audio-only-no-video).
- `IDEA` Desktop installable client (Tauri or Electron around the web build): parent station on a PC; open questions are roles, auto-update and code signing. Today the desktop story is the PWA plus local PC mode.

### later product ideas

- `DEFERRED` (Phase 2) Audio sensitivity calibration with a room baseline.
- `IDEA` Accessory alarms, research and options in [accessory-integration.md](concept/accessory-integration.md) (owner, 2026-12-05): forward the alarm of a sensor mat, clip or radar through the baby unit, so it reaches the parent at any distance. Needs a "supplementary, not a medical device" position first. Three steps, cheapest first:
  - `IDEA` Acoustic bridge: the baby unit recognises an accessory's alarm beep and raises a separate, more urgent alert (works with any beeping device, no interface needed).
  - `IDEA` Local alarm input for open sensors (ESPHome radar, ESP32 mats) over LAN or BLE, authenticated, under the LAN listener rules; a sensor that stops reporting becomes a warning.
  - `IDEA` Time-boxed reverse-engineering spike for one BLE wearable (Snuza Pico, Sense-U), only if the first two fall short.
- `IDEA` Camera motion sensing on the baby unit, **without any transmission** (owner, 2026-12-05): the baby unit's camera only measures how much the child moves, and the parent gets a notice such as "your child is very restless" when movement stays high. No picture or video ever leaves the device or is stored; this is not video monitoring. Needs an evaluation before any decision: (1) does a normal phone camera detect movement in a dark nursery at all (motion detection needs far less image quality than a picture a person looks at, but long exposures and sensor noise may make it useless); (2) does a cheap infrared illuminator help, given that most phone cameras carry an infrared-cut filter (try 850 nm and 940 nm, rear and front camera, several phones; check the visible red glow of 850 nm lights near a sleeping child and infrared eye safety at short distance); (3) battery and heat of the camera running all night; (4) whether it adds anything over the noise alert. The verdict would be a core decision like the noise gate; platform code only delivers a movement measure.
- `DEFERRED` (Phase 2) Event history and sleep log.
- `DEFERRED` Sleep and wake scheduling (start monitoring automatically at sleep times).

## Rejected

Never deleted; kept so the reasoning is not lost.

| Item                                                             | Reason                                                                                                                                                                                                                                                                                                                                                                                               |
| ---------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Continuous video stream to the parent                            | Parents should be told when to act, not watch a sleeping child: a picture pulls their eyes to the phone while they are with other people, and every harmless turn in sleep distracts, and a phone camera barely sees in a dark nursery without an infrared camera (owner, 2026-12-05; video on alert stays an `IDEA` under `platforms`; [why](concept/why-guardedsleep.md#why-audio-only-no-video)). |
| Accessory alarms read from a vendor cloud (Owlet, Nanit, Miku)   | Puts a third-party cloud into the alert path (AGENTS.md §7.1) and needs another service's credentials (owner request 2026-12-05, [accessory-integration.md](concept/accessory-integration.md)).                                                                                                                                                                                                      |
| White noise or lullaby playback                                  | Out of scope: GuardedSleep is a monitor, not a sound player.                                                                                                                                                                                                                                                                                                                                         |
| Audible alarm on the baby unit when the parent device fails      | Wakes the child; contradicts the core purpose (failure model, ADR-009).                                                                                                                                                                                                                                                                                                                              |
| Cloud push, SMS or VoIP as an alarm when the parent phone is off | No cloud in the alarm path (vision non-goals).                                                                                                                                                                                                                                                                                                                                                       |
| Cloud-based audio analysis                                       | Violates privacy-first; adds latency and a cloud dependency.                                                                                                                                                                                                                                                                                                                                         |
| Continuous audio streaming to the parent                         | Wastes bandwidth; audio is sent only on demand.                                                                                                                                                                                                                                                                                                                                                      |
| Manual IP address entry for pairing                              | Poor UX, error-prone, exposes technical details.                                                                                                                                                                                                                                                                                                                                                     |
| Cloud-based device discovery                                     | Violates privacy-first; adds a cloud dependency.                                                                                                                                                                                                                                                                                                                                                     |
| Programmatic hotspot creation                                    | Not possible on mobile operating systems.                                                                                                                                                                                                                                                                                                                                                            |
| Full SDP in the QR code                                          | About 2500 bytes, beyond QR capacity; the v3 invite carries only the PSK, URLs and expiry.                                                                                                                                                                                                                                                                                                           |
| Tailscale-only internet mode                                     | VPN slot conflict, complex setup, privacy contradiction.                                                                                                                                                                                                                                                                                                                                             |
| WireGuard embedded in the app                                    | VPN slot conflict remains; about 1000 lines of native code for little gain.                                                                                                                                                                                                                                                                                                                          |
| Signaling-free VPN mode                                          | See `signaling-relay` above (owner, 2026-10-21).                                                                                                                                                                                                                                                                                                                                                     |
| Curated public Nostr relays as the default internet mailbox      | Built, then removed (owner, 2026-11-02): operator outreach, list churn, rate limits, soak tooling and much core code; one own server leaks the same metadata to fewer parties (`alpha-connection-model`).                                                                                                                                                                                            |
| Third-party EU STUN servers by default                           | Extra parties see IP and timing for no gain once the project server answers STUN (owner, 2026-11-02; `alpha-connection-model`).                                                                                                                                                                                                                                                                      |
| HTTPS web client ↔ phone listener with a self-signed certificate | Teaches users to accept certificate warnings, which undermines pairing as the trust anchor (ADR-021 §1).                                                                                                                                                                                                                                                                                             |
