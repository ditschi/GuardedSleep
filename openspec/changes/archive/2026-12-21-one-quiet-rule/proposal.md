# Proposal

## Why

The UX and logic review of 2026-12-19 (`docs/reviews/2026-12-19-ux-and-logic-review/README.md`, §2 and §5) found that a parent cannot say in one sentence how the parent device is quieted and when it alerts again. Today five mute concepts exist (Pause with six endings, the gentle window, Listen that acknowledges for up to 60 min, "I'm going to the child", after-talk listening), each with its own timer and its own return. Stage 1 made the states visible; the causes that remain come from the rules themselves (review causes 1, 2 and 9, findings F3, F4, F8, F15, F19).

This change replaces them with Quiet (this device, short), a short Listen, and two states for a parent in the child's room ("With the child" and "Staying with the child"); each ends toward alerting by a stated rule. It changes a core concept (how a noise alert is quieted) and adds the one exception to "a connection alarm cannot be muted", so the Critical Reviewer role is applied.

Tier: T0 (alpha). Persona impact (`docs/concept/personas.md`): serves the sleep-deprived parent at night (one button, one time, one return rule) and the parent who takes the parent device into the child's room at bedtime; serves the couple with two parent devices (one parent goes or stays, the other sleeps on); trades off parents who listen all evening (Listen ends after 60 s unless extended) and parents who relied on the "2 min quiet" early end of a pause.

## What Changes

- **Quiet** replaces Pause: 10 min, "+10 min" per tap with at most 30 min remaining, and two ways back only (the shown time, or a breakthrough after sustained crying, which starts the full alert). Removed: the end after 2 min of quiet, the end on a weak connection, Undo, the 5 and 30 min choices and the two restart kinds. Quiet is private to its device. **BREAKING** for the pause rules of `parent-alerts`.
- **Listen** becomes a short check: 60 s, "+1 min" per tap, a Stop button. It silences nothing and no longer acknowledges events for up to 60 min; noise during Listen alerts at once with screen and vibration.
- **Talk:** silent while the button is held; the release starts the same Listen. The separate after-talk rule goes; a refused talk changes nothing.
- **With the child** ("I'm going to the child"): one button and one state for the parent who goes to the child. This device and the other parent device are silent for noise; the device asks "Still with the child?" at intervals and, without an answer, both alert again. It replaces the 3 min claim. During this state the connection alarm vibrates and shows on the screen only, on this device.
- **Staying with the child:** the parent sleeps in the child's room. Both parent devices stay silent for noise, the staying device stays connected so that its loss is noticed, and "No longer with the child" restores both. Nets: a lost connection of more than 60 s, a question during long noise with an alert on the other parent device after 5 min without an answer, one question after 8 h, and "Alerts on" on the other parent device. The button needs a hold, with an arm-and-confirm alternative for a screen reader. Hub ceilings bound every state. A web parent follows the state but does not start one.
- **Quiet under a child state:** while the other parent is with the child, a running Quiet does not count toward its breakthrough; it counts again from the end of that state.
- **Gentle start:** one fixed rule after Quiet ended at its time only: for 10 min an alert starts with screen and vibration, and room audio follows after sustained noise. Not switchable. After a child state, whatever its end reason, and after a breakthrough the alert is normal (owner, 2026-12-20).
- **Behaviour reversal:** today a breakthrough ends a pause into a soft alert and a pause that ended by quiet opens the gentle window. Here the breakthrough becomes a full alert, and only the time end of Quiet opens the gentle start.
- **Audio-monitoring carry-overs:** the requirements on event numbers and re-reports are re-cut because the claim correlation goes. The old claim-correlation scenarios have no successor: the other parent's core is silent for every event while it holds a child state.

Out of scope: the alert styles and settings clean-up (stage 3: two styles, removal of custom delays, "Vibrate only" and "Screen only"), one surface for alert and monitor, automatic same-room detection, any change on the baby device's noise gate, a "how careful" setting, actions from the lock screen.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `parent-alerts`: pause rules become the Quiet rules; "With the child" and "Staying with the child" across two parent devices (replaces the claim); gentle start; Listen and talk interaction with alerts.
- `audio-monitoring`: Listen is a 60 s check with extension and Stop.
- `talk-back`: the release starts a Listen; a refused talk changes nothing.
- `link-supervision`: the connection alarm vibrates only on the device that is with the child; a parent link lost for more than 60 s ends the other parent device's silence.

## Impact

Core (`guardedsleep-core`: pause and escalation logic, events, vectors, traces, simulation scenarios), both bindings and their API snapshots, Android platform and UI, web platform and UI, `locales/*.json` (critical keys in 20 locales), acceptance glossary and DSL for `parent-alerts`, one new hub state (the child-state lease, replacing the per-event claim) and four new data-channel messages between the parent devices through the baby device (`child_state`, `child_state_result`, `child_state_other`, `child_state_seen`; the four claim messages go). The hub sets the ceilings; the other parent's core owns its silence. The gentle-window length setting and the platform's Listen timer are removed. No new dependency, no change to the privacy guardrails: the other parent's device name is added by the baby hub from its proven store (a parent never sends one), shown in the app only, kept in memory and never logged, and travels only on the trusted, pinned data channel; messages may be up to 512 bytes.
