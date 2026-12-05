# Proposal

## Why

Today a parent link that has **never** connected escalates like a lost connection: orange at 20 s, vibration and a full-screen alert at 60 s, and the loud alarm with Do Not Disturb bypass at 180 s (`link-supervision` "Escalation levels"). That raises false alarms in normal evenings:

- the parent device is started before the baby device;
- the wrong saved connection is chosen;
- a further parent device joins later or finds both places taken (`baby-hub-five-parents`).

The owner decided on 2026-12-02: **loud escalation only after the parent device has been connected once since the user started monitoring.** A parent can be expected to check that the connection is really there ("Connected") before relying on it. Until the first connection, the parent device warns quietly and repeatedly, so a parent who put the device away still notices.

**Timing amended on 2026-12-05 (owner).** The first timing (a quiet reminder at 60 s, then every 5 minutes) was too sparse for a parent who is waiting for the connection, and it never asked the parent to decide. The owner replaced it with a denser, rising chain that ends in a prompt at 5 minutes ("Time to act now, or end monitoring"), and added a short positive tone on every successful connection so the parent hears that it worked without looking at the screen. The 2026-12-02 rule stays: no level 2 or 3, no loud alarm, no Do Not Disturb bypass before the first connection.

This changes the escalation timing, which `alpha-field-test-feedback` and the failure model treat as safety logic. A missed alarm is the worst failure, and a parent who believes they are monitoring is its typical cause. The Critical Reviewer applies (AGENTS.md §6).

## What Changes

- **Before the first connection of a session** (a session starts when the user starts monitoring, or with the automatic start of the default connection). The core emits level 0 and level 1 only, never level 2 or 3, and runs one **not-connected chain** from the chain start (the run start, or a tap on "Keep trying"):
  - a soft tone at 15 s and then every 15 s until 2 minutes (15, 30, 45, 60, 75, 90, 105, 120 s);
  - then a soft tone every 30 s (150, 180, 210, 240, 270 s);
  - at 5 minutes (300 s) a more urgent tone, distinct from the soft one, and a prompt: "Time to act now, or end monitoring", with two actions, "Keep trying" and "Stop monitoring";
  - "Keep trying" restarts the whole chain from the start (15 s, 15 s, ...); "Stop monitoring" ends the session.
- **A short positive tone on every successful connection** (owner, 2026-12-05: on every connection, not only after an audible warning): three rising notes, under 1 second, at about half the volume of the soft tone, played when the link becomes connected (pin-proven and alive).
- **Parent feedback before the first connection:**
  - Orange "Not connected yet" from 20 s.
  - A persistent notification "Not monitoring: no connection to the baby device".
  - No full-screen alert, no loud alarm, no Do Not Disturb bypass.
  - Open owner questions (design "Open questions"): what happens after 5 minutes if the prompt is not answered, whether the prompt is a full-screen alert or a heads-up notification, vibration, what "Keep trying" does to the notification and the orange state.
- **Not decided here:** a button such as "I'm going to the baby device" with a fixed pause. The owner rejected it (a pause that ends either rings in the nursery or wakes the partner later); see design "Discarded alternatives".
- **After the first connection:**
  - Escalation is unchanged.
  - "Connected since this start" is stored per pairing and survives a process restart or an automatic resume, so a resumed session escalates as before.
- **Copy:** new keys in all locales (added in the tasks, not in this proposal): the notification, the prompt headline and its two actions. All are critical keys.

**Out of scope:**

- Any change to the escalation after a first connection.
- The baby side (it never sounds).
- Places and joining with several parent devices (`baby-hub-five-parents`, which builds on this change).

**Tier:** T0 (alpha).

**Persona impact:**

- B and A gain fewer false alarms at the start of a night and when moving the baby device.
- The trade-off is a parent who starts monitoring, puts the device away and never gets a connection. That parent no longer gets the loud alarm, only the soft tones, the urgent tone with its prompt, and the persistent notification.
- A parent who is waiting hears the tone chain and the positive tone; a partner in the same room hears them too. This is why the cadence thins out after 2 minutes and the positive tone is short and half volume.

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `link-supervision`: escalation levels before the first connection of a session; the persisted "connected since this start".
- `connection-status`: the parent's feedback before the first connection (tone chain, urgent prompt, notification) and the positive tone on connection.

Archive order: after `redesign-calm-ui` and `add-connection-alarm-tone`, which change the feedback requirements this change refers to.

## Impact

- **Core (Rust):**
  - The parent `Link` gets the not-connected chain before the first verify, with a `KeepTrying` command that restarts it.
  - Three tone recipes in the core next to the `add-connection-alarm-tone` recipes: soft (reused), urgent and positive.
  - Level 2 and 3 are gated on "connected since this start".
  - A config input feeds the persisted flag.
  - Vectors, traces, sim scenarios, `ffi`/`wasm` and API snapshots.
- **Platform (Android):** the persisted flag per pairing (set on first verify, cleared on Stop); mapping of the chain events to the tones, the 5-minute prompt with its two actions and the persistent notification; the positive tone on connection.
- **Web:** the same mapping in the web parent (Vitest); the flag lives in memory, so it is lost on reload, which means a reload restarts the quiet phase.
- **Copy:** `locales/*.json`, `locales/critical.json`.
- No new dependency or permission.
