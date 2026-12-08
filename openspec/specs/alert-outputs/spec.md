# alert-outputs Specification

## Purpose

Sends a copy of the parent device's alert events to one MQTT broker and one webhook that the parent enters, so the parent's own home automation can react, without ever changing or delaying the parent device's own alert.

## Requirements

### Requirement: Output settings

The Android parent device SHALL offer, under Settings › Advanced › "Smart home", one MQTT output (host, port, optional user and password, optional TLS, topic prefix, Home Assistant discovery on by default) and one webhook output (one URL, HTTP POST with a JSON body). Both SHALL be off by default. Each SHALL offer "Send test event", which reports "Delivered" or the reason of the failure. Only the parent device SHALL send output events.

#### Scenario: Test event reports the result

- **WHEN** the parent taps "Send test event" on an output
- **THEN** the screen shows "Delivered", or the reason: not reachable, refused because the address is not local and not encrypted, certificate error, or rejected by the server with its status code (for example 401)

### Requirement: An output never delays the alert

The parent device SHALL start its own alert (screen, vibration, sound) exactly as `parent-alerts` specifies, whatever state an output is in. An output SHALL send only after the local alert has started, and no output failure SHALL ever raise an alarm, a vibration or a sound.

#### Scenario: Webhook times out during an alert

- **WHEN** the webhook at `http://192.168.1.20:8123/api/webhook/gs` does not answer and a noise alert starts at t = 0
- **THEN** screen, vibration and warning tone start at t = 0 exactly as without an output, and the send is given up after 3 tries at t = 0, 5 s and 15 s (±1 s) on the test clock

#### Scenario: Broker unreachable all night

- **WHEN** the MQTT broker is unreachable for the whole night
- **THEN** every alert behaves as specified in `parent-alerts`, and no output failure raises an alarm, a vibration or a sound

### Requirement: Bounded delivery

Each output event SHALL be tried at most 3 times, at 0, 5 and 15 seconds after it was queued, each try bounded to 5 seconds, and then dropped. Each output SHALL queue at most 50 events; when the queue is full, the oldest event SHALL be dropped. Delivery is at least once: a retried event MAY arrive twice or out of order, and its time stamp SHALL be the time of the event, not of the send.

#### Scenario: Long outage fills the queue (failure)

- **WHEN** 200 events arise while the broker is down during a long night with many steps
- **THEN** the queue holds the 50 newest events, the 150 oldest are dropped, and the alert timing is unchanged

### Requirement: Output lifecycle

Outputs SHALL send only while a parent session runs. When monitoring stops, the role changes, the app process ends, or an output is turned off or its destination edited, its queued events SHALL be dropped and never sent to the new destination. Editing the scheme, host or port SHALL delete a trusted fingerprint. Queue and delivery status SHALL live in memory only.

#### Scenario: Destination edited while events are queued (failure)

- **WHEN** 5 events are queued for `http://192.168.1.20:8123/...` and the parent changes the URL to `http://192.168.1.30:8123/...`
- **THEN** the 5 queued events are dropped, nothing is sent to either address for them, and only later events go to the new address

### Requirement: Destination classes

A destination SHALL be local when it is a private IPv4 address (RFC 1918), the shared address space 100.64.0.0/10 (Tailscale), an IPv4 or IPv6 link-local address, an IPv6 ULA, or a host name that resolves only to such addresses. A local destination MAY use plain HTTP or MQTT. Any other destination SHALL use HTTPS or MQTT over TLS and SHALL be saved only after the parent confirms a warning, once per new host. Loopback, unspecified, multicast and broadcast addresses SHALL be refused.

#### Scenario: Private address allowed in clear

- **WHEN** the parent saves `http://192.168.1.20:8123/...`
- **THEN** it is saved without a warning

#### Scenario: Local host name allowed in clear

- **WHEN** the parent saves `http://homeassistant.local:8123/...`, which resolves to `192.168.1.20`
- **THEN** it is saved without a warning

#### Scenario: ULA broker allowed in clear

- **WHEN** the parent saves `mqtt://[fd12:3456::10]:1883`
- **THEN** it is saved without a warning

#### Scenario: Tailscale address counts as local

