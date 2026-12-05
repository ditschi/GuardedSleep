# Proposal

## Why

Parents want GuardedSleep alerts to reach the rest of their home: a bedroom light that flashes, a bed shaker, a Home Assistant automation (owner, 2026-12-05). Today an alert ends at the parent device's screen, speaker and vibration motor. A local output to MQTT (with Home Assistant discovery) and a generic webhook lets the parent's own automation react without GuardedSleep knowing any vendor.

This change alters the **security model**: AGENTS.md §7.1 says no third party sits in the media or alert path. The owner decided (2026-12-05) that the parent device may send alert events to a destination the parent enters, freely to a local address and to an internet address only over HTTPS with a warning. That needs an amendment of §7.1, so the Critical Reviewer and the Security Architect roles are mandatory (AGENTS.md section 6). The output is a **copy** of an alert, never part of the alert chain: the parent device alerts exactly as before, whether the output works or not.

## What Changes

- **Sender:** only the parent device sends (owner, 2026-12-05). It knows the full alert state (preset, pause, reaction, connection alarm). The baby device sends nothing new.
- **Two output kinds** in Settings › Advanced › "Smart home": an MQTT broker (host, port, optional user and password, optional TLS, topic prefix; Home Assistant MQTT discovery on by default) and a webhook (one URL, HTTP POST, JSON). Both are off by default; each has a "Send test event" button.
- **Destinations:** a local address (private IPv4 per RFC 1918, the Tailscale range 100.64.0.0/10, IPv6 ULA, IPv4 or IPv6 link-local, or a host name that resolves only to such addresses, for example `homeassistant.local` or a Tailscale name) may use plain HTTP or MQTT without TLS; any other destination is accepted only over HTTPS or MQTT over TLS, after a warning that the event leaves the home network (once per new host). Loopback, multicast and unspecified addresses are refused. The check runs again at every connection and the socket goes only to the checked addresses, so a host name that later resolves to a public address is refused when it is not encrypted, and needs the warning again when it is.
- **Certificates:** an encrypted destination passes the system's certificate checks, or the parent trusts its SHA-256 fingerprint once, which is then pinned for that destination (owner, 2026-12-05: the feature is for experienced users); a pinned destination accepts only that certificate. Before trust, nothing but the TLS handshake is sent. A changed certificate is refused until the parent trusts it again; user-installed certificate authorities are not trusted.
- **Events and payload** (owner, 2026-12-05: event type, time, level and step; UTC ISO 8601 time, level on the meter's 0–100 scale): noise alert started, volume step, noise alert ended (reacted or not), pause started, connection alarm stage, baby device battery low (with a critical flag), test. Each carries the event type, a time stamp, and where it applies the noise level and the volume step. No device names, no pairing id, no audio, no IP addresses, no cause of a noise (the app detects loudness only). MQTT adds a retained state and an availability topic with a last will, so a dead parent device shows as unavailable in Home Assistant.
- **Supplementary, never blocking:** outputs run after the local alert has started and never delay or replace it; a failed send is tried 3 times (about 0, 5 and 15 s) and then dropped, with at most 50 queued events per output, delivered at least once (a retry may repeat an event); the queue is dropped when monitoring stops or the destination changes; the first alert event that fails all tries shows a quiet hint in Settings and in the readiness list, never an alarm.
- **Secrets:** the MQTT password and a webhook URL (which may carry a token) are stored encrypted with a hardware-backed key; they never appear in logs, notifications or backups; the other output settings are not backed up either.
- **Security amendment:** AGENTS.md §7.1 and the privacy section of the vision get the parent-entered output as the one allowed exception, with the rules above; §7.8 names the connection policies; §9 gets a row.

**Tier:** T0 (alpha), applied after `rework-noise-alerting` (its core events are the source) and after task 2.2 of `add-offline-lan` (the guarded connection factory).

**Out of scope:** the web client (a browser cannot open MQTT over TCP and a webhook from a page meets CORS; backlog `IDEA`); sending from the baby device; inbound commands (pausing or listening from Home Assistant); a native Home Assistant integration or add-on; cloud services by name (IFTTT, ntfy, Pushover) beyond what a parent enters as an HTTPS webhook; several destinations of one kind; audio or pictures.

**Persona impact** (`docs/concept/personas.md`):

- **B (daily home)** is served: a home with Home Assistant or a broker gets a flashing light or a bed shaker in the bedroom. Trade-off: one more advanced setting; it is hidden under Advanced and off by default.
- **A (event)**: little use; a local destination is not reachable away from home, an HTTPS destination is (with the warning).
- **C (hardware recycler)**: not affected; the baby device is unchanged.
- **Hearing-impaired parents** gain a way to drive lights and bed shakers they already own; covered in the accessibility analysis of `add-watch-and-assistive-alerts`.

## Capabilities

### New Capabilities

- `alert-outputs`: copies of parent alert events to a parent-entered MQTT broker or webhook: settings, destination rules, event set and payload, delivery and failure handling, secret storage.

### Modified Capabilities

- `parent-alerts`: the readiness list gains a quiet, lowest-priority hint for a failing output; no other alert requirement changes (outputs never change the alert chain).

## Impact

- Core (Rust, sans-IO): a pure function maps alert events to output events and renders the event JSON; vectors; `ffi` snapshot.
- Android `platform`: one address classification shared with `add-offline-lan`, a third policy of its guarded connection factory (which this change follows), a minimal publish-only MQTT client (no new dependency), the webhook sender on the existing OkHttp, bounded retry queue, Keystore-encrypted secrets, Home Assistant discovery documents; settings screen under Advanced; readiness item.
- `locales/*.json` (setting, warning, hints), AGENTS.md §7.1, `docs/concept/vision.md` privacy section, `docs/backlog.md`.
