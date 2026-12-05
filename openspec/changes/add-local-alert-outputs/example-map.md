# Example map

<!-- Draft of 2026-12-05. Owner answers so far: sender = parent device; destinations = local free,
internet only over HTTPS/TLS with a warning; payload = event type, time, level and step; Tailscale
counts as local; the parent can trust a certificate (the feature is for experienced users, who are
expected to know what they do). All proposals in the questions were accepted by the owner on 2026-12-05 (retry 3 tries
0/5/15 s, queue 50, level 0–100, UTC ISO 8601, random install id, steps only, whole URL secret,
hint on the first failed alert event, warning per new host); the examples follow them. -->

## Rule: An output never delays, replaces or weakens the parent's own alert.

### Examples

- proposed: Webhook at `http://192.168.1.20:8123/api/webhook/gs` does not answer (timeout). A noise alert starts at t = 0: screen, vibration and warning tone start at t = 0 exactly as without an output; the send is given up after 3 tries (t ≈ 0, 5 s, 15 s).
- proposed: MQTT broker unreachable for the whole night: every alert behaves as specified in `parent-alerts`; no output failure ever raises an alarm, vibration or sound.
- proposed (failure): 200 events queue up while the broker is down (a long night with many steps): the queue keeps at most 50 events, drops the oldest, and the alert timing is unchanged.

### Questions

- [x] Retry policy: 3 tries at 0 / 5 / 15 s, then drop? Or keep "noise alert started" until delivered for up to 2 minutes? 3 tries, then drop (owner, 2026-12-05).
- [x] Queue limit 50 events? Accepted as proposed (owner, 2026-12-05).

### Seam

Core: host simulation (`gs-scenario`) for the order "alert first, output event after"; Kotlin acceptance DSL over `TestPhones` with a fake sender for the platform queue.

## Rule: A destination is allowed in clear only when it is local; any other destination needs encryption and a one-time warning.

### Examples

- proposed: `http://192.168.1.20:8123/...` → allowed without warning.
- proposed: `http://homeassistant.local:8123/...` resolving to `192.168.1.20` → allowed without warning.
- proposed: `mqtt://[fd12:3456::10]:1883` (ULA) → allowed without warning.
- proposed: `https://my-ha.example.org/api/webhook/gs` → allowed after the warning "Alerts will leave your home network" is confirmed once.
- proposed (failure): `http://my-ha.example.org/...` (public, no TLS) → refused when saving, with "Use https for addresses outside your home network".
- proposed (attack): `http://ha.lan` resolved to `192.168.1.20` when saved, later resolves to `203.0.113.5` → the send is refused at that connection, nothing leaves the device, Settings shows the hint.
- confirmed: `http://100.101.102.103:8123/...` (Tailscale, 100.64.0.0/10) → allowed without warning, like a home address (owner, 2026-12-05).
- proposed: `http://ha.tail1234.ts.net:8123/...` (Tailscale MagicDNS) resolving to `100.101.102.103` → allowed without warning.
- proposed: `https://192.168.1.20:8123/...` with a self-signed certificate → the first connection (save or "Send test event") shows the certificate's SHA-256 fingerprint and "Trust this certificate"; after the parent confirms, the fingerprint is pinned for this destination.
- proposed (attack): a pinned destination later presents a different certificate → the send is refused, Settings shows "Certificate changed" with the new fingerprint to trust again; nothing is sent before the parent confirms.
- proposed (failure): a certificate that is valid for a public CA but whose host name does not match → refused with "Certificate error" (only an explicit trust by fingerprint overrides host name and issuer checks).
- proposed (failure): `http://127.0.0.1:8080/...` → refused (loopback is not a home-network device).

### Questions

- [x] Is 100.64.0.0/10 (Tailscale, CGNAT) local? Yes, local (owner, 2026-12-05). Accepted side effect: a carrier CGNAT address is also treated as local; such addresses are not reachable from the internet.
- [x] Self-signed certificates: the parent can trust a certificate (owner, 2026-12-05: the feature is for experienced users). Proposed mechanism: trust by SHA-256 fingerprint, pinned per destination (examples above); the system's user-installed CAs stay untrusted.
- [x] Should the warning repeat when the destination changes? Proposal: yes, once per new host. Accepted as proposed (owner, 2026-12-05).

### Seam

Core: Rust unit tests with vectors for the pure destination check (address class × scheme → allowed / warn / refused); Kotlin DSL for "resolve at every connection".

## Rule: The parent device sends a fixed set of events with type, time, level and step, and nothing that identifies a person or device.

### Examples

- proposed: noise alert starts at 03:12:05 with level 62 on the meter's 0–100 scale → `{"event":"noise_alert_started","ts":"2026-12-05T03:12:05Z","level":62}`.
- proposed: volume step 2 at 03:12:47 → `{"event":"volume_step","ts":"…","step":2,"level":70}`.
- proposed: alert ends after Pause → `{"event":"noise_alert_ended","ts":"…","reacted":true}` followed by `{"event":"pause_started","ts":"…","until":"…"}`.
- proposed: connection alarm stage 3 → `{"event":"connection_alarm","ts":"…","stage":3}`.
- proposed: baby device battery 14 % → `{"event":"baby_battery_low","ts":"…","percent":14}`.
- proposed (failure): no payload ever contains a device name, the pairing or room id, an IP address, audio, or a cause word; checked by a payload schema test and the log canary.
- proposed: MQTT topics `guardedsleep/<random install id>/event` (JSON as above) and `…/state` (retained: idle, alert, paused, connection_alarm), with Home Assistant discovery for one binary sensor "Noise alert", one sensor "Volume step" and one sensor "Connection".

### Questions

- [x] Is the level in dBFS acceptable, or a 0–100 scale as on the level meter? Proposal: the meter's 0–100 value (no audio unit leaks). 0–100 accepted (owner, 2026-12-05).
- [x] Time in UTC ISO 8601? Proposal: yes. Accepted as proposed (owner, 2026-12-05).
- [x] Is a random per-install id in the topic acceptable (several parents on one broker)? It is not derived from the pairing. Accepted as proposed (owner, 2026-12-05).
- [x] Does each volume step and each tone repeat get an event, or only steps? Proposal: steps only. Accepted as proposed (owner, 2026-12-05).

### Seam

Core: Rust unit tests and vectors for the event → payload mapping; insta snapshot of the Home Assistant discovery config.

## Rule: Output secrets are stored encrypted and never leave the device except to their destination.

### Examples

- proposed: MQTT password and webhook URL are stored encrypted with a Keystore key; Android backup excludes them; after a restore the parent re-enters them.
- proposed (failure): a debug log of a failed send shows "webhook: timeout", never the URL, its token or the password.

### Questions

- [x] Does the whole webhook URL count as a secret (Home Assistant webhook ids are the credential)? Proposal: yes. Accepted as proposed (owner, 2026-12-05).

### Seam

Kotlin DSL / JVM tests in `apps/android/platform/src/test` plus the log canary.

## Rule: A failing output is visible but quiet.

### Examples

- proposed: the first alert event after the webhook stops answering fails all 3 tries → Settings › Smart home shows "Last delivery failed at 03:14"; the readiness list shows a low-priority hint; no notification, sound or vibration.
- proposed: "Send test event" → shows "Delivered" or the failure reason (not reachable, refused: not local and not encrypted, certificate error, rejected by the server with code 401).

### Questions

- [x] Hint after 10 minutes of failures, or after the first failed alert event? The first failed alert event (owner, 2026-12-05).

### Seam

Kotlin DSL over `TestPhones` with a fake sender.