- **WHEN** the parent saves `http://100.101.102.103:8123/...`
- **THEN** it is saved without a warning, like a home address

#### Scenario: Tailscale name counts as local

- **WHEN** the parent saves `http://ha.tail1234.ts.net:8123/...`, which resolves to `100.101.102.103`
- **THEN** it is saved without a warning

#### Scenario: Internet destination over HTTPS after the warning

- **WHEN** the parent saves `https://my-ha.example.org/api/webhook/gs`
- **THEN** it is saved only after the parent confirms the warning "Alerts will leave your home network"

#### Scenario: Internet destination in clear refused (failure)

- **WHEN** the parent saves `http://my-ha.example.org/...`
- **THEN** saving is refused with "Use https for addresses outside your home network"

#### Scenario: Loopback refused (failure)

- **WHEN** the parent saves `http://127.0.0.1:8080/...`
- **THEN** saving is refused, because loopback is not a device in the home network

### Requirement: Destination checked at every connection

The parent device SHALL resolve the destination and apply the destination classes at every connection, SHALL connect only to the addresses it checked, and SHALL send nothing when the result no longer allows the saved scheme, or when an encrypted destination saved as local now resolves to the internet and the parent has not confirmed the warning for it.

#### Scenario: Host name moves to a public address (attack)

- **WHEN** `http://ha.lan` resolved to `192.168.1.20` when it was saved and later resolves to `203.0.113.5`
- **THEN** the send is refused at that connection, nothing leaves the device, and Settings shows the failure hint

#### Scenario: Encrypted local host moves to the internet (attack)

- **WHEN** `https://ha.lan` was saved as local and later resolves to `203.0.113.5`
- **THEN** nothing is sent, and Settings asks the parent to confirm the warning "Alerts will leave your home network" before the output sends again

#### Scenario: Redirect is not followed (attack)

- **WHEN** the webhook answers a send with a redirect to `https://203.0.113.5/collect`
- **THEN** the redirect is not followed, nothing is sent to it, and the failure reason is "rejected by the server with code 302"

### Requirement: Certificate trust by fingerprint

An encrypted destination without a trusted fingerprint SHALL pass the system's certificate checks (system issuers only, matching host name). The parent MAY trust a certificate's SHA-256 fingerprint for a destination (scheme, host and port); then only that fingerprint SHALL be accepted there, whatever its issuer, host name or dates. Before trust, the connection SHALL send nothing but the TLS handshake.

#### Scenario: Self-signed certificate trusted once

- **WHEN** `https://192.168.1.20:8123/...` presents a self-signed certificate at the first connection (save or "Send test event")
- **THEN** the connection ends after the TLS handshake without sending the request, the screen shows the certificate's SHA-256 fingerprint and "Trust this certificate", and after the parent confirms, the fingerprint is pinned for this destination

#### Scenario: Pinned certificate changes (attack)

- **WHEN** a destination with a pinned fingerprint presents a different certificate, even one from a public issuer
- **THEN** the send is refused, Settings shows "Certificate changed" with the new fingerprint to trust again, and nothing is sent before the parent confirms

#### Scenario: Host name does not match (failure)

- **WHEN** a destination presents a certificate from a public issuer whose host name does not match, and no fingerprint is trusted for it
- **THEN** the connection is refused with "Certificate error", for the webhook and for MQTT over TLS

#### Scenario: Trusted fingerprint overrides the host name

- **WHEN** the parent has trusted the fingerprint of a certificate whose host name does not match the destination
- **THEN** sends to that destination succeed while it presents exactly that certificate

### Requirement: Output events and payload

The parent device SHALL send these events: noise alert started, volume step, noise alert ended (with whether the parent reacted), pause started, connection alarm stage, baby device battery low (with whether it is critical), and test. Each payload SHALL be JSON with the event type, a UTC ISO 8601 time stamp and only the fields of that event (level 0–100 as on the level meter, step, pause end, stage, battery percent, critical). A tone repeat within a step SHALL NOT be an event.

#### Scenario: Noise alert started payload

- **WHEN** a noise alert starts at 03:12:05 UTC with level 62 on the meter's 0–100 scale
- **THEN** the payload is `{"event":"noise_alert_started","ts":"2026-12-05T03:12:05Z","level":62}`

