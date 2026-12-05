# Design

## Context

See proposal.md (Why) and the specs (`alert-outputs`, `parent-alerts`). Facts the design builds on:

- `rework-noise-alerting` gives the core the alert events this change copies (`AlertToneDue` with the volume step, `StartPause`, `PauseEnded`, `NoiseAlertEnded { reacted }`); the connection alarm stages come from link supervision, the baby battery from the device status messages (`protocol/device_status.rs`, `link/event.rs`), the deliberate stop from the authenticated stop.
- The core already depends on `serde_json` (protocol). It has no clock: time stamps come from the platform with each input.
- Android `platform` already has OkHttp (signaling), Keystore-sealed files (`pairing/SealedJsonFile.kt`, `PairingCipher.kt`) and DataStore for settings. The parent role runs in the foreground `MonitorService`, which keeps network access in Doze.
- Today release builds forbid cleartext (`usesCleartextTraffic` placeholder); `add-offline-lan` plans a permissive network security config plus one guarded connection factory (AGENTS.md §7.8). This change needs the same factory with a second policy.

## Goals / Non-Goals

**Goals:**

- One source of truth for which events go out and what they contain (core, with vectors).
- One pure, testable destination check (core); the platform only resolves names and opens sockets.
- No path by which an output can delay, replace or weaken the local alert.

**Non-Goals:**

- QoS guarantees: delivery is best effort with a bound (3 tries, 50 events).
- Inbound control, several destinations of a kind, the web client, the baby device as sender (proposal, Out of scope).

## Decisions

### D1 Where events and payloads are made

- A: the core maps its own alert, link and status events to an `OutputEvent` (type plus fields) and renders the JSON payload and the Home Assistant discovery documents; the platform adds nothing but the time stamp it passed in.
  - Pros: one mapping for any future client; Rust vectors and an insta snapshot of discovery; the order "alert effects, then output effects" in one core step is testable in `gs-scenario`.
  - Cons: a new `ffi` surface (`api.txt` diff) for a feature that only Android uses today.
- B: the platform maps the contract models (`ParentMonitorState`) to payloads in Kotlin.
  - Pros: no core or binding change.
  - Cons: a second interpretation of alert state outside the core (AGENTS.md §5.1: safety-adjacent logic lives once); the "steps only, no tone repeats" rule and the reacted flag would be re-derived from UI state.
- Recommendation: A. The core emits `OutputEvent` effects after the alert effects of the same input; the platform enqueues them only when at least one output is on.

### D2 Destination check

- A: a pure core function `classify(scheme, resolved addresses) -> Allowed | AllowedAfterWarning | Refused(reason)` with vectors (address class × scheme); the platform calls it at save time and at every connection with the addresses it just resolved, and connects only to those checked addresses.
  - Pros: the rule from the specs lives in one place with negative vectors; DNS rebinding is closed because the socket goes to the checked literal, not to a second resolution.
  - Cons: the core learns IP address classes (still no I/O).
- B: Kotlin check in the connection factory.
  - Pros: next to the sockets.
  - Cons: the `add-offline-lan` check (RFC 1918 and ULA only) and this one would drift apart; harder to vector-test across bindings.
- Recommendation: A. A host name is local only when **every** resolved address is local; one public address makes it an internet destination. 100.64.0.0/10 counts as local (owner, 2026-12-05); loopback, multicast, unspecified and documentation ranges are refused.

### D3 Connection factory and cleartext

- A: extend the guarded connection factory planned by `add-offline-lan` with a policy parameter: `LanOnly` (LAN listener: RFC 1918 and ULA literals) and `AlertOutput` (D2 classification, cleartext only for local). The network security config becomes permissive in release; a lint test forbids constructing `OkHttpClient`, `Socket` or `SSLSocket` outside the factory.
  - Pros: one place enforces cleartext; matches the planned §7.8 rule.
  - Cons: release builds can technically open cleartext anywhere the code allows; the guard moves from the platform config to our code and its lint.
- B: a network security config with `domain-config` entries for local names.
  - Pros: the system enforces it.
  - Cons: the config cannot express address ranges or Tailscale names (the reason §7.8 already chose A).
- Recommendation: A. Whichever of the two changes lands first brings the factory, the permissive config and the lint; the other adds its policy.

### D4 MQTT client

- A: a minimal publish-only MQTT 3.1.1 client in Kotlin `platform`: CONNECT (user, password, keep-alive 60 s), PUBLISH QoS 1 for events (PUBACK means delivered) and QoS 1 retained for state and discovery, PINGREQ, DISCONNECT; sockets from the factory.
  - Pros: no dependency; about 300 lines covering exactly the packets we send; full control over sockets, TLS and pinning; JVM tests against a byte-level fake broker.
  - Cons: protocol code we own; no MQTT 5, no subscribe (not needed: no inbound commands).
