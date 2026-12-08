# Design

## Context

See proposal.md (Why) and the specs (`alert-outputs`, `parent-alerts`). Facts the design builds on:

- `rework-noise-alerting` gives the core the alert events this change copies (`NoiseAlertStarted { event_id, soft }`, `AlertVolumeStep { event_id, index }`, `NoiseAlertEnded { event_id, reacted }`, `PauseStarted { until_ms, .. }`); the connection alarm stages come from link supervision; the baby battery warning is the existing `LinkEvent::LowBattery { pct, critical }` (below 15 % and not charging, or below 5 %, once per crossing; the baby sends its battery in steps of 5, `protocol/device_status.rs`).
- None of these events carries a 0–100 level. The core holds the last noise report (`rms`) of the noise event; the payload level is that value mapped by the same function the level meter uses.
- The core already depends on `serde_json` (protocol). It has no clock: time stamps come from the platform with each input.
- Android `platform` already has OkHttp (signaling), Keystore-sealed files (`pairing/SealedJsonFile.kt`, `PairingCipher.kt`; `clear()` deletes the key alias with the file) and DataStore for settings. The parent role runs in the foreground `MonitorService`, which keeps network access in Doze.
- Today release builds forbid cleartext (`usesCleartextTraffic` placeholder). `add-offline-lan` task 2.2 brings a permissive network security config, one guarded connection factory, a Kotlin address check (RFC 1918 and ULA literals) with a parser test list, and a lint against direct construction (AGENTS.md §7.8).

## Goals / Non-Goals

**Goals:**

- One source of truth for which events go out and what they contain (core, with vectors).
- One pure, table-tested address classification shared by both cleartext policies (platform).
- No path by which an output can delay, replace or weaken the local alert.

**Non-Goals:**

- Delivery guarantees: best effort, at least once, bounded (3 tries, 50 events).
- Inbound control, several destinations of a kind, the web client, the baby device as sender (proposal, Out of scope).

## Decisions

### D1 Where events and payloads are made

- A: the core maps its own alert, link and status events to an `OutputEvent` (type plus fields) and renders the event JSON; the platform adds nothing but the time stamp it passed in.
  - Pros: one mapping for any future client; Rust vectors; the order "alert effects, then output effects" in one core step is testable in `gs-scenario`; the "steps only" and `reacted` rules are not re-derived from UI state.
  - Cons: a new `ffi` surface (`api.txt` diff) for a feature that only Android uses today.
- B: the platform maps the contract models (`ParentMonitorState`) to payloads in Kotlin.
  - Pros: no core or binding change.
  - Cons: a second interpretation of alert state outside the core (AGENTS.md §5.1).