#### Scenario: Volume step payload

- **WHEN** the alert reaches volume step 2 at 03:12:47 UTC with level 70
- **THEN** the payload is `{"event":"volume_step","ts":"2026-12-05T03:12:47Z","step":2,"level":70}`

#### Scenario: Alert ended by Pause

- **WHEN** the parent ends a noise alert with Pause
- **THEN** a `noise_alert_ended` event with `"reacted":true` is sent, followed by a `pause_started` event with the pause end in `until`

#### Scenario: Connection alarm stage payload

- **WHEN** the connection alarm reaches stage 3
- **THEN** the payload is a `connection_alarm` event with `"stage":3`

#### Scenario: Baby battery low payload

- **WHEN** the core reports the baby device's low battery at 10 %, not critical
- **THEN** the payload is a `baby_battery_low` event with `"percent":10` and `"critical":false`, sent once per warning of the core

#### Scenario: Test event payload

- **WHEN** the parent taps "Send test event" at 21:00:00 UTC
- **THEN** the payload is `{"event":"test","ts":"2026-12-05T21:00:00Z"}`

### Requirement: Payload identifies no one

Each payload SHALL contain only the fields its event type lists. No payload, topic or discovery message SHALL contain a device name, the pairing or room id, an IP address or audio; the only identifier SHALL be the random install id in the MQTT topics.

#### Scenario: Payload carries no identifying data (failure)

- **WHEN** every event type is rendered for a pairing with known device names and room id
- **THEN** each payload has exactly the fields of its event type, and no payload, topic or discovery message contains a device name, the room id, an IP address or audio

### Requirement: MQTT topics and Home Assistant discovery

The MQTT output SHALL publish under `<prefix>/<install id>/` (prefix `guardedsleep` by default; install id random, not derived from the pairing): events to `event`, a retained state (idle, alert, paused, connection_alarm) to `state`, and a retained availability (online; offline as last will) to `availability`. With discovery on, it SHALL announce a binary sensor "Noise alert" and sensors "Volume step" and "Connection" bound to the availability.

#### Scenario: Topics and discovery

- **WHEN** the MQTT output is on with the default prefix and discovery on
- **THEN** events go to `guardedsleep/<random install id>/event`, the retained state to `guardedsleep/<random install id>/state`, and Home Assistant discovers the binary sensor "Noise alert" and the sensors "Volume step" and "Connection"

#### Scenario: Parent device disappears

- **WHEN** the parent device loses its connection to the broker without disconnecting, for example because its battery ran out
- **THEN** the broker publishes `offline` to the availability topic within 90 s, and the discovered sensors show as unavailable instead of a stale "idle"

#### Scenario: Output turned off clears the broker

- **WHEN** the parent turns the MQTT output or its discovery off, or changes the prefix
- **THEN** the old retained state, availability and discovery messages are cleared with empty retained messages before the change takes effect

### Requirement: Output secrets

The MQTT password, the whole webhook URL and the trusted fingerprints SHALL be stored encrypted with a hardware-backed key of their own, SHALL be excluded from Android backup and device transfer together with the other output settings, and SHALL NOT appear in logs, notifications or crash output, including network error messages.

#### Scenario: Backup rules exclude the output settings

- **WHEN** the backup and data extraction rules of the release build are read
- **THEN** both exclude the sealed output secrets and the output settings, so a restored device starts with outputs off and a new install id

#### Scenario: Failed send logs no secret (failure)

- **WHEN** a webhook send fails with a timeout or a refused connection and the debug log and the shown failure reason are read
- **THEN** they show only the output kind and failure class, for example "webhook: timeout", and never the URL, its host or address, its token or the password

### Requirement: Failing output is quiet

When all tries of an alert event fail, Settings › Smart home SHALL show the time of the last failed delivery until the app process ends or a later event is delivered. A failing output SHALL NOT raise a notification, a sound or a vibration.

#### Scenario: First failed alert event shows the time

- **WHEN** the first alert event after the webhook stops answering fails all 3 tries, at 03:14
- **THEN** Settings › Smart home shows "Last delivery failed at 03:14", and no notification, sound or vibration follows
