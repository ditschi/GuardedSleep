# Vision and Goals

## Mission Statement

GuardedSleep aims to provide a secure, privacy-respecting, open-source baby monitor that works across all major platforms using devices people already own.

## Core Goals

> STATUS: DECIDED -- These are the foundational principles of the project.

### Cross-Platform

The application must work on Android and iOS phones and tablets. Desktop support (Windows, Linux, macOS) is a secondary goal. The same user experience should be available regardless of platform.

### Security and Privacy First

- All communication between devices must be end-to-end encrypted
- Nobody but the two paired devices can hear the audio or read the alerts: no third-party service is in the media or alert path (an encrypted TURN relay, by default the project server's, forwards packets it cannot read)
- Servers see as little as possible: by default the devices find each other through the GuardedSleep project server, which sees network addresses and usage times but never the sound, the alerts or the pairing key, and keeps no IP logs ([AGENTS.md §7.1](../../AGENTS.md))
- The system must work without the project server: each device has an off switch for it, and an own server or the same Wi-Fi works instead
- Users must have full control over their data at all times
- Smart home outputs (`alert-outputs`) are the one exception the parent opts into: the parent device, never the baby device, may send copies of alert events, without media, to one MQTT broker and one webhook that the parent entered; both are off by default and no project server is involved. Local destinations (RFC 1918, 100.64.0.0/10, link-local, ULA) may be in clear; any other only over TLS, after a warning the parent confirmed, because an internet destination is a third party by the parent's own decision. The payload holds event type, time, level, step, whether the parent reacted, pause end, stage, battery percent and a critical flag; MQTT also carries a retained state, an availability flag and, if switched on, Home Assistant discovery documents. No device name, pairing or room id, IP address or audio; the only identifier is a random install id in the MQTT topics, not derived from the pairing and not restored from a backup. TLS trusts the system anchors only (no user CAs) or one pinned leaf certificate per destination, which the parent confirms after a handshake that sends nothing; the MQTT password, webhook URL and pins are sealed under their own Keystore alias, excluded from backup and never logged. Nothing else is covered: no media, no sending from the baby device, no inbound commands or subscriptions, no default or preset destination, no cleartext to a non-local address, no redirects, no more than one broker and one webhook. An output is a copy, never part of the alert chain, and not telemetry ([AGENTS.md §7.1](../../AGENTS.md))

### Open Source and Community-Driven

- The full source code is publicly available and auditable
- Development decisions are documented transparently (see [decisions](../../openspec/changes/archive/README.md))
- Community contributions are welcome and guided by clear documentation

### Usable by Non-Technical People

- Setup must be straightforward (ideally: install, scan QR code, done)
- Daily operation must be simple enough for a sleep-deprived parent at 3 AM
- The system should not require technical knowledge to deploy or maintain
- **Personas and failure expectations** are documented in [personas.md](personas.md), [use-cases.md](use-cases.md), and [failure-model.md](failure-model.md); binding decision: [ADR-009](../../openspec/changes/archive/2026-10-21-adr-009-personas-and-failure-model/design.md) (PROPOSED). Personas are **design and test lenses** (who we do not forget); they **do not** mean different app chrome or divergent primary flows -- the same build must work at home tonight and at a wedding tomorrow. **Engineering and copy priority** still stress Persona B (daily home) so edge cases (A/C) are not silently broken; **runtime behavior** is meant to be **context-aware** (network type, captive portal failure, metered data) per [pairing spec](../../openspec/specs/pairing/spec.md).

### Useful Beyond Privacy

- GuardedSleep must be the better choice even for parents who do not care about privacy: better than an open phone call and better than a dedicated baby monitor, especially at a distance. The arguments and the honest trade-offs are in [why-guardedsleep.md](why-guardedsleep.md).

## App name and store discovery (ASO)

> STATUS: **DECIDED**

**Product / marketing name:** **GuardedSleep – Privacy Baby Monitor**

- **Repository / technical identifiers:** The product is **GuardedSleep**. Workspace npm scope **`@guardedsleep`**, Docker images **`guardedsleep-*`**, and Android application ID **`org.guardedsleep.app`** align with that name. The git repository folder may still be named historically on some checkouts.
- **In-app and store-facing branding:** GuardedSleep, with subtitle/tagline _Privacy Baby Monitor_ where space allows (splash screen, store listings, about screen).

**Store listing:** The full string helps ASO (contains "Privacy", "Baby", "Monitor"). **Note:** Google Play app title length is often limited (~30 characters in many locales). If the full title does not fit, use a shortened **title** (e.g. `GuardedSleep Baby Monitor`) and put _Privacy-first, encrypted…_ in the **short description**, while keeping **GuardedSleep – Privacy Baby Monitor** as the canonical product name in the long description and on the website.

**Will users find the app when searching "baby monitor"?**

- Listing text should still repeat _baby monitor_, _encrypted_, _open source_ in the first lines of the description for search relevance.
- **F-Droid clients (via our own F-Droid repository at beta):** Summary line should include "baby monitor" and "privacy". The F-Droid main repository is `STATUS: DEFERRED` until a from-source build of libwebrtc and JNA is sized; make no public promise of F-Droid main ([ADR-021](../../openspec/changes/archive/2026-10-20-adr-021-offline-lan-topologies-locales-and-distribution/design.md) §3). Wording: "F-Droid clients via our own F-Droid repository; F-Droid main repository later".

## Non-Goals

> STATUS: DECIDED -- Things we explicitly do NOT want to build.

- A commercial product with subscription fees
- A system that requires proprietary hardware
- A cloud-dependent service, or one in which anyone but the paired devices can hear the audio (a TURN relay forwards it only end-to-end encrypted)
- A video monitor to keep watching -- GuardedSleep never streams a continuous picture: it should tell parents when to act, not keep them watching a sleeping child while they are out with other people. Video, if it ever comes, is only part of an alert ([why](why-guardedsleep.md#why-audio-only-no-video); owner, 2026-12-05)
- A general-purpose surveillance tool -- this is specifically for child monitoring by parents/caregivers
- **Guaranteed alarm delivery when the parent receiver device is off, crashed, or out of battery** -- GuardedSleep follows the same contract as classic hardware baby monitors: the caregiver must notice the **missing receiver-side status** (see [failure-model.md](failure-model.md) and [ADR-009](../../openspec/changes/archive/2026-10-21-adr-009-personas-and-failure-model/design.md)). Mitigations are: persistent parent-side indicators, one-tap reconnect without touching the baby unit, and Phase 2 multi-parent failover -- not acoustic alarms on the baby unit and not cloud/SMS/VoIP alarm paths.
