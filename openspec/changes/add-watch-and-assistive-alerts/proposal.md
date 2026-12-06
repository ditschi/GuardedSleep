# Proposal

## Why

A parent with the phone in a bag or pocket, or a parent who is hard of hearing, can miss a noise alert even when the parent device does everything right. Many parents already wear a smartwatch, and hearing-impaired parents already own bed shakers, light alarms and hearing aids that react to the phone. GuardedSleep's alert notifications are built for the phone only: the alarm channels are silent on purpose (the app vibrates and plays itself), every notification alerts only once, and the alert keeps the screen on. Each of these may stop a watch, a bed shaker app or Android's flash notifications from reacting (to be measured; see the spike). The owner decided on 2026-12-05 to make the parent's notifications work for these devices, without a watch app.

Decided by the owner (2026-12-05): **the watch is always an extension of the parent device.** It never makes a setting safer: the risk rule of `rework-noise-alerting` (a setting without sound is risky) stays as it is, and no preset relies on a watch. This change touches no architecture or security model; the core concept of the alert chain stays.

## What Changes

- **Spike first (time-boxed, one day):** measure what reaches the wrist today and with each fix below on the Wear OS emulator paired with an Android emulator, and Android flash notifications on the owner's phone. The owner has no smartwatch, bed shaker or light alarm (2026-12-05): Galaxy Watch, Garmin, Gadgetbridge and assistive devices are covered by their documentation and stay named untested. Each hypothesis (silent channel, alert once, screen on, actions) gets a measured answer; the rest of the change is cut to what the measurements support.
- **Wrist-ready alert notifications** (Android parent): the noise alert notification alerts at its start and every 20 s after it, at most 5 times and whatever the preset (a small core step clock, because the tone steps do not exist without sound), and the connection alarm notification alerts again at escalation levels 2 and 3, so a watch vibrates with every step, not once; the alert is visible on the watch with the actions Pause and Listen, which act on the parent device. The phone's own sound, vibration and screen stay exactly as specified.
- **Setting "Also alert on my watch and wearables"** (on by default, help line "Does not affect Bluetooth headphones or hearing aids"): off keeps alert notifications on the parent device only (for example for a watch shared with someone else). The notification text follows the existing rules: noise only, never a cause; the lock-screen version shows no detail.
- **Assistive devices:** bed shakers, light alarms and Android flash notifications are supported as far as they follow phone notifications (no own driver or pairing); what works is listed in the help text from the spike results. Devices driven by a smart home are covered by `add-local-alert-outputs`.
- **Hearing aids:** shown like any Bluetooth output, by the device name the parent knows ("Alerts on Bluetooth: Phonak Audéo"); no "hearing aid" label or technical term (owner, 2026-12-05: everyone recognises their own device's name, and Android cannot reliably tell hearing aids from earbuds). The readiness item names the Bluetooth output the same way instead of saying "headphones" and stays a warning, because hearing aids are often taken off at night, with a "Keep Bluetooth" choice per device for parents who rely on them. Every Bluetooth output type counts as Bluetooth, so the existing minimum start step applies to hearing aids too.
- **Test alert:** asks, when alerts on paired devices are on, whether the watch or the assistive device reacted (Yes, No, I have no other device); the answer is shown only, it changes no setting.
- **Accessibility analysis:** the design records which parent needs (deaf, deafblind, hard of hearing, low vision, photosensitivity, deep sleeper, motor limits, cognitive load, screen reader) each path covers and which gaps stay, so the UX role can review it.

**Tier:** T0 (alpha), applied after `rework-noise-alerting` (it defines the tone steps, Pause and Listen).

**Out of scope:** a Wear OS app or any Google Play Services dependency (backlog `IDEA`: watch app with a "parent device lost" alarm); a watch as a parent device (multi-parent, `DEFERRED`); own BLE drivers for bed shakers; the web client (browser notifications reach a watch through the same system bridge, but there is no change to them here); a preset that counts the watch as sound.

**Persona impact** (`docs/concept/personas.md`):

- **A (event)** is served first: with "Vibrate only" or "Vibrate first" at a party, the wrist vibrates at every step. Trade-off: none for the phone; a watch that is out of range stays silent, which is why it never makes a setting safer.
- **B (daily home)**: a parent sleeping with a watch or a bed shaker, and hearing-impaired parents, are served. Trade-off: a watch that buzzes on every step may disturb a partner; the setting turns it off.
- **C (hardware recycler)**: not affected.

## Capabilities

### New Capabilities

### Modified Capabilities

- `parent-alerts`: alert notifications re-alert every 20 s (at most 5 times) and per connection escalation level and offer Pause and Listen on paired devices; the setting for paired devices; Bluetooth outputs (hearing aids included) named by device name in the readiness item, with "Keep Bluetooth"; the test alert question.

## Impact

- Core: one event `NotificationRealertDue` in the noise housekeeping tick and its `ffi` export (`just api-snapshot`).
- Android `platform`: `AlertNotifications`, `AlertChannels` (possibly a separate channel for paired devices, decided by the spike), the readiness item naming, the test alert sheet; `app` settings row.
- `locales/*.json` (setting, readiness wording, test question, help text).
- Spike notes and the accessibility analysis in `design.md`; `docs/backlog.md` (the smartwatch `IDEA` is picked up and removed; the watch app stays an `IDEA`).
