# Proposal

## Why

The UX and logic review of 2026-12-19 (`docs/reviews/2026-12-19-ux-and-logic-review/README.md`, §2 and §5) found that a parent cannot say in one sentence how the parent device is quieted and when it alerts again. Today five mute concepts exist (Pause with six endings, the gentle window, Listen that acknowledges for up to 60 min, "I'm going to the child", after-talk listening), each with its own timer and its own return. Stage 1 made the states visible; the causes that remain come from the rules themselves (review causes 1, 2 and 9, findings F3, F4, F8, F15, F19).

This change replaces them with two named states that both end by themselves toward alerting. It changes a core concept (how a noise alert is quieted) and adds the one exception to "a connection alarm cannot be muted", so the Critical Reviewer role is applied.

Tier: T0 (alpha). Persona impact (`docs/concept/personas.md`): serves the sleep-deprived parent at night (one button, one time, one return rule) and the parent who takes the parent device into the child's room at bedtime; trades off parents who listen all evening (Listen now ends at a shown time and must be extended) and parents who relied on the "2 min quiet" early end of a pause.

## What Changes

- **Quiet** replaces Pause: one duration, one extension step, and two ways back only (the shown time, or sustained crying). Removed: the end after 2 min of quiet, the end on a weak connection, Undo, and the two restart kinds. **BREAKING** for the pause rules of `parent-alerts`.
- **Listen** becomes Quiet with the room audio on: same timer, same ways back, announced end. It no longer acknowledges events for up to 60 min.
- **Second parent:** Quiet tapped during an alert tells the other parent device, which goes silent for a short, shown time and then alerts again. The separate "I'm going to the child" button goes.
- **With the child:** a second state for the time the parent device is in the child's room: no sound and no vibration for noise, no breakthrough; at its end the device asks and, without an answer, alerts again. During this state the connection alarm vibrates and shows on the screen only.
- **Gentle start:** one fixed rule after every Quiet and every "With the child": for a fixed time an alert starts with screen and vibration and sound follows after sustained noise. Not switchable.
- **Talk:** a running talk is Quiet while it runs and for a short time after; a refused talk changes nothing.

Out of scope: the alert styles and settings clean-up (stage 3: two styles, removal of custom delays, "Vibrate only" and "Screen only"), one surface for alert and monitor, automatic same-room detection, any change on the baby device's noise gate, wire changes beyond what the second-parent notice needs.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `parent-alerts`: pause rules become the Quiet rules; "With the child"; gentle start; second-parent notice; Listen and talk interaction with alerts.
- `audio-monitoring`: Listen ends by the Quiet timer.
- `talk-back`: a running talk is Quiet; a refused talk changes nothing.
- `link-supervision`: the connection alarm vibrates only during "With the child".

## Impact

Core (`guardedsleep-core`: pause and escalation logic, events, vectors, traces, simulation scenarios), both bindings and their API snapshots, Android platform and UI, web platform and UI, `locales/*.json` (critical keys in 20 locales), acceptance glossary and DSL for `parent-alerts`. No new dependency, no change to the privacy guardrails.
