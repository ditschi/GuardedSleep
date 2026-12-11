# Proposal

## Why

Field use by the owner (2026-12-10) showed two faults in the parent's night flow:

- After a talk, a new talk is denied for at least 10 s (`talk-back` "Talk cooldown and budget"). A finger that slips off mid-sentence leaves the parent unable to finish the sentence. A parent talks because they already heard the child ("I'm on my way"); what they need next is to hear the child, and 10 s of listening is over before they are out of bed.
- A pause started while the gentle-alert window is open leaves the window open, so the monitor shows "Paused until …" and "Gentle alerts until …" at the same time. In that state the parent cannot pause the gentle phase in a way the screen confirms.

This changes core safety logic (the talk cooldown, the acknowledgment of a noise event by the after-talk listen, the gentle window), so the Critical Reviewer role applies (AGENTS.md §6). Three user personas were interviewed on 2026-12-10 (a tired first-time parent, a safety-minded parent sharing nights with a second parent device, a grandparent babysitter); their must-haves shaped the rules in `example-map.md`.

## What Changes

- **Talk cooldown removed.** A new talk may start at once after the previous one ends; the 500 ms deliberate hold, the per-link request rate (1/s), the 30 s talk limit and the budget (at most 90 s of paused noise detection in any 10 minutes, across all parent links) stay. **BREAKING** for the wire: the `cooldown` deny reason is no longer sent (old parents still parse it).
- **After-talk listening lasts 60 s instead of 10 s**, shows a countdown with a Stop control, restarts its countdown after each release, ends with one short vibration, and leaves an existing deliberate listen alone.
- **After-talk listening no longer acknowledges a running noise event.** When the 60 s end and the noise event is still running, that parent's normal alert chain starts. The talk press itself keeps acknowledging the event while the parent talks.
- **A pause closes the gentle-alert window.** The window opens again only by the existing rule (a pause that ends through quiet).
- **Pause on a running soft alert** is confirmed by a guard test on the alert screen and the notification.

Out of scope: an extend (+60 s) control, ending the after-talk listen on screen lock, a single always-visible "listening / alerts on" sentence (belongs to `simplify-navigation`), the lock-screen status view (backlog `IDEA`).

Tier: **T0** (alpha).

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `talk-back`: "Talk cooldown and budget" becomes "Talk budget" (no cooldown); "Half duplex" and "After-talk listening is shown apart from sending" change from 10 s to 60 s with Stop; new requirements "After-talk listening does not acknowledge", "Talk never silences other parents or fault alarms" and "After-talk listen is felt at its end and survives the lock".
- `parent-alerts`: new requirements "Pause a soft alert" and "A pause closes the gentle window" (no double banner, no restore after a restart).
- `audio-monitoring`: "Noise pause is bounded and shown" points to the renamed "Talk budget".

## Impact

- Rust core: `talk` arbitration (cooldown constant and deny path), `link/talk_flow.rs` (after-talk listen length, no acknowledgment, re-alert at its end), `link/noise_event.rs` / `soft_window.rs` (pause closes the window, new `SoftWindowClosed`-style event or cleared state); vectors and simulation scenarios.
- Bindings: the deny-reason enum keeps `Cooldown` for parsing; the façade API snapshots may change.
- Android and web: the after-talk tile (60 s countdown, Stop), end vibration, new copy in `locales/*.json`; the gentle banner follows the core state.
- Persona impact: serves Persona B (Alltags-Eltern, nightly use) and the grandparent babysitter of Persona A; trades off a longer worst-case alert delay under deliberately chained talks (bounded by the budget, see design).
