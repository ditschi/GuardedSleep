# Example map

<!-- Confirmed by the owner on 2026-12-05 ("go ahead"). Owner answers: sender = parent device; destinations = local free,
internet only over HTTPS/TLS with a warning; payload = event type, time, level and step; Tailscale
counts as local; the parent can trust a certificate (the feature is for experienced users, who are
expected to know what they do). All proposals in the questions were accepted by the owner on 2026-12-05 (retry 3 tries
0/5/15 s, queue 50, level 0–100, UTC ISO 8601, random install id, steps only, whole URL secret,
hint on the first failed alert event, warning per new host); the examples follow them.
The Critical Reviewer and Security/Privacy Architect reviews (2026-12-05) added the examples marked
examples now marked `confirmed (review)`; the owner confirmed them and the open points I6 and I7 on 2026-12-05
("all good"). -->

## Rule: An output never delays, replaces or weakens the parent's own alert.

### Examples

- confirmed: Webhook at `http://192.168.1.20:8123/api/webhook/gs` does not answer (timeout). A noise alert starts at t = 0: screen, vibration and warning tone start at t = 0 exactly as without an output; the send is given up after 3 tries (t ≈ 0, 5 s, 15 s). (owner, 2026-12-05)
- confirmed: MQTT broker unreachable for the whole night: every alert behaves as specified in `parent-alerts`; no output failure ever raises an alarm, vibration or sound. (owner, 2026-12-05)
- confirmed (failure): 200 events queue up while the broker is down (a long night with many steps): the queue keeps the 50 newest events, drops the 150 oldest, and the alert timing is unchanged. (owner, 2026-12-05)
- confirmed (review): 5 events are queued for `http://192.168.1.20:8123/...` and the parent changes the URL to `http://192.168.1.30:8123/...` → the 5 queued events are dropped and never sent to either address; monitoring stop, role change and process end drop the queue too.

### Questions

- [x] Retry policy: 3 tries at 0 / 5 / 15 s, then drop? Or keep "noise alert started" until delivered for up to 2 minutes? 3 tries, then drop (owner, 2026-12-05).
- [x] Queue limit 50 events? Accepted as proposed (owner, 2026-12-05).

### Seam

Core: host simulation (`gs-scenario`) for the order "alert first, output event after"; Kotlin acceptance DSL over `TestPhones` with a fake sender for the platform queue.

## Rule: A destination is allowed in clear only when it is local; any other destination needs encryption and a one-time warning.

### Examples

- confirmed: `http://192.168.1.20:8123/...` → allowed without warning. (owner, 2026-12-05)
- confirmed: `http://homeassistant.local:8123/...` resolving to `192.168.1.20` → allowed without warning. (owner, 2026-12-05)
- confirmed: `mqtt://[fd12:3456::10]:1883` (ULA) → allowed without warning. (owner, 2026-12-05)
- confirmed: `https://my-ha.example.org/api/webhook/gs` → allowed after the warning "Alerts will leave your home network" is confirmed once. (owner, 2026-12-05)
- confirmed (failure): `http://my-ha.example.org/...` (public, no TLS) → refused when saving, with "Use https for addresses outside your home network". (owner, 2026-12-05)
- confirmed (attack): `http://ha.lan` resolved to `192.168.1.20` when saved, later resolves to `203.0.113.5` → the send is refused at that connection, nothing leaves the device, Settings shows the hint. (owner, 2026-12-05)
- proposed (review, attack): `https://ha.lan` saved as local later resolves to `203.0.113.5` → nothing is sent until the parent confirms "Alerts will leave your home network".
- proposed (review, attack): the webhook answers with a redirect to `https://203.0.113.5/collect` → not followed; failure "rejected by the server with code 302".
- confirmed: `http://100.101.102.103:8123/...` (Tailscale, 100.64.0.0/10) → allowed without warning, like a home address (owner, 2026-12-05).
- confirmed: `http://ha.tail1234.ts.net:8123/...` (Tailscale MagicDNS) resolving to `100.101.102.103` → allowed without warning. (owner, 2026-12-05)
- confirmed: `https://192.168.1.20:8123/...` with a self-signed certificate → the first connection (save or "Send test event") shows the certificate's SHA-256 fingerprint and "Trust this certificate"; confirmed (review): the first connection ends after the TLS handshake and sends no request, URL or password before trust; after the parent confirms, the fingerprint is pinned for this destination. (owner, 2026-12-05)
- confirmed (attack): a pinned destination later presents a different certificate (confirmed (review): even one from a public issuer) → the send is refused, Settings shows "Certificate changed" with the new fingerprint to trust again; nothing is sent before the parent confirms. (owner, 2026-12-05)
- confirmed (failure): a certificate that is valid for a public CA but whose host name does not match → refused with "Certificate error" (only an explicit trust by fingerprint overrides host name and issuer checks), for the webhook and for MQTT over TLS. (owner, 2026-12-05)
- confirmed: a trusted fingerprint whose certificate names another host → sends succeed while exactly that certificate is presented (the override of the example above). (owner, 2026-12-05)
- confirmed (failure): `http://127.0.0.1:8080/...` → refused (loopback is not a home-network device). (owner, 2026-12-05)

### Questions