- Recommendation: A for events and the event JSON. The Home Assistant discovery documents, the retained state and availability are MQTT transport details and stay in `platform` (JVM snapshot test), so the core surface is only `OutputEvent` plus `render_output_json`. A soft alert sends the same `noise_alert_started` payload (no `soft` field: the owner's payload is type, time, level, step).

#### D1 as built (slice 1)

- **Where:** `crates/guardedsleep-core/src/output/`; `Link::handle` appends `LinkAction::Output { event }` for the parent role after every other action of the same input. The platform renders with `render_output_json(event, ts_ms)` and its wall clock. The `ffi` also exports `meter_level(rms) -> u8` (the 0 to 100 scale: -60 to -10 dBFS), so the Kotlin meter can delegate to it.
- **Key order** of every payload: `event`, `ts`, then the fields in the order of the spec (`level`; `step`, `level`; `reacted`; `until`; `stage`; `percent`, `critical`). `until` of `pause_started` is the time stamp plus the pause length, as UTC ISO 8601. The renderer writes the text by hand because `serde_json` would sort the keys.
- **Alert ended by Pause:** the core does not end the noise event when a pause starts (it ends later through quiet or expiry). The mapper therefore sends `noise_alert_ended` with `reacted: true` right before `pause_started` when an alert is open, and sends nothing for the core's later `NoiseEnded` of that event.
- **Connection alarm stage (assumption):** the stage is the connection escalation level (core `Status.level`, 2 or 3). An event goes out when the level rises to 2 or higher, once per level; a level below 2 starts over. Level 1 is the calm "connecting" stage and no alarm.
- **Volume step:** `step` is the core's step index (`AlertVolumeStep.index`); a tone repeat inside a step is no event.
- **Compressed test alert (provisional planner decision, owner review open):** a test alert (`NoiseAlertStarted { test: true }`) produces no output. Alternative: send it as the `test` event. The `test` event of the spec stays the one the user triggers from Settings.
- **Level:** the level of the latest noise report (`NoiseAlert.rms`) through `meter_level`; the report of the same batch counts for the start event that precedes it.

### D2 Destination check

- A: a pure core function `classify(scheme, resolved addresses)` with vectors.
  - Pros: cross-binding vectors.
  - Cons: a new `ffi` surface and IP address classes in the core for an Android-only feature; `add-offline-lan` already plans its check in Kotlin, so two places would exist anyway.
- B: one Kotlin classifier in `platform`, built on the guarded connection factory of `add-offline-lan` (`PrivateAddressCheck` in `app.net`, used by `GuardedConnections`), used by both policies (D3).
  - Pros: one place next to the sockets; the LAN rule and the output rule cannot drift; no binding surface.
  - Cons: no Rust vectors (the table test takes their role).
- Recommendation: B (Critical Reviewer finding 5; rebuilt on the merged factory, owner decision 2026-12-07). `PrivateAddressCheck.classify(InetAddress)` works on the raw bytes, never on a parsed string, and returns a `HostClass`: `Private`, `Shared` (100.64.0.0/10), `LinkLocal`, `Ula`, `Internet` or `Refused`. `PrivateAddressCheck.isPrivateLiteral(host)` (the strict string rule of `LanOnly`, unchanged) and `classify` share the range predicates, so there is one classifier; `HostClass.isLanOnly` (`Private`, `Ula`) is the `LanOnly` view and `HostClass.isLocal` the `AlertOutput` view. The table:
  - IPv4 private 10/8, 172.16/12, 192.168/16 → `Private`; 100.64/10 → `Shared`; 169.254/16 → `LinkLocal`.
  - IPv4 refused: 0/8, 127/8, 224/4, 240/4, 255.255.255.255; documentation ranges 192.0.2/24, 198.51.100/24, 203.0.113/24 are `Internet` in production and used as public test addresses.
  - IPv6: fc00::/7 → `Ula`; fe80::/10 → `LinkLocal` only with a scope id, else `Refused`; ::, ::1, ff00::/8, fec0::/10 → `Refused`; IPv4-mapped ::ffff:a.b.c.d → classified as its IPv4 address; 64:ff9b::/96, 64:ff9b:1::/48, 2002::/16, 2001::/32 → `Internet`.
  - The `alert-outputs` policy: local = `Private`, `Shared`, `LinkLocal`, `Ula`; a host name is local only when **every** resolved address is local. The LAN listener policy of `add-offline-lan`: `Private` and `Ula` literals only.
  - URL parsing rejects userinfo (`http://192.168.1.20@evil.com`), backslashes and non-numeric ports. `.local` names work only where the system resolver resolves them; otherwise the help text says to use the address.

- Discarded (built first, replaced by B on the merged factory): the same classifier as a standalone `AddressClass` object in `platform`, written while the guarded factory did not exist yet, with `add-offline-lan` to adopt it later. Two classifiers (`PrivateAddressCheck` and `AddressClass`) would have drifted.

### D3 Connection factory and cleartext

- A: extend the guarded connection factory of `add-offline-lan` with a policy parameter: default `HttpsOnly` (signaling and everything else), `LanOnly` (LAN listener) and `AlertOutput` (D2, cleartext only to local). The network security config stays permissive in release, as `add-offline-lan` decides; base config trusts system anchors only (`<certificates src="system"/>`, a config test fails on `src="user"`). The lint forbids `OkHttpClient`, `OkHttpClient.Builder`, `Socket`, `SSLSocket`, `SSLSocketFactory.createSocket`, `URL.openConnection`, `HttpURLConnection` and `DatagramSocket` outside the factory.
  - Pros: one place enforces cleartext; a forgotten client defaults to HTTPS only.
  - Cons: the guard is our code and its lint, not the platform config.
- B: a network security config with `domain-config` entries.
  - Pros: the system enforces it.
  - Cons: cannot express address ranges or Tailscale names (the reason §7.8 chose A).
- Recommendation: A. Fixed order (Critical Reviewer finding 8): `add-offline-lan` task 2.2 lands first and brings the factory, the permissive config, the lint and the release-APK assertion; this change adds `AlertOutput`, `HttpsOnly` as default if 2.2 did not, and the extra lint entry points.

The `AlertOutput` connection: a custom OkHttp `Dns` (webhook) and the same resolver call (MQTT) resolve and classify in one step and return only the checked addresses; one disallowed address refuses the whole set. `Proxy.NO_PROXY`, so no system proxy resolves the name itself. SNI, host name verification and the `Host` header use the original name while the socket connects to the checked literal; link-local IPv6 keeps its scope id. A pooled connection is checked once at connect time, which suffices because its address is fixed. The class of the first successful connection is stored per host; an encrypted destination whose class changes from local to internet sends nothing until the parent confirms the warning again.

### D4 MQTT client

- A: a minimal publish-only MQTT 3.1.1 client in Kotlin `platform` with a persistent connection while monitoring: CONNECT (client id `gs-<install id>`, clean session, user, password, keep-alive 60 s, last will `offline` retained on `…/availability`), PUBLISH QoS 1 for events (PUBACK matched by packet id means delivered) and QoS 1 retained for state, availability `online` and discovery, PINGREQ, DISCONNECT; sockets from the factory.
  - Pros: no dependency; covers exactly what we send; the last will makes a dead parent device visible as unavailable instead of a stale "idle" (Security finding).
  - Cons: protocol code we own (connection, keep-alive, reconnect).
- B: connect, publish and disconnect per event, QoS 1, no keep-alive (Critical Reviewer finding 7).
  - Pros: least code: no PINGREQ and no connection state.
  - Cons: no last will, so the retained state stays "idle" when the phone dies, the dangerous case for an automation.
- C: HiveMQ MQTT client.
  - Pros: maintained, complete.
  - Cons: pulls Netty and RxJava (megabytes) for a publish-only use.
- D: Eclipse Paho Java `mqttv3`.
  - Pros: small, accepts a `SocketFactory`.
  - Cons: no release since 2020; its Android service is abandoned.
- Recommendation: A, capped: no subscribe, no MQTT 5, no session state beyond the one in-flight packet id. Reconnect only on the next event and at most once per minute while monitoring, never in a tighter loop. The parser is bounded: remaining length at most 4 bytes, packets above 4 KiB refused, 5 s read timeout. The prefix is validated: no `+`, `#`, NUL or leading `$`, at most 64 characters, not `homeassistant`. TLS form `mqtts://`, default port 8883; the raw `SSLSocket` sets `endpointIdentificationAlgorithm = "HTTPS"`. Turning the output or discovery off, or changing the prefix, first publishes empty retained messages to the old state, availability and discovery topics. Discovery `unique_id`s derive from the install id. JVM tests against a byte-level fake broker; one manual check against Mosquitto.

### D5 Webhook sender

OkHttp from the factory, `POST` with `Content-Type: application/json`, `callTimeout` 5 s, `followRedirects(false)` and `followSslRedirects(false)`; any 2xx is delivered, a 3xx or any other status is a failure with its code.

### D6 Delivery queue

One bounded queue per output in `platform` (50 events, oldest dropped), tries scheduled at 0, 5 and 15 s after queueing (each bounded by the 5 s call timeout), then drop. Retries may reorder events; consumers use `ts`, which is the event time. The queue lives in memory only and is dropped when monitoring stops, the role changes, the output is turned off or its destination edited: a queued event never goes to a destination it was not queued for. The local alert never awaits the queue: the alert effect runs first in the service's effect loop, the enqueue is a non-blocking offer, sending happens on an I/O dispatcher.

### D7 Certificates

An `X509ExtendedTrustManager` per destination, keyed by (scheme, host, port):

- **No pin:** the system default trust manager (system anchors only, D3) plus the standard host name check, for OkHttp and the MQTT `SSLSocket` alike.
- **Pin:** only the leaf's SHA-256 is compared (constant time); issuer, host name and validity dates are ignored, by the owner's decision; OkHttp's `HostnameVerifier` is replaced for that destination so it does not reject the pinned leaf. No CA path is tried, so a publicly valid or wrongly issued certificate cannot take over a pinned destination (Security finding).
- **Trust step:** when the handshake fails without a pin, the connection is closed right after the handshake, before any request or CONNECT, so the URL token and the password never reach an unconfirmed peer; the failure carries the fingerprint for the "Trust this certificate" dialog.
- Leaf pinning, not SPKI: the parent trusts "this certificate"; a renewed certificate shows "Certificate changed" once, which is the visible check the owner asked for. Editing scheme, host or port deletes the pin.

### D8 Secrets and settings

MQTT password, the whole webhook URL and the pins live in one `SealedJsonFile` with **its own Keystore alias** (so clearing it never deletes the pairing key and the reverse). Host, port, prefix, discovery flag, the acknowledged host classes and the random install id (128 bits, base32, generated once) live in a DataStore file of their own. Both files are excluded in `backup_rules.xml` and `data_extraction_rules.xml` (a test reads both XML files): a restored device starts with outputs off and a new install id, so two devices never share a topic. Logs and shown failure reasons come from a fixed enum (`Timeout`, `Unreachable`, `RefusedNotLocal`, `NeedsWarning`, `CertificateError`, `CertificateChanged`, `Rejected(code)`); the code never logs `e.message`, `e.toString()` or a network stack trace (they carry host and address), and installs no `HttpLoggingInterceptor`. The log canary covers a failed send with a known password and URL.

### D9 Readiness and status

The platform keeps per output, in memory, the time of the last failed alert event and the last delivery; the readiness item is the lowest priority and clears on the next delivered event or test event. A process restart clears it (spec). No notification channel is involved.

## Privacy and security effect

- **§7.1 amendment (the reason for the mandatory reviews):** add to AGENTS.md §7.1: "Exception (`alert-outputs`): the parent device, never the baby device, may send copies of alert events, without media, to one MQTT broker and one webhook that the parent entered; both are off by default and no project server is involved. Local destinations (RFC 1918, 100.64.0.0/10, link-local, ULA) may be in clear; any other only over TLS after a warning, because an internet destination is a third party by the parent's own decision. The payload holds event type, time, level, step, pause end, stage or battery percent; the only identifier is a random install id in the MQTT topics, not derived from the pairing. An output is a copy, never part of the alert chain, and not telemetry under §7.5." The same text goes into the privacy section of `docs/concept/vision.md`, and §9 gets a row "Smart home outputs: `alert-outputs` change only".
- **§7.8 amendment:** "The guarded factory has policies: `HttpsOnly` (default), `LanOnly` (the LAN listener: RFC 1918 and ULA literals) and `AlertOutput` (`alert-outputs`: also 100.64.0.0/10, link-local and host names that resolve only to local addresses). The extra ranges apply to outputs only."
- **What leaves the device:** only to the parent-entered destination, only the event fields of the spec. The timing reveals sleep pattern, reaction and pause; the internet warning says so ("The operator of this address sees when alerts happen and when you react"), and the help text recommends HTTPS plus a trusted certificate when a URL carries a token, and notes that 100.64.0.0/10 also covers carrier CGNAT.
- **What stays:** no PSK, pairing or room id, device names, IPs or audio in any payload (spec, schema test, canary); secrets sealed with their own hardware-backed key, never backed up (§7.2 spirit).
- **Layers:** core (event mapping and event JSON; sans-IO, `serde_json` already present), `ffi` (`OutputEvent`, api snapshot), `platform` (`PrivateAddressCheck.classify`, factory policy, MQTT, webhook, queue, trust manager, storage, discovery documents), `app` (settings screen, dialogs from contract models only).

## Role reviews

Critical Reviewer and Security/Privacy Architect (2026-12-05); answers in "Review findings" below. Examples that the answers add are marked `confirmed (review)` in `example-map.md`; the owner confirmed them on 2026-12-05.

## Review findings

Critical Reviewer:

| #       | Finding                                                               | Answer                                                                                                                                                            |
| ------- | --------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| C1      | Battery 14 % never reaches the parent; thresholds undefined           | Accepted: example 10 %, the core's existing warning (`LowBattery`, once per crossing) with `critical`; proposed to the owner                                      |
| C2      | Event list wider than the confirmed examples                          | Accepted: `sound_started`, `pause_ended`, `baby_device_stopped`, separate `battery_critical` dropped; `test` payload proposed                                     |
| C3      | No 0–100 level in the core events; `soft` not covered                 | Accepted: level from the noise event's last report through the meter mapping (Context, D1); no `soft` field                                                       |
| C4      | Connecting to a literal conflicts with TLS host names and OkHttp      | Accepted: custom `Dns`, `NO_PROXY`, TLS against the original name (D3)                                                                                            |
| I5      | Destination check in the core is costly                               | Accepted: Kotlin `PrivateAddressCheck.classify` shared with `add-offline-lan` (D2 B); event mapping stays in the core                                             |
| I6      | Home Assistant discovery is scope creep                               | Kept, because the owner confirmed it; discovery moves to `platform`, with clearing and availability scenarios. Confirmed by the owner (2026-12-05)                |
| I7      | Own MQTT client too big; connect per event                            | Disagreement with the Security finding on stale state: D4 A capped (persistent connection with last will); B documented. D4 A confirmed by the owner (2026-12-05) |
| I8      | "Whichever lands first" is no plan                                    | Accepted: `add-offline-lan` 2.2 first (D3, tasks 0)                                                                                                               |
| I9      | Lifecycle scenarios missing                                           | Accepted: requirement "Output lifecycle", `ts` is the event time                                                                                                  |
| I10     | Unresolvable at save; https host moving to public                     | Accepted: save refuses an unresolvable name ("not reachable"); class change needs the warning again (scenario)                                                    |
| I11     | Link-local and refused classes inconsistent; `.local`                 | Accepted: spec and D2 table aligned; `.local` only through the system resolver                                                                                    |
| I12     | Loose wording                                                         | Accepted: ±1 s on the test clock, 150 dropped and 50 kept, canary split from the payload schema, fingerprint-over-host-name scenario                              |
| I13     | Pin key undefined                                                     | Accepted: (scheme, host, port), deleted on edit                                                                                                                   |
| I14     | `parent-alerts` delta overlaps                                        | Kept: the readiness list and Settings are different surfaces; ADDED only, no MODIFIED conflict                                                                    |
| I15     | §7.1 amendment incomplete                                             | Accepted: new wording, §7.8 and §9 amendments                                                                                                                     |
| M16–M20 | User CA test, in-memory status, redirect, duplicates, testable backup | Accepted: config test, spec text, redirect scenario, "at least once" in spec and help text, backup scenario as an XML check                                       |

Security/Privacy Architect:

| Finding                                                            | Answer                                                                                          |
| ------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------- |
| CRITICAL: system trust before the pin lets a public certificate in | Accepted: a pinned destination checks only the pin (D7, scenario)                               |
| CRITICAL: trust step sends the URL or password before trust        | Accepted: handshake only, then close (D7, scenario)                                             |
| https host moves from local to internet without the warning        | Accepted (D3, scenario)                                                                         |
| Rebinding claim not implementable with plain OkHttp                | Accepted: custom `Dns`, `NO_PROXY`, scope id, pooled connection note (D3)                       |
| Redirect settings                                                  | Accepted (D5, scenario)                                                                         |
| Host name verifier and raw `SSLSocket`                             | Accepted: `X509ExtendedTrustManager`, `endpointIdentificationAlgorithm`, MQTT TLS test (D4, D7) |
| Address classes underspecified                                     | Accepted: D2 table, raw bytes, URL parser rules                                                 |
| Permissive config exposes other clients; lint gaps                 | Accepted: `HttpsOnly` default, wider lint, config test, §7.8 amendment (D3)                     |
| Shared Keystore alias; DataStore restored without secrets          | Accepted: own alias, both XML rules, settings excluded (D8)                                     |
| Exception messages leak host and address                           | Accepted: failure enum, no `e.message`, canary on a failed send (D8)                            |
| Retained state goes stale                                          | Accepted: last will, availability, clearing, per-install client id (D4)                         |
| Hostile broker and topic input                                     | Accepted: bounded parser, prefix rules, `mqtts://` 8883 (D4)                                    |
| §7.1 wording                                                       | Accepted (Privacy section)                                                                      |
| MINOR: timing reveals sleep pattern; CGNAT; token in cleartext     | Accepted: warning and help text (Privacy section)                                               |
| MINOR: timeouts do not fit 0/5/15 s; reordering                    | Accepted: `callTimeout` 5 s, tries from queue time, `ts` (D5, D6)                               |
| MINOR: proposal and design disagree                                | Accepted: proposal updated                                                                      |
| MINOR: untestable scenarios                                        | Accepted: closed field set per event, XML and config tests                                      |

Critical Review Gate on the AGENTS.md wording (Security/Privacy Architect with the Critical Reviewer, 2026-12-08, task 9.1). The final texts are in AGENTS.md §7.1 and §7.8 and the privacy section of `docs/concept/vision.md`; they supersede the drafts in "Privacy and security effect" above.

| Finding                                                                                                               | Answer                                                                                                                                              |
| --------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| No CRITICAL; the draft's `HttpsOnly` policy was never built (D3 seam), the text describes `LanOnly` and `AlertOutput` | Accepted: TLS passes the factory to any host, so a third policy would add nothing                                                                   |
| IMPORTANT: payload list incomplete (`critical`, `reacted`, MQTT state, availability, discovery)                       | Accepted: §7.1 lists them, names what never leaves, and says the install id is not restored from a backup                                           |
| IMPORTANT: the closed scope is only implied                                                                           | Accepted: §7.1 ends with "Nothing else is covered: …" (no media, baby sending, inbound, presets, cleartext internet, redirects, extra destinations) |
| IMPORTANT: trust and secret handling missing                                                                          | Accepted: system anchors or one pinned leaf after a send-nothing handshake; secrets sealed under their own alias, not backed up, never logged       |
| IMPORTANT: §7.8 "admits only RFC 1918 and ULA" ambiguous now that TLS passes to any host                              | Accepted: cleartext only toward the policy's addresses, TLS to any host; no proxy, no redirects, no user CAs                                        |
| MINOR: name resolution and refused classes                                                                            | Accepted: "never loopback or multicast; the system resolver sees the name" (checked in `AddressClassifier`)                                         |
| MINOR: "after a warning" vaguer than the code                                                                         | Accepted: "after a warning the parent confirmed"                                                                                                    |
| MINOR: §9 row, backlog                                                                                                | No change needed                                                                                                                                    |

## Risks / Trade-offs

- [Cleartext on a "local" network that is not trusted (café Wi-Fi, carrier CGNAT counted as local)] → the event content is low-sensitivity by spec; the parent chose plain HTTP; the help text recommends HTTPS or Tailscale.
- [Our own MQTT code has bugs] → publish-only, bounded parser, byte-level tests, manual Mosquitto check; a failure only ever loses a copy.
- [Permissive cleartext config in release] → one factory with an HTTPS-only default, a lint over all socket and HTTP entry points, tests for every policy.
- [Automations trust a copy as if it were the alarm] → help text: the parent device is the alarm; the output is best effort and may repeat an event.

D3 seam (owner decision 2026-12-07): `GuardedConnections.httpClient(policy: AddressPolicy = LanOnly, dns: Dns = Dns.SYSTEM)`. `AddressPolicy` is a closed sealed type (`LanOnly`, `AlertOutput(savedLocal, encrypted, warningConfirmed)`) with no "any" or "public" variant. The wrapping `Dns` classifies every resolved address on every new connection (not only at save time), so a name that moves to a public address is refused; the refusal is an `AddressRefusedException` from the resolver, thrown before any socket exists. The client has `Proxy.NO_PROXY` and no redirects. An `internal` constructor takes a `SocketFactory` so a JVM test can reach a `MockWebServer` on loopback whatever address the check admitted. `ConnectionFactoryGuardTest` keeps failing on construction outside the factory. Test dependency: `mockwebserver3` (JUnit-neutral, version ref of okhttp).

D3 `savedLocal` in the webhook sender (slice 4.4): the sender always passes `savedLocal = true` and sets `warningConfirmed` from the hosts confirmed in the sealed `OutputSettingsStore`, so any internet host is refused until its warning was confirmed once (an edit of the host forgets it); this is the existing `GuardedDns` rule without a second, drifting flag, and the per-host confirmation sits in the sealed file next to the URL instead of the DataStore because it is part of the same secret-bearing record.

## Discarded alternatives

- Baby device as sender (rejected by the owner, 2026-12-05): it lacks the reaction and pause state, and a second sender would double events.
- Unencrypted internet destinations (rejected by the owner, 2026-12-05).
- Trusting user-installed CAs: broadens trust to every CA the user or an MDM installed; a per-destination fingerprint is narrower.
- dBFS level in the payload (owner, 2026-12-05: the meter's 0–100 value, no audio unit).
- Events per tone repeat (owner, 2026-12-05: steps only).
- Persistent queue across restarts: stale copies would mislead automations.
- System trust first, pin as fallback (first draft of D7): a public certificate could take over a pinned destination.
- SPKI pinning: survives renewals silently, but the parent trusted "this certificate".
- Platform-side event mapping (D1 B), core destination check (D2 A), network security config domains (D3 B), connect per event (D4 B), HiveMQ and Paho (D4 C, D).
- A separate factory for alert outputs (D3 seam): a second place that builds clients would let the two rules drift and weaken the one-factory lint; one factory with a closed policy type keeps a single guarded place.