- B: HiveMQ MQTT client.
  - Pros: maintained, complete.
  - Cons: pulls Netty and RxJava (megabytes, a large dependency graph) for a publish-only use.
- C: Eclipse Paho Java `mqttv3`.
  - Pros: small, accepts a `SocketFactory`.
  - Cons: no release since 2020; its Android service is abandoned.
- Recommendation: A, with one manual check against Mosquitto in the spike-free verification (task list) and the byte-level fake in CI. Each event is one connection-reuse attempt: the client keeps the connection while monitoring and reconnects lazily on the next event, never in a loop of its own.

### D5 Webhook sender

OkHttp from the factory, `POST` with `Content-Type: application/json`, 5 s connect and 5 s read timeout, no redirects (a redirect could leave the checked destination), any 2xx is delivered, everything else is a failure with its code.

### D6 Delivery queue

One bounded queue per output in `platform` (50 events, oldest dropped), tries at about 0, 5 and 15 s, then drop. The queue lives in memory only: events are not persisted across a process death (a stale alert copy after a restart would mislead an automation). The local alert never awaits the queue: the alert effect runs first in the service's effect loop, the enqueue is a non-blocking offer, sending happens on an I/O dispatcher.

### D7 Certificates

A custom `X509TrustManager` per destination: first the system default trust manager (system CAs only; Android excludes user CAs for this app's target SDK) plus the standard host name check; if that fails and a fingerprint is pinned for the destination, the leaf certificate's SHA-256 must equal it (host name and issuer are then ignored, by the owner's decision); if nothing is pinned, the failure carries the fingerprint for the "Trust this certificate" dialog. A changed leaf on a pinned destination is refused until trusted again.

### D8 Secrets and settings

MQTT password, the whole webhook URL and the pinned fingerprints live in one Keystore-sealed file (`SealedJsonFile`), excluded from backup in the existing backup rules; host, port, prefix, discovery flag and the random install id (128 bits, base32, generated once) live in DataStore. Logs name the output kind and the failure class only ("webhook: timeout", "mqtt: refused not local"); the log canary covers the scenario with a known password and URL.

### D9 Readiness and status

The platform keeps per output the time of the last failed alert event and the last delivery; the readiness item is the lowest priority and clears on the next delivered event or test event. No notification channel is involved.

## Privacy and security effect

- **§7.1 amendment (the reason for the mandatory reviews):** add to AGENTS.md §7.1: "Exception: the parent device may send copies of alert events to one MQTT broker and one webhook that the parent entered (`alert-outputs`): local destinations (RFC 1918, 100.64.0.0/10, ULA, link-local) also in clear, any other only over TLS after a warning; the payload holds event type, time, level, step, stage or battery percent and nothing that identifies a person or device. An output is a copy, never part of the alert chain." The same sentence goes into the privacy section of `docs/concept/vision.md`.
- **What leaves the device:** only to the parent-entered destination, only the event fields of the spec; to an internet destination that is a third party the parent chose, which is why the warning names it.
- **What stays:** no PSK, pairing or room id, device names, IPs or audio in any payload (spec, canary); secrets sealed with a hardware-backed key, never backed up (§7.2 spirit).
- **Layers:** core (event mapping, payload rendering, destination classification; sans-IO, no new I/O dependency, `serde_json` already present), `ffi` (new types, api snapshot), `platform` (factory, MQTT, webhook, queue, trust manager, storage), `app` (settings screen, dialogs from contract models only).

## Role reviews

Critical Reviewer and Security/Privacy Architect findings and answers: see the section "Review findings" below (filled after the reviews).

## Risks / Trade-offs

- [Cleartext on a "local" network that is not trusted (café Wi-Fi, carrier CGNAT counted as local)] → the event content is low-sensitivity by spec; the parent chose plain HTTP; the help text recommends HTTPS or Tailscale.
- [Our own MQTT code has bugs] → publish-only, byte-level tests, manual Mosquitto check; a failure only ever loses a copy.
- [Permissive cleartext config in release] → one factory, lint against direct construction, tests for both policies.
- [Automations trust a copy as if it were the alarm] → help text: the parent device is the alarm; the output is best effort.

## Discarded alternatives

- Baby device as sender (rejected by the owner, 2026-12-05): it lacks the reaction and pause state, and a second sender would double events.
- Unencrypted internet destinations (rejected by the owner, 2026-12-05).
- Trusting user-installed CAs: broadens trust to every CA the user or an MDM installed; a per-destination fingerprint is narrower.
- dBFS level in the payload (owner, 2026-12-05: the meter's 0–100 value, no audio unit).
- Events per tone repeat (owner, 2026-12-05: steps only).
- Persistent queue across restarts: stale copies would mislead automations.
- Platform-side event mapping (D1 B), Kotlin destination check (D2 B), network security config domains (D3 B), HiveMQ and Paho (D4 B, C).
