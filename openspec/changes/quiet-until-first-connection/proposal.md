# Proposal

## Why

Today a parent link that has **never** connected escalates like a lost connection: orange at 20 s, vibration and a full-screen alert at 60 s, and the loud alarm with Do Not Disturb bypass at 180 s (`link-supervision` "Escalation levels"). That raises false alarms in normal evenings:

- the parent device is started before the baby device;
- the wrong saved connection is chosen;
- a further parent device joins later or finds both places taken (`baby-hub-five-parents`).

The owner decided on 2026-12-02: **loud escalation only after the parent device has been connected once since the user started monitoring.** A parent can be expected to check that the connection is really there ("Connected") before relying on it. Until the first connection, the parent device warns quietly and repeatedly, so a parent who put the device away still notices.

This changes the escalation timing, which `alpha-field-test-feedback` and the failure model treat as safety logic. A missed alarm is the worst failure, and a parent who believes they are monitoring is its typical cause. The Critical Reviewer applies (AGENTS.md §6).

## What Changes

- **Before the first connection of a session** (a session starts when the user starts monitoring, or with the automatic start of the default connection):
  - The core emits level 0 and level 1 only.
  - A quiet reminder comes at 60 s and then every 5 minutes, until the link is connected or monitoring stops.
  - Level 2 and level 3 are never reached.
- **Parent feedback before the first connection:**
  - Orange "Not connected yet" from 20 s.
  - On each reminder, one soft tone and a short vibration.
  - A persistent notification "Not monitoring: no connection to the baby device".
  - No full-screen alert, no loud alarm, no Do Not Disturb bypass.
- **After the first connection:**
  - Escalation is unchanged.
  - "Connected since this start" is stored per pairing and survives a process restart or an automatic resume, so a resumed session escalates as before.
- **Copy:** new keys in all locales. The reminder and the notification are critical keys.

**Out of scope:**

- Any change to the escalation after a first connection.
- The baby side (it never sounds).
- Places and joining with several parent devices (`baby-hub-five-parents`, which builds on this change).

**Tier:** T0 (alpha).

**Persona impact:**

- B and A gain fewer false alarms at the start of a night and when moving the baby device.
- The trade-off is a parent who starts monitoring, puts the device away and never gets a connection. That parent no longer gets the loud alarm, only the repeating quiet reminder and the persistent notification.

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `link-supervision`: escalation levels before the first connection of a session; the persisted "connected since this start".
- `connection-status`: the parent's feedback before the first connection (reminder, notification).

Archive order: after `redesign-calm-ui` and `add-connection-alarm-tone`, which change the feedback requirements this change refers to.

## Impact

- **Core (Rust):**
  - The parent `Link` gets a reminder state before the first verify.
  - Level 2 and 3 are gated on "connected since this start".
  - A config input feeds the persisted flag.
  - Vectors, traces, sim scenarios, `ffi`/`wasm` and API snapshots.
- **Platform (Android):** the persisted flag per pairing (set on first verify, cleared on Stop); mapping of the reminder to a soft tone, a short vibration and the persistent notification.
- **Web:** the same mapping in the web parent (Vitest); the flag lives in memory, so it is lost on reload, which means a reload restarts the quiet phase.
- **Copy:** `locales/*.json`, `locales/critical.json`.
- No new dependency or permission.
