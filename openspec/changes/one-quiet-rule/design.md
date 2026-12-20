# Design

## Context

Review: `docs/reviews/2026-12-19-ux-and-logic-review/README.md` (§2 causes 1, 2 and 9; §5 stage 2; §8). The owner confirmed every example in `example-map.md` on 2026-12-19.

What the code does today (parent link core, `crates/guardedsleep-core/src/link/`):

- **Pause** (`noise_event.rs`, `state.rs`, `constants.rs`): 10 min default, 5/10/30 min choices, 30 min cap, an 8 s Undo window, and four endings: its time, 120 s of quiet, connection level 1 or higher, and the breakthrough (60 s loud within 120 s, `LoudAccumulator`).
- **Gentle window** (`soft_window.rs`): opens only when a pause ended by quiet; its length is a setting (5, 10, 20, 30 min); sound follows after 20 s loud within 60 s.
- **Listen:** a toggle. The core marks the running event as acknowledged (`on_set_listen`); the 60 min limit is a platform timer (`Policy.kt` `LISTEN_MAX_MS`), which breaks the layer rule of AGENTS.md §5.1.
- **After-talk listen** (`talk_flow.rs`): 60 s with its own tile, its own Stop and a vibration at its end.
- **Claim** (`link/claim.rs`, `hub/claim.rs`): "I'm going to the child" exists only during a running alert with a second parent connected. The hub relays it per noise event (`noise_ack`, `noise_acked_elsewhere`, `noise_ack_result`, `noise_claim_ended`), for at most 180 s.
- **Connection alarm** (`escalation.rs`): levels 1 to 3 use every channel whatever the pause.

Three facts were checked in the code before the values were confirmed:

1. The hold time of the noise gate delays the first loud report, and the first report adds no loud time (`noise/gate.rs`, `loud_accumulator.rs`: a gap above 13 s counts nothing). So "60 s loud" starts at the first report, not at the first cry.
2. A pause starts with a fresh `LoudAccumulator`: loud time before the tap does not count toward the breakthrough.
3. Inside a running event a short sound gives the re-report (one short vibration, at most every 30 s), nothing more.

Protocol facts: an unknown message type parses to nothing and is ignored; there is no capability list between parent and baby.

## Goals / Non-Goals

**Goals:**

- A parent can say in one sentence how each state silences the device and how it ends.
- Every timer of these states lives in the core, once, for Android and web.
- Every state ends toward alerting when a message, a device or a parent fails.

**Non-Goals:**

- Alert styles and settings clean-up (stage 3), one surface for alert and monitor, same-room detection, the baby's noise gate, a "how careful" setting, new lock-screen actions, any change to the alert-output payload (it gets no field for the child states).

## Decisions

### D1: Quiet is the pause with two endings

The pause machinery stays and loses parts. `start` gives 10 min; "+10 min" sets the end to `min(end + 10 min, now + 30 min)`; a tap on the chip ends it. Endings: the shown time (then the gentle window opens, D2), the breakthrough (full alert at once, no gentle window), the user's tap (neither vibration nor gentle window). Removed: the quiet ending, the link-loss ending, the Undo window, the duration choices. At the time ending the core emits no vibration effect (PR #377 added one; it goes).

- Pros: mostly deletions in tested code; the breakthrough and its accumulator stay untouched.
- Cons: a pause that today ends after 2 min of quiet now runs to its time; the gentle window that followed that ending now follows the time ending.
- Recommendation: this one.

Naming: copy, `ui-contract` models, web models, test tags and glossary say **Quiet**. Core identifiers keep `pause` (inputs, events, modules), with one doc comment on the module. Renaming the binding surface would touch both API snapshots, every vector and trace for no behaviour; it can follow as a refactor.

### D2: One gentle window, fixed

`SOFT_WINDOW_MS` (10 min) is the only length; `SOFT_WINDOW_CHOICES_MS`, the `SetSoftAlert` input and the setting screens go. The window opens when Quiet ended at its time and when a child state (D5) ended for any reason except the loud-child rule, on every device the state had silenced. It never opens after a breakthrough, after the user ended Quiet, or after "Alerts on". A stored length is ignored and its key deleted on the next write.

### D3: Listen is one core timer

The core owns Listen: `LISTEN_MS` 60 000, "+1 min" adds 60 000 to the end without a cap, Stop ends it, the end is silent. The platform timer `LISTEN_MAX_MS` goes. Listen no longer sets the acknowledged flag. A full alarm that arrives during Listen starts the alert screen and the vibration at once and skips the 2 s tone step (the room audio already plays); when Listen ends while the event runs, the alert sequence goes on from the step its clock reached. A re-report during Listen stays silent as today.

