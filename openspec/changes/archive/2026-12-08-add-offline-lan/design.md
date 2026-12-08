# Design

## Context

Sources:

- ADR-021 §1: topologies, local PC mode, admission, listener rules, Android cleartext, user copy.
- ADR-012: goals, embedded listener lifecycle, opaque NSD token, threat model.
- ADR-003 §5: stored addresses and local discovery.
- `connectivity-pairing.md`: local and hotspot use, the LAN Docker fallback.
- `alpha-connection-model`: mailbox set, sealed session-bound envelope, invite v4 with `l:` entries.

Retargeted to the alpha on 2026-10-23. The findings of the critical review of `alpha-connection-model` that concern the LAN are answered here.

## Goals / Non-Goals

**Goals:**

- Android ↔ Android and Android ↔ PC on one network without internet.
- Security from the pairing proof, the DTLS binding and the sealed envelope, with the LAN relay treated as untrusted.
- Automatic recovery after a LAN address change.

**Non-Goals:**

- Path ranking beyond what ICE does.
- PC ↔ PC offline, which needs second-PC forwarding (`IDEA`).
- iOS.

## Decisions

### Embedded listener on the Android baby unit (ADR-012 Option A; layer: platform)

- **Lifecycle:** it binds only during an active session, that is while an invite is shown or monitoring runs. It holds Wi-Fi and multicast locks while it runs.
- **Port and discovery:** it uses a fixed default port (with a fallback port when that one is taken) and advertises an opaque per-session NSD token that is never derived from the PSK.
- **Mailbox:** it is the pairing's `lan` mailbox. The relay logic is the shared `relay` crate in Required admission mode.

### No stable room id on the LAN (layer: relay crate)

- **The problem:** today `admit` carries the room id in clear over `ws://`, so a passive observer, or a foreign host reached at the same private address on another network, learns it.
- **The fix:** on LAN relays the joiner sends no room id. It proves membership with `mac = HMAC(admission_key, "gs-relay-admit/2|" ‖ nonce ‖ "|" ‖ role)`. The listener serves one pairing, so its admission key identifies the room.
- **Local PC relay:** it may host more than one pairing. It tries each registered key, a constant-time loop over at most 4 keys.
- **Wire content:** after admission, only sealed envelopes cross the LAN. No room id appears in `welcome` or `members` on LAN relays.
- **Slot squatting:** a rogue NSD advertiser can relay a real listener's nonce to the parent and get admitted (a chosen-nonce relay). It sees only sealed envelopes, but could hold the parent slot. LAN relays therefore let the newest admitted parent replace the old socket, while the parent proof (`alpha-connection-model` §4) still decides who gets audio.
- **PC relay keys:** admission keys are memory-only (AGENTS.md §7.2). A fifth pairing is refused with a plain message.

### Recovery after a LAN address change (layer: core decides, platform discovers)

- **Baby side:** while verified, the baby sends its current LAN address and port as the `l:` entry of the mailbox update over the DataChannel, after each verification and whenever it changes. The core learns its own listener address from a platform input. `here` carries nothing for this: mailboxes are closed while verified, and `here` is variable JSON in the padded class shared with Control (see Discarded alternatives).
- **Parent side:** while no mailbox works, the parent browses NSD (this needs a `MulticastLock`, `CHANGE_WIFI_MULTICAST_STATE`) and tries admission against each listener, at most 4 per minute, the pairing's stored port first and the others in rotation, so a fake responder cannot starve the real one. Only the listener holding the pairing's key admits it, and it replaces the stored LAN entry.
- **Ownership:** the core owns the retry timing. The platform only reports what NSD finds.

### Local PC mode (layer: server binary, web client)

