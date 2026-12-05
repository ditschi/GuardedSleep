## Purpose

Sends a copy of the parent device's alert events to one MQTT broker and one webhook that the parent enters, so the parent's own home automation can react, without ever changing or delaying the parent device's own alert.

## ADDED Requirements

### Requirement: Output settings

The Android parent device SHALL offer, under Settings › Advanced › "Smart home", one MQTT output (host, port, optional user and password, optional TLS, topic prefix, Home Assistant discovery on by default) and one webhook output (one URL, HTTP POST with a JSON body). Both SHALL be off by default. Each SHALL offer "Send test event", which reports "Delivered" or the reason of the failure. Only the parent device SHALL send output events.

#### Scenario: Test event reports the result

- **WHEN** the parent taps "Send test event" on an output
- **THEN** the screen shows "Delivered", or the reason: not reachable, refused because the address is not local and not encrypted, certificate error, or rejected by the server with its status code (for example 401)

### Requirement: An output never delays the alert

The parent device SHALL start its own alert (screen, vibration, sound) exactly as `parent-alerts` specifies, whatever state an output is in. An output SHALL send only after the local alert has started, and no output failure SHALL ever raise an alarm, a vibration or a sound.

#### Scenario: Webhook times out during an alert

- **WHEN** the webhook at `http://192.168.1.20:8123/api/webhook/gs` does not answer and a noise alert starts at t = 0
- **THEN** screen, vibration and warning tone start at t = 0 exactly as without an output, and the send is given up after 3 tries at about t = 0, 5 s and 15 s

#### Scenario: Broker unreachable all night

- **WHEN** the MQTT broker is unreachable for the whole night
- **THEN** every alert behaves as specified in `parent-alerts`, and no output failure raises an alarm, a vibration or a sound

### Requirement: Bounded delivery

Each output event SHALL be tried at most 3 times, at about 0, 5 and 15 seconds after it was queued, and then dropped. Each output SHALL queue at most 50 events; when the queue is full, the oldest event SHALL be dropped.

#### Scenario: Long outage fills the queue (failure)

- **WHEN** 200 events arise while the broker is down during a long night with many steps
- **THEN** the queue holds at most 50 events, the oldest are dropped, and the alert timing is unchanged

### Requirement: Destination classes

A destination SHALL be local when it is a private IPv4 address (RFC 1918), the shared address space 100.64.0.0/10 (Tailscale), an IPv6 ULA or link-local address, or a host name that resolves only to such addresses. A local destination MAY use plain HTTP or MQTT. Any other destination SHALL use HTTPS or MQTT over TLS and SHALL be saved only after the parent confirms a warning, once per new host. Loopback SHALL be refused.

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

The parent device SHALL resolve the destination and apply the destination classes again at every connection, and SHALL send nothing when the result no longer allows the saved scheme.

#### Scenario: Host name moves to a public address (attack)

- **WHEN** `http://ha.lan` resolved to `192.168.1.20` when it was saved and later resolves to `203.0.113.5`
- **THEN** the send is refused at that connection, nothing leaves the device, and Settings shows the failure hint

### Requirement: Certificate trust by fingerprint

An encrypted destination SHALL pass the system's certificate checks (public issuer and matching host name), or the parent SHALL have trusted its certificate's SHA-256 fingerprint for this destination. A trusted fingerprint SHALL be pinned for the destination. User-installed certificate authorities SHALL NOT be trusted.

#### Scenario: Self-signed certificate trusted once

- **WHEN** `https://192.168.1.20:8123/...` presents a self-signed certificate at the first connection (save or "Send test event")
- **THEN** the screen shows the certificate's SHA-256 fingerprint and "Trust this certificate", and after the parent confirms, the fingerprint is pinned for this destination

#### Scenario: Pinned certificate changes (attack)

- **WHEN** a destination with a pinned fingerprint presents a different certificate
- **THEN** the send is refused, Settings shows "Certificate changed" with the new fingerprint to trust again, and nothing is sent before the parent confirms

#### Scenario: Host name does not match (failure)

- **WHEN** a destination presents a certificate from a public issuer whose host name does not match, and no fingerprint is trusted for it
- **THEN** the connection is refused with "Certificate error"

### Requirement: Output events and payload

The parent device SHALL send these events: noise alert started, sound started, volume step, noise alert ended (with whether the parent reacted), pause started and ended, connection alarm stage, baby device battery low or critical, baby device stopped, test. Each payload SHALL be JSON with the event type, a UTC ISO 8601 time stamp and only the fields of that event (level 0–100, step, pause end, stage, battery percent). A tone repeat within a step SHALL NOT be an event.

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

- **WHEN** the baby device reports 14 % battery
- **THEN** the payload is a `baby_battery_low` event with `"percent":14`

### Requirement: Payload identifies no one

No output payload, topic or discovery message SHALL contain a device name, the pairing or room id, an IP address, audio, or a word for a cause of a noise.

#### Scenario: Payload carries no identifying data (failure)

- **WHEN** every event type is rendered for a pairing with a known PSK and device names
- **THEN** no payload, topic or discovery message contains a device name, the pairing or room id, an IP address, audio or a cause word, and the log canary finds the PSK nowhere

### Requirement: MQTT topics and Home Assistant discovery

The MQTT output SHALL publish events to `<prefix>/<install id>/event` and a retained state (idle, alert, paused, connection_alarm) to `<prefix>/<install id>/state`, where the prefix defaults to `guardedsleep` and the install id is random per installation and not derived from the pairing. With discovery on, it SHALL announce one binary sensor "Noise alert", one sensor "Volume step" and one sensor "Connection".

#### Scenario: Topics and discovery

- **WHEN** the MQTT output is on with the default prefix and discovery on
- **THEN** events go to `guardedsleep/<random install id>/event`, the retained state to `guardedsleep/<random install id>/state`, and Home Assistant discovers the binary sensor "Noise alert" and the sensors "Volume step" and "Connection"

### Requirement: Output secrets

The MQTT password and the whole webhook URL SHALL be stored encrypted with a hardware-backed key, SHALL be excluded from Android backup, and SHALL NOT appear in logs, notifications or crash output.

#### Scenario: Secrets survive no backup

- **WHEN** the parent device is restored from an Android backup
- **THEN** the MQTT password and the webhook URL are absent and the parent enters them again

#### Scenario: Failed send logs no secret (failure)

- **WHEN** a webhook send fails with a timeout and the debug log is read
- **THEN** it shows "webhook: timeout" and never the URL, its token or the password

### Requirement: Failing output is quiet

When all tries of an alert event fail, Settings › Smart home SHALL show the time of the last failed delivery. A failing output SHALL NOT raise a notification, a sound or a vibration.

#### Scenario: First failed alert event shows the time

- **WHEN** the first alert event after the webhook stops answering fails all 3 tries, at 03:14
- **THEN** Settings › Smart home shows "Last delivery failed at 03:14", and no notification, sound or vibration follows