The talk release starts this same Listen (`start_after_listen` calls the Listen start); the after-talk state, its tile and its end vibration go. A refused talk starts nothing. If a Listen already runs at the release, its end becomes the later of its current end and the release plus 60 s (no confirmed example yet; open question for the owner, no scenario until confirmed).

- Pros: one listening state, one line, one Stop; removes a platform timer that carried a safety-relevant rule.
- Cons: a parent who listened all evening must tap every minute (owner decision: Listen is a check, the alert carries the audio).
- Recommendation: this one.

### D4: Quiet stays private

No message leaves the device for Quiet. Two parents on Quiet are covered by the breakthrough on each device.

### D5: The child states are one hub lease, driven by the holder

One state with two modes, `visit` ("With the child") and `stay` ("Staying with the child"), replaces the per-event claim.

**Who decides what.** The holder's parent core owns every timer: the question (15 min after a start from an alert, 30 min without one, then every 15 min; `stay`: once after 8 h), the 2 min answer time with the second vibration after 1 min, and the loud-child rule (D6). The baby hub owns the lease and the relay. The other parent's core owns only its own silence.

**Messages** (data channel, trusted and pinned link only, strictly parsed, size-bounded):

| Message              | Direction     | Fields                                                           |
| -------------------- | ------------- | ---------------------------------------------------------------- |
| `child_state`        | holder → baby | `id`, `mode` (`visit`, `stay`, `end`), `lease_ms`, `reason`      |
| `child_state_result` | baby → holder | `id`, `delivered`, `nobody_else`                                 |
| `child_state_other`  | baby → other  | `id`, `mode`, `lease_ms`, `reason`, `name` omitted (see privacy) |
| `child_state_seen`   | other → baby  | `id`                                                             |

`id` is a counter the holder raises per state; `lease_ms` is the time to the next question plus the 2 min answer time; `reason` on an end is one of `ended`, `unanswered`, `unconfirmed`, `stopped`, `lost` (the last one set by the hub only). The holder sends `child_state` again at every extension, with the new lease.

**Hub rules** (`hub/claim.rs` becomes `hub/child_state.rs`):