- **Network exposure:** the browser talks only to its own local binary over loopback. `http://localhost` is a secure context, so microphone, service worker, notifications and wake lock work. Only the LAN signaling port binds to the LAN, and `Origin` and `Host` are checked on every request.
- **Start-up:** the binary opens the default browser on its URL by itself, so nobody types `localhost:<port>`.
- **Web client:** it detects the local mode and adds the `lan` mailbox to its invite.
- **Both roles (owner, 2026-12-07):** the PC is baby or parent. Alpha means not yet proven, not fewer features.

#### Local PC mode, both roles: options

Question: how does the browser reach LAN listeners, and who hosts?

1. **Loopback bridge (recommended).** The binary hosts the LAN port lazily for a PC baby, and offers `ws://localhost/lan-bridge` for a PC parent. Admission runs end to end in WASM.
   - Pros: no new trust in the binary (it holds no key and sees sealed frames); one binary; the browser never touches the LAN directly.
   - Cons: a new loopback endpoint with its own rules (below); the binary can be asked to connect to private hosts, so the bridge must be tight.
2. **PC always hosts** (the parent also listens, the phone dials in): rejected, see below.
3. **Native client in the binary** (the binary runs the core and relays media): rejected.
4. **Direct browser to phone `ws://`**: rejected, it violates §7.8.
5. **Relay as WASM in the browser**: rejected, a browser cannot listen.
6. **Chrome Local Network Access**: rejected for the alpha (`IDEA`).

Recommendation: option 1.