- [x] Is 100.64.0.0/10 (Tailscale, CGNAT) local? Yes, local (owner, 2026-12-05). Accepted side effect: a carrier CGNAT address is also treated as local; such addresses are not reachable from the internet.
- [x] Self-signed certificates: the parent can trust a certificate (owner, 2026-12-05: the feature is for experienced users). Proposed mechanism: trust by SHA-256 fingerprint, pinned per destination (examples above); the system's user-installed CAs stay untrusted.
- [x] Should the warning repeat when the destination changes? Proposal: yes, once per new host. Accepted as proposed (owner, 2026-12-05).

### Seam

Core: Rust unit tests with vectors for the pure destination check (address class × scheme → allowed / warn / refused); Kotlin DSL for "resolve at every connection".

## Rule: The parent device sends a fixed set of events with type, time, level and step, and nothing that identifies a person or device.

### Examples

- confirmed: noise alert starts at 03:12:05 with level 62 on the meter's 0–100 scale → `{"event":"noise_alert_started","ts":"2026-12-05T03:12:05Z","level":62}`. (owner, 2026-12-05)
- confirmed: volume step 2 at 03:12:47 → `{"event":"volume_step","ts":"…","step":2,"level":70}`. (owner, 2026-12-05)
- confirmed: alert ends after Pause → `{"event":"noise_alert_ended","ts":"…","reacted":true}` followed by `{"event":"pause_started","ts":"…","until":"…"}`. (owner, 2026-12-05)
- confirmed: connection alarm stage 3 → `{"event":"connection_alarm","ts":"…","stage":3}`. (owner, 2026-12-05)
- confirmed: baby device battery low → `{"event":"baby_battery_low","ts":"…","percent":…}`. (owner, 2026-12-05) Confirmed (review): the example value becomes 10 %, because the baby sends its battery in steps of 5 (`device_status.rs`) and 14 % never reaches the parent; the event follows the core's existing warning (below 15 % not charging, or below 5 %; once per crossing) and carries `"critical":false|true`.
- confirmed (review): "Send test event" at 21:00:00 → `{"event":"test","ts":"2026-12-05T21:00:00Z"}`.
- confirmed (review): the event set is cut to the confirmed examples: no `sound_started`, `pause_ended` or `baby_device_stopped` events (the retained state shows pause and connection).
- confirmed (failure): no payload ever contains a device name, the pairing or room id, an IP address, audio, or a cause word; checked by a payload schema test and the log canary. (owner, 2026-12-05)
- confirmed: MQTT topics `guardedsleep/<random install id>/event` (JSON as above) and `…/state` (retained: idle, alert, paused, connection_alarm), with Home Assistant discovery for one binary sensor "Noise alert", one sensor "Volume step" and one sensor "Connection". (owner, 2026-12-05)
- confirmed (review): the parent device's battery runs out → the broker publishes `offline` on `…/availability` (last will) within 90 s; Home Assistant shows the sensors unavailable instead of a stale "idle".
- confirmed (review): output or discovery turned off, or the prefix changed → the old retained state, availability and discovery messages are cleared first.

### Questions

- [x] Is the level in dBFS acceptable, or a 0–100 scale as on the level meter? Proposal: the meter's 0–100 value (no audio unit leaks). 0–100 accepted (owner, 2026-12-05).
- [x] Time in UTC ISO 8601? Proposal: yes. Accepted as proposed (owner, 2026-12-05).
- [x] Is a random per-install id in the topic acceptable (several parents on one broker)? It is not derived from the pairing. Accepted as proposed (owner, 2026-12-05).
- [x] Does each volume step and each tone repeat get an event, or only steps? Proposal: steps only. Accepted as proposed (owner, 2026-12-05).

### Seam

Core: Rust unit tests and vectors for the event → payload mapping; insta snapshot of the Home Assistant discovery config.

## Rule: Output secrets are stored encrypted and never leave the device except to their destination.

### Examples

- confirmed: MQTT password and webhook URL are stored encrypted with a Keystore key; Android backup excludes them; after a restore the parent re-enters them. (owner, 2026-12-05) Confirmed (review): the other output settings and the install id are excluded too, so a restored device starts with outputs off and a new install id; the check is a test on the backup and data extraction rules.
- confirmed (failure): a debug log of a failed send shows "webhook: timeout", never the URL, its token or the password. (owner, 2026-12-05)

### Questions

- [x] Does the whole webhook URL count as a secret (Home Assistant webhook ids are the credential)? Proposal: yes. Accepted as proposed (owner, 2026-12-05).

### Seam

Kotlin DSL / JVM tests in `apps/android/platform/src/test` plus the log canary.

## Rule: A failing output is visible but quiet.

### Examples

- confirmed: the first alert event after the webhook stops answering fails all 3 tries → Settings › Smart home shows "Last delivery failed at 03:14"; the readiness list shows a low-priority hint; no notification, sound or vibration. (owner, 2026-12-05)
- confirmed: "Send test event" → shows "Delivered" or the failure reason (not reachable, refused: not local and not encrypted, certificate error, rejected by the server with code 401). (owner, 2026-12-05)

### Questions

- [x] Hint after 10 minutes of failures, or after the first failed alert event? The first failed alert event (owner, 2026-12-05).

### Seam

Kotlin DSL over `TestPhones` with a fake sender.