- At most one state. A `child_state` from another parent while one is held replaces it (the newer parent is the one walking in); the former holder gets `child_state_other`.
- The hub relays to every other connected parent link and replays the state to a parent that joins or rejoins later, with the remaining lease.
- `delivered` is true when at least one other parent answered `child_state_seen` within 5 s (`CLAIM_RESULT_TIMEOUT_MS`); `nobody_else` when no other parent link is connected. An old parent device never answers, so the holder reads "not reached, it keeps alerting", which is true.
- The state ends in the hub when the holder sends `end`, when the lease ran out without a new `child_state` (the holder's core froze), or when the holder's link has been disconnected for more than 60 s (`CHILD_STATE_LOST_MS`, counted from the moment the hub's link to the holder is no longer connected, the signal that lapses a claim today). The hub then sends the end with its reason to the others.

**The other parent's core** on `child_state_other`: no effect for a full alarm or a re-report (no screen, no vibration, no tone, no audio), the status model carries the noise; the breakthrough accumulator of a running Quiet is frozen and starts fresh when the state ends; the connection alarm is untouched. It ends its silence on the end message (line only for `ended`; vibration and line for `lost`; full alert for `unconfirmed`; gentle window per D2), at its own copy of the lease plus 10 s if no message came, and on "Alerts on" (`stay` only), which is local: the core remembers the `id` and ignores a replay of it.

**The holder's core:** starting a child state ends the holder's own Quiet. Noise gives no effect except the loud-child rule. While holding, connection levels 2 and 3 give vibration and the screen, no tone (D7). Stopping the monitoring sends `end` with `stopped` before the link closes.

**Persistence:** Android stores mode, `id` and the next question time like the pause end and restores them after a process restart; the core then sends `child_state` again. The web parent keeps it in memory only.

**Mixed versions:** an old baby ignores `child_state`; no result arrives, the holder shows "not reached" after 5 s and stays silent itself. A new baby ignores the old `noise_ack`; the old parent's claim counts as not delivered. Both fail toward alerting. Alpha has no compatibility promise; the release notes say that both parent devices and the baby device need the update for the child states.

- Pros: one state instead of a per-event claim that the parent had to repeat; the timers sit on the device that asks; the hub needs a lease and a relay, no question logic; every failure ends in alerting.
- Cons: four new message types; the other parent's silence depends on the holder's device staying alive and connected, which the 60 s rule and the lease bound; a process restart of the holder after more than 60 s tells the other parent "watching again" and silences it again at the restore.
- Recommendation: this one.

**Privacy (AGENTS.md §7):** the messages carry no device name; the other device shows the name it stored for that parent place locally, or "The other parent" if it has none. The signaling server sees nothing new: the messages travel on the DTLS data channel.

### D6: The loud-child rule runs on the staying device

In mode `stay` the holder's core watches its own link's noise event: at 2 min it vibrates and asks, again every 30 s; a tap covers 15 min from the tap; 3 min without a loud report end the cover; at 5 min without a tap it sends `end` with `unconfirmed`, alerts itself and the hub tells the others, whose cores start the full alert if their own noise event runs. The times count the event of the holder's link (its own gate), because that is the event its screen shows.

- Cons: with different sensitivity per parent the other device may have no running event at that moment; it then alerts at its next full alarm. Accepted: each parent chose its gate.

### D7: The connection alarm on the device with the child

While a device holds a child state, levels 2 and 3 use vibration and the full-screen display and no tone; level 1 is unchanged. This is the one exception to "the connection alarm is never silent"; it applies to the holder only and ends with the state. Reason: a tone in the child's room wakes the child, and the parent is next to the baby device.

### D8: The hold gesture is UI, the rule is not

"I'm staying with the child" needs a 1 s hold with a filling ring (`holdToTalk` generalised with a duration parameter, Android and web); a short tap shows the hint. The core takes a plain input; the protection is a UI concern like the talk hold.

### D9: Surfaces that already exist

The notification actions and the Quick Settings tile keep their places and get the new functions: "Pause" becomes Quiet (10 min, no Undo), "Claim" becomes "I'm going to the child" (offered also without a second parent and without an alert on the monitor; the notification action stays tied to a running alert). No new lock-screen surface (backlog `IDEA`).

## Risks / Trade-offs

- Crying of 15 s with pauses of 40 s, or one scream of 50 s, does not break through Quiet → accepted by the owner; backlog `IDEA` to re-check the value after device nights; one constant.
- A parent leaves the child's room and forgets "No longer with the child" → `visit`: the question after at most 30 min; `stay`: the loud-child rule (5 min) and the 8 h question. Crying under 2 min wakes nobody (accepted).
- The holder's device dies → the other device alerts after 60 s plus the detection time of the link.
- A hostile second parent device could hold `stay` and silence the other → it is a paired, pinned device of the household; "Alerts on" and the status line are the answer; the connection alarm is never silenced remotely.
- The connection alarm without a tone on the holder → the parent may sleep through a lost connection while in the child's room; accepted, the parent is with the child.
- Golden traces, vectors and many simulation scenarios change → bless per slice and review the diff by hand.

## Migration Plan

- A stored pause end (`snooze_until_wall_*`) is restored as Quiet with the same end. `pauseNoiseSeen` and the stored soft-window length are ignored and removed; a stored open gentle window is kept.
- The alert-style and soft-alert settings lose the length row; no user action.
- Removed copy keys leave all 20 locales in the same commit as their last use; new critical keys are added to every locale in the slice that uses them.
- Rollback: revert the PRs; no stored format changes that an older build cannot read.

## Discarded alternatives

- **Listen as Quiet with audio (10 min):** rejected by the owner; Listen checks that the room is quiet, it must not silence anything.
- **Quiet informs the other parent / a 3 min notice ("Anna reacted"):** two parents could each think the other one goes; the explicit button "I'm going to the child" says it instead.
- **Refusing a second Quiet while the other parent is on Quiet:** needs a message for a private state and a refusal a tired parent must understand; the breakthrough covers it.
- **A limit of three "+10 min" taps:** rejected by the owner; the cap is on the remaining time.
- **A separate "60 s after the talk" rule:** merged into Listen.
- **A "how careful" setting for the second parent's net:** not now; backlog `IDEA`.
- **"End monitoring" as the way to stay with the child:** the other device would lose its net for a dead battery; `stay` keeps the device connected.
- **A third button next to Quiet for staying:** too easy to hit at night; it sits on the state card, at the question and under More, behind a hold.
- **Loud-child rule variants:** a tap every 5 min (too many taps while comforting); growing intervals (hard to predict); one tap covers the whole episode or the rest of the night (a forgotten state silences the partner for hours); any touch counts as confirmation (pocket touches); only a silent line on the other device (nobody reads it asleep); an upper limit that alerts the partner despite confirmations (wakes the partner although a parent is there).
- **Breakthrough at 40 or 45 s within 120 s, or 60 s within 240 s:** two of four reviews wanted it; no change without device nights.
- **Gentle trigger 20 s within 120 s or 30 s within 120 s:** same reason.
- **Keeping the gentle-window length setting:** one more number nobody could explain.
- **The hub runs the question timers:** the hub would need a way to ask a device and wait; the holder has the screen.
- **Keeping the per-event claim next to the child state:** two ways to say the same thing.
- **A capability list between the devices for mixed versions:** more protocol than the alpha needs; the result timeout fails toward alerting.

## Open Questions

None for the owner. For the reviewers: the restore after a holder restart (D5, Cons).