- **Hardening:** the LAN port binds lazily, from the first registered admission key until the last `DELETE` or until the page goes away; it rejects any request with an `Origin` header and any non-private peer; `--local` implies no STUN; no key reaches disk and keys are zeroized on `DELETE`.
- **Page lease (owner, 2026-12-07):** a closed tab that never sent `DELETE` would keep the LAN port open, so each key is held by a lease on the loopback API: the page renews it about every 10 s (`PUT /admission/<handle>` again, the idempotent same-key call), and a key whose lease has not been renewed for 30 s is dropped (zeroized) like a `DELETE`. The last drop closes the port. The timer lives in the server, never on the wire to the LAN, and the page-side timer lives in the web platform (it is I/O).
- **Page token (owner decision 2026-12-07):** the Host/Origin checks stop web pages and DNS rebinding, but a request without `Origin` passes them, so any local process (or another OS user on a shared PC) could fill the four-key table, delete a live key, squat a handle or hold the LAN port open. The server therefore draws a 256-bit token from the system generator at every start (without a generator it does not start local mode) and hands it out once, as a `SameSite=Strict; HttpOnly; Path=/` session cookie (no `Secure`, the origin is plain http on loopback) on the first navigation to the UI (a `GET` that accepts `text/html`; the response is `no-store`). `PUT`/`DELETE /admission`, `/lan`, `/lan/candidates` and `/lan-bridge` answer 403 without it (constant-time compare). The page's fetch, EventSource and WebSocket carry the cookie by themselves, so no web code changes. The trust base is now the browser that was served the UI. The token never goes in a URL or a log, and the LAN port is untouched. Known limits: a local process that wins the race for the very first navigation gets the cookie, so the token narrows the exposure after the owner's browser has loaded the UI, it is not a defence against a process that is already hostile at start; browsers share cookies across ports of one host, so another local web server on `localhost` sees the cookie in its requests; a browser that lost its session cookie needs the app restarted (a fresh start opens a fresh browser).
- **PC as baby:** `GET /lan` on the guarded loopback origin returns one private address (default-route interface; no Docker, VPN or link-local; `if-addrs`, because the standard library cannot list interfaces). The web platform feeds it to `LinkInput::LanListener`.
- **Bridge for the PC as parent:** `ws://localhost/lan-bridge`, target in the first frame; RFC 1918 or ULA literals only, no DNS, no link-local; only the GuardedSleep LAN port; closes unless the peer sends a valid relay `challenge` within 3 s of connecting, and unless the page names its target within 5 s (the same 5 s as the LAN port's unauthenticated sockets; owner-confirmed 2026-12-07); one target per socket, at most 4 at once, the relay's frame limit; no addresses in logs. The web mailbox socket rewrites `l:` URLs to the bridge in local mode. AGENTS.md §7.8 carries the rules.
- **Discovery on the PC:** `mdns-sd` in the server (a pure-Rust mDNS crate; the binary needs mDNS on all three desktop systems and writing it by hand is more risk than the dependency). It advertises for a PC baby with a random per-session token and the phone's service type, and browses for a PC parent, pushing candidates over loopback SSE into `LinkInput::LanCandidate`. This makes PC to PC work too; that `IDEA` stays unpromoted.
- **Alarm safety on a laptop parent:** a test tone with confirmation at start, Screen Wake Lock, copy about power and lid, and a reachability self-test before "monitoring started". Hardware cases for a hidden tab and a sleeping laptop; verify whether audio playback exempts the tab from Chrome's intensive throttling.

### Android cleartext (layer: platform)

- **Configuration:** the base network security config is **permissive for cleartext**, because it cannot express CIDR ranges. Release safety rests on the one guarded check below, not on the config.
- **One factory:** every socket and HTTP client is created through one guarded connection factory, enforced by a lint or test that fails on direct construction.
- **Parser tests:** IPv4-mapped IPv6 (`::ffff:8.8.8.8`), NAT64 `64:ff9b::/96`, decimal and octal IPv4 forms, zone ids, `0.0.0.0`, `127/8`, and ULA `fc00::/7` versus `fd00::/8`.
- **The check:** one platform check before every connection admits only RFC 1918 and RFC 4193 (ULA) literal addresses. It refuses link-local addresses, 100.64/10 and host names.
- **What it supersedes:** ADR-018's "release builds disable cleartext".
- **Other own relays (owner, 2026-12-07):** an own relay a user types or a test stack serves is always `wss://` and stays an `r:` mailbox with `hello` and the room id (Open mode). The `l:` entry, `ws://` and the nonce `challenge` belong only to a LAN listener learned from the unit itself (QR, NSD, mailbox update). There is no `w:` prefix and no grammar change. The test servers therefore serve TLS like release (next bullet). An Open-mode LAN Docker relay is refused in release builds; the documented power-user path uses `wss://`.
- **TLS for the test servers (owner, 2026-12-07):** the dev server (`just dev`), the e2e stack and the gate signaling server are fronted by a TLS endpoint with a throwaway self-signed certificate generated at start into `target/` (never committed, AGENTS.md section 7.7). Playwright ignores certificate errors in its web project; the Android debug and dev builds alone trust the test CA through `debug-overrides` in the network security config, so the release config stays unchanged (a test on the release config pins it). Invites and configured mailboxes in dev, e2e and gate use the `wss://` URL, so they parse as `r:`.

### Android permissions

- Check `ACCESS_WIFI_STATE`, `CHANGE_WIFI_MULTICAST_STATE` and any local-network runtime permission of the pinned target SDK.
- Update the expected permission set (`add-android-release` 1.4).
- If a runtime prompt is needed, add a setup checklist row.

### Browser mDNS candidates (risk, tested)

A browser parent without microphone permission hides its host candidates behind `.local` mDNS names, and offline there is no STUN. The Android baby must therefore resolve mDNS candidates through libwebrtc. A gate scenario covers it. If it fails, the web parent asks for microphone permission in local mode, which reveals the host candidates, and the copy explains why.

### Discarded alternatives

- **No token, document local processes as trusted (planner proposal, replaced by the owner, 2026-12-07):** a local process can reach the microphone and keys directly anyway, but that argument does not cover other OS users on a shared PC or a process that only talks HTTP to loopback. Superseded by the page token above.
- **Bind the LAN port to the one detected private address (review M7, 2026-12-07):** it would keep the port off VPN and Docker interfaces. Discarded: the address can change during a session (Wi-Fi roaming, DHCP) and a socket on the old address would stop serving the pairing without a sign, re-binding on change adds a watcher for a guess of which interface the other device uses, and the port is already protected where it matters (private peers only, no `Origin`, admission challenge, open only while a key is registered). `--bind <address>` narrows it for whoever wants to.
- **Token in the served `index.html` or in the URL:** a URL leaks into history, logs and the referrer; an embedded token needs the UI build to be templated by the server. The cookie needs neither.
- **HTTPS web ↔ phone listener with a self-signed certificate** (`REJECTED`): teaches users to accept certificate warnings.
- **SDP over NSD TXT records, a raw TCP/UDP socket, BLE or Wi-Fi Aware** (ADR-012 Options B, C, E).
- **A mandatory user-run LAN Docker server** (Option D): stays a documented power-user path, not the default.
- **Chrome Local Network Access** (`IDEA`): Chromium only, no WebSockets yet.
- **Room id in clear in `admit` on the LAN**: leaks a stable identifier to passive observers and foreign hosts.
- **Listener only while monitoring**: the invite needs the LAN address while the QR code is shown.
- **Second-PC forwarding in the alpha**: deferred to keep the change small (owner, 2026-10-23).
- **LAN address in the sealed `here` (Option 1; owner, 2026-12-07):** `here` is variable JSON in the padded class it shares with Control, so it was cheaper than first costed. It is still deferred, because mailboxes are closed while verified, so `here` carries nothing then. It may be added later if the sim shows slow recovery.
- **A new sealed message class for the address (Option 2):** its class code would be visible in clear to relay operators.
- **PC always hosts (the parent listens too):** the phone parent would have to listen as well, which doubles the exposed surface and the lifecycle work on Android for a case the bridge covers.
- **Native client in the binary:** moves safety logic out of the Rust core's single home and puts keys and media into the binary.
- **Direct browser to phone `ws://`:** violates §7.8 (the browser talks only to its own local binary).
- **Relay as WASM in the browser:** a browser cannot accept inbound connections.
- **A random NSD port only**: the parent cannot recover after an address change without internet.
- **A `hello` fallback when a `lan` mailbox hears no challenge (owner, 2026-12-07):** a silent advertiser would receive `hello` with the room id in clear, the leak the admission design removes. Reverted.
- **Required admission in dev, e2e and gate:** the apps cannot register admission keys with a plain dev relay, so the mode would never be exercised.
- **A `w:` prefix for a plain-ws own relay:** a protocol path that exists only for tests, and a grammar change in the core. Test servers use TLS instead.

## Risks / Trade-offs

| Risk                                                                | Mitigation                                                                                                                                                                                                 |
| ------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Captive portals and client isolation on venue Wi-Fi block LAN paths | the copy says so and points to mobile data (backlog: out-of-home detection)                                                                                                                                |
| NSD is unreliable on some routers                                   | the address in the mailbox update while verified; a DHCP reservation or re-pairing as the last resort, with copy                                                                                           |
| A rogue NSD advertiser fills the candidate slots and the budget     | stored port first, fair rotation (the core)                                                                                                                                                                |
| A rogue NSD advertiser answers admission with a bare `welcome`      | admission never proves the listener: an address is stored only after a sealed message of the paired peer arrives on it; an unproven joined candidate closes after about 10 s and blocks no other candidate |
| The loopback bridge becomes a way to reach private hosts            | private IP literals only, the GuardedSleep port only, a valid `challenge` at once or close, four sockets, Host and Origin checks, no addresses in logs                                                     |
| A laptop parent misses an alarm (sleep, hidden tab)                 | test tone, wake lock, power and lid copy, reachability self-test; hardware cases in 4.x                                                                                                                    |
| NSD shows a guest that a unit exists and when it is active          | residual risk, accepted: service type, port and host only; nothing derived from the PSK                                                                                                                    |
| mDNS candidate resolution                                           | the gate scenario and the microphone-permission fallback                                                                                                                                                   |
| A local "mode" status in the UI                                     | part of the planned connection-status UI review, not this change                                                                                                                                           |
