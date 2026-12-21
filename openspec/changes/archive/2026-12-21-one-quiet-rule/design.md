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

The pause machinery stays and loses parts. `start` gives 10 min; "+10 min" sets the end to `min(end + 10 min, now + 30 min)`; a tap on the chip ends it. Endings: the shown time (then the gentle start opens, D2), the breakthrough (full alert at once, no gentle window), the user's tap (neither vibration nor gentle window). Removed: the quiet ending, the link-loss ending, the Undo window, the duration choices. At the time ending the core emits no vibration effect (PR #377 added one; it goes). The breakthrough becomes a full alert; today `end_pause` sets a soft alert for it. This is a named behaviour reversal (review TA-9).

- Pros: mostly deletions in tested code; the breakthrough and its accumulator stay untouched.
- Cons: a pause that today ends after 2 min of quiet now runs to its time; the gentle window that followed that ending now follows the time ending.
- Recommendation: this one.

Naming: copy, `ui-contract` models, web models, test tags and glossary say **Quiet**. Core identifiers keep `pause` (inputs, events, modules), with one doc comment on the module. Renaming the binding surface would touch both API snapshots, every vector and trace for no behaviour; it can follow as a refactor.

### D2: One gentle window, fixed

`SOFT_WINDOW_MS` (10 min) is the only length; `SOFT_WINDOW_CHOICES_MS`, the `SetSoftAlert` input and the setting screens go. The window opens only when Quiet ended at its time (owner, 2026-12-20). It never opens after a child state, whatever its end reason (`ended`, `unanswered`, `lost`, `stopped`, `unconfirmed`, "not reached"), and never after a breakthrough, after the user ended Quiet, or after "Alerts on". When a child state ends, a running noise event alerts at once and normally. In the window an alert starts with screen and vibration at once; room audio at 30 % follows after 20 s loud within 60 s; the 2 s tone step is skipped. A stored length is ignored and its key deleted on the next write.

**A running noise event at an end.** When Quiet ends at its time, or a child state ends, and a noise event of this link is running, the alert for it starts at once: gentle after Quiet, normal after a child state. This carries over today's `restart_paused_noise_event`. It replaces "line only" for that case (review C2, I7).

### D3: Listen is one core timer

The core owns Listen: `LISTEN_MS` 60 000, "+1 min" adds 60 000 to the end without a cap, Stop ends it. At the end the core timer sends listen-off to the baby and the end is silent. A resume after a reconnect uses the remaining time. The platform timer `LISTEN_MAX_MS` goes, and `LISTEN_RESUME_MS` is unified with `LISTEN_MS`.

Listen sets no acknowledge (`on_set_listen` no longer sets `acked`) and does not stop the chain, but it counts as a reaction for the missed-alert notification and for the alert output's `reacted` flag. **New core behaviour:** a full alarm that arrives during Listen starts the alert screen and vibration at once and skips the 2 s tone step, because the room audio already plays. The alert sequence has no such skip today. When Listen ends while the event runs, the sequence goes on from the step its clock reached. A re-report during Listen stays silent as today. Listen is allowed in a child state and plays audio without an alert.

The talk release starts this same Listen. The after-talk state, its tile and its end vibration go. A refused talk starts nothing. If a Listen already runs at the release, it ends at the later of its current end and the release plus 60 s (owner, 2026-12-20): a release never shortens a Listen. The talk-back scenario "Parent was listening" says the audio plays again in the Listen that follows the release.

- Pros: one listening state, one line, one Stop; removes a platform timer that carried a safety-relevant rule.
- Cons: a parent who listened all evening must tap every minute (owner decision: Listen is a check, the alert carries the audio).
- Recommendation: this one.

### D4: Quiet stays private

No message leaves the device for Quiet. Two parents on Quiet are covered by the breakthrough on each device.

### D5: The child states are one hub lease, driven by the holder

One state with two modes, `visit` ("With the child") and `stay` ("Staying with the child"), replaces the per-event claim.

**Who decides what.** The holder's parent core owns the questions (15 min after a start from an alert, 30 min without one, then every 15 min; `stay`: once after 8 h), the 2 min answer time with the second vibration after 1 min, and it sends a refresh every 20 s. The baby hub owns the lease, the relay, the ceilings and the loud-child rule (D6). The other parent's core owns its own silence.

**Lease (review C1, TA-4).**

- The holder sends a refresh every 20 s (`CHILD_STATE_REFRESH_MS`).
- The hub ends the state when the holder's link has been down 60 s (`CHILD_STATE_LOST_MS`, reason `lost`), or when 90 s pass without a refresh while the link is up (`CHILD_STATE_STALE_MS`, same reason).
- The hub also ends a `visit` when 32 min have passed since the last confirmation, and a `stay` after 8 h 2 min, whatever refreshes say (`CHILD_STATE_VISIT_CEILING_MS`, `CHILD_STATE_STAY_CEILING_MS`). The holder's own question times are shorter, so the ceilings only bite when the holder's core cannot be trusted.
- On every parent link open the hub sends the current state or an explicit "none". After a hub or baby restart there is no state, and the holder sends it again on link-up.
- A holder that stops monitoring or forgets the pairing ends the state at once.
- The state is keyed by the hub's `LinkId`. Worst case until the other device alerts after a dead holder: link-death detection time plus 60 s, and 90 s after the last refresh in the stale case. The sim scenario states the real figure.

**Messages** (data channel, pinned link only). Four types stay; the loud-child question is a field on an existing message.

| Message              | Direction     | Fields                                                                              |
| -------------------- | ------------- | ----------------------------------------------------------------------------------- |
| `child_state`        | holder -> hub | `id`, `mode` (`visit`, `stay`, `refresh`, `end`), `lease_ms`, `reason`              |
| `child_state_result` | hub -> holder | `id`, `delivered`, `nobody_else`, `held`, `ask` (loud-child question), `other_name` |
| `child_state_other`  | hub -> other  | `id`, `mode` (state, refresh, `none`, end), `lease_ms`, `reason`, `name`            |
| `child_state_seen`   | other -> hub  | `id`                                                                                |

`reason` on an end is one of `ended`, `unanswered`, `unconfirmed`, `stopped`, `lost`. Only the hub sets `lost` and `unconfirmed`; a parent that sends one is rejected. The holder sends `child_state` again at every extension.

**Message hygiene (I5, SEC-3, SEC-4, SEC-5, SEC-7).**

- Each message is at most 512 bytes (raised from 256: `clean_device_name` allows 64 characters, up to 256 bytes in UTF-8, and the message needs room for its other fields), at most 1 per second per link (excess dropped and counted), strictly parsed. A parent's `child_state` has no name field; a name field is rejected.
- `child_state` is accepted only from a parent link with a proven, pinned pairing to the hub. `child_state_seen` comes from a pinned parent (the other one, answering a relayed state); `child_state_result` and `child_state_other` come only from the hub, and a parent that sends them, a hub-only reason or a `name` is rejected or ignored.
- `id` is scoped per link and hub run. The hub ignores an old `noise_ack`.
- `hub/log.rs` and the log canary (`crates/guardedsleep-sim/src/canary.rs`) cover the new messages; no `id`, lease, mode or name appears in a log.

**Hub rules** (`hub/claim.rs` becomes `hub/child_state.rs`):

- At most one state. The first holder wins. A `child_state` from another parent while one is held is refused with the result `held`. The refused device shows the other parent's state (review TA-3).
- The hub only relays and keeps the lease. It relays every refresh and replays the state or "none" to a parent that joins or rejoins.
- `delivered` is true when the other parent answered `child_state_seen` within 5 s (`CHILD_STATE_SEEN_TIMEOUT_MS`); `nobody_else` is computed by the hub from the open parent links. If `child_state_seen` is missing after 5 s, the hub sends an end to that link and tells the holder "not reached" (review C3): the other device alerts, so the line is true. With an old baby (no result at all) the holder core produces "not reached" itself on a 5 s timeout and stays silent only when it holds `delivered` or `nobody_else` (review M8, SEC-10).

**The other parent's core** (review TA-1, TA-5, SEC-1). The suppression lives here, not in the hub; `mute_under_claim` goes. The hub's relay becomes the core input `PeerChildState { mode, id, lease }`, with an explicit `None` and an `End { reason }`. The core raises the UI event `OtherChildState` with the same fields. While it holds a relayed state it starts no noise alert for any event (no screen, vibration, tone or audio), including re-reports and full alarms, and the status model carries the noise. It drops its silence 90 s after the last relayed refresh while its link is up, at once on `None` or an end, and on "Alerts on" (local; the core remembers the `id`). The connection alarm is untouched. Starting a child state on a device ends its own Quiet. A Quiet that ran before the other parent's state keeps its end time; its breakthrough counter is frozen while silenced and starts fresh at the end.

**The holder's core.** Noise gives no effect. While holding, connection levels 2 and 3 give vibration and the screen, no tone (D7). Stopping the monitoring sends `end` with `stopped` before the link closes. The device in the state does not offer "Alerts on".

**The silenced device** offers neither "I'm going to the child" nor staying; it shows the other parent's state and "Alerts on" for a visit and for a stay (owner, 2026-12-20: both are confirmed in the map).

**Identity (I2, TA-2, SEC-2; owner, 2026-12-20).** Names are shown. The baby hub already stores each parent's parent-supplied device name from the proven hello (`parent_name` in `link/manage.rs`, used by `parent-manager`). When the hub relays a state to the other parent it adds the holder's stored name, cleaned by `clean_device_name` (at most `MAX_DEVICE_NAME_CHARS`, 64). It also adds the other parent's stored name to the `child_state_result` (`other_name`), so the holder's lines "Ben's device stays quiet.", "Ben's device not reached" and "Ben's device alerts again" are true with a name (an addition to the owner's mechanism, needed because those strings are in the map). A name comes only from the hub's store, never from the wire of the holder: a parent never sends a name in `child_state`, and a name field there is rejected by the strict parser. The device keeps a name in memory for the state only and never logs it. An empty name falls back to "The other parent" (and "The other parent's phone"); the map's strings with names are the main copy. A lock-screen notification about the state uses private visibility and shows no name, as `parent-manager` does for its notice.

**No persistence of child states (I4).** An app restart on either device restores no child state; the hub is the only source. The holder's core sends the state again only when the user still holds it in the running process. After a process restart the holder shows no state and the user taps again. A web parent keeps nothing.

**Mixed versions:** an old baby ignores `child_state`; no result arrives, and the holder shows "not reached" and keeps alerting. A new baby ignores the old `noise_ack`. Both fail toward alerting. Alpha has no compatibility promise; the release notes say that both parent devices and the baby device need the update.

**Alert outputs (SEC-6).** An output is a copy of an alert on this device. A silenced device sends none for a noise it does not alert on. Payload and retained state are unchanged. `alert-outputs` keeps `pause_started` and "Alert ended by Pause": core identifiers keep `pause`, so no delta is needed.

- Pros: one state instead of a per-event claim; the lease and every ceiling sit in the hub; every failure ends in alerting.
- Cons: four message types; the other parent's silence depends on the holder's refreshes and the hub's ceilings; a modified paired client that keeps confirming stays silent for the stay (see Risks).
- Recommendation: this one.

**Privacy (AGENTS.md section 7):** the signaling server sees nothing new; the messages, and with them the name, travel only on the pinned DTLS data channel, never over signaling.

### D6: The loud-child rule runs in the hub, on the silenced parent's link

With a second parent connected and mode `stay`, the hub counts the noise event on the silenced parent's link, by that parent's own sensitivity (review SEC-1, I6). At 2 min it asks the holder (`child_state_result.ask`, the field on an existing message); the holder vibrates and asks, and again every 30 s. A tap covers 15 min from the tap; 3 min without a loud report end the cover; at 5 min without a tap the hub ends the state with `unconfirmed`. The silenced parent's core then starts the full alert (a running event alerts at once, D2), and the holder's device alerts too. With one parent device there is no loud-child rule: the single-device example only adds the hint "No other device is connected. Nobody else is alerted.".

New core surface: the status field `ask_loud_child` on the holder and the effect `AskLoudChild`. A web holder cannot vibrate; there the question is screen-only, and the 5 min end still holds (review M6).

### D7: The connection alarm on the device with the child

While a device holds a child state, levels 2 and 3 use vibration and the full-screen display and no tone; level 1 is unchanged. The holder's core ends its own state when its link to the baby has been down 60 s (review I1). From then the connection alarm is the normal one with tone. New core surface: the status field `alert_mode` with the value `screen_vibration` ("vibration and screen, no tone"), also used by the gentle start. This is the one exception to "the connection alarm is never silent". On the other parent device the connection alarm is never silenced.

### D8: The hold gesture is UI, the rule is not

"I'm staying with the child" needs a 1 s hold with a filling ring (`holdToTalk` generalised with a duration parameter, Android and web); a short tap shows the hint. With a screen reader, switch access or the keyboard, a first activation arms the control and a second activation within 5 s confirms (review PO). The core takes a plain input; the protection is a UI concern like the talk hold.

### D8a: The web parent follows, does not start

A web parent shows the other parent's state and is silenced by it, and offers "Alerts on". It does not offer going to or staying with the child in this change: the web has no vibration, and timers in a background tab are throttled. Backlog `IDEA`: child state from a web parent.

### D8b: Which line wins

The status line shows the first that applies: connection alarm, alert, child-state question, own child state, the other parent's state, Quiet, gentle start, Listen. Starting a child state ends this device's Quiet. An own Quiet under the other parent's state shows the other parent's state. Listen plays audio and shows its line only when nothing above applies.

### D9: Surfaces that already exist

The notification actions and the Quick Settings tile keep their places and get the new functions: "Pause" becomes Quiet (10 min, no Undo), "Claim" becomes "I'm going to the child" (offered also without a second parent and without an alert on the monitor; the notification action stays tied to a running alert). No new lock-screen surface (backlog `IDEA`).

## Risks / Trade-offs

- Crying of 15 s with pauses of 40 s, or one scream of 50 s, does not break through Quiet → accepted by the owner; backlog `IDEA` to re-check the value after device nights; one constant.
- A parent leaves the child's room and forgets "No longer with the child" → `visit`: the question after at most 30 min and the 32 min ceiling in the hub; `stay`: the loud-child rule (5 min) and the 8 h 2 min ceiling. Crying under 2 min wakes nobody (accepted).
- The holder's device dies → the other device alerts after 60 s plus the detection time of the link.
- A modified paired client that keeps confirming stays silent for the stay and silences the other parent for as long as it confirms. Accepted risk: it is a paired, pinned device of the household; "Alerts on" and the status line are the answer; the connection alarm is never silenced remotely. A task notes it in `docs/concept/threat-model.md`.
- The name is a device name that a parent typed. It reaches the other family device over the pinned data channel only, never over signaling or in a log, and not on a lock screen. It could be rude or long: it is cleaned and cut to 64 characters, and shown as text only.
- A web parent that is silenced cannot vibrate for the question of another parent; the web parent follows only. A web holder does not exist in this change (D8a).
- The connection alarm without a tone on the holder → the parent may sleep through a lost connection while in the child's room; accepted, the parent is with the child.
- Golden traces, vectors and many simulation scenarios change → bless per slice and review the diff by hand.

## Migration Plan

- A stored pause end (`snooze_until_wall_*`) is restored as Quiet with the same end. `pauseNoiseSeen` and the stored soft-window length are ignored and removed; a stored open gentle window is kept. No child state is stored (D5).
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
- **A newer child state replaces the held one:** two parents tapping within a second would swap the lease back and forth. Replaced by "first holder wins", result `held` (review TA-3).
- **The other device keeps its own copy of the lease plus 10 s:** no refresh, so a silent hub could not be told from a live holder. Replaced by the 20 s refresh and the 90 s rule (review C1, TA-4, TA-5).
- **`mute_under_claim` in the hub:** suppression per event by the hub; replaced by the other core's silence for every event while it holds a state (review TA-1).
- **The holder's core runs the loud-child rule:** a modified client could skip it (review SEC-1); it runs in the hub.
- **No name anywhere ("The other parent" only):** chosen on 2026-12-20 after the review and dropped by the owner the same day: the devices belong to one family, and the baby hub already holds the name from the proven hello, so the hub adds it and no holder sends one. The fallback wording stays for an empty name.
- **A name sent by the holder on the wire:** the holder could send any text; the name now comes from the hub's proven store (review I2, TA-2, SEC-2).
- **Persistence of a child state on Android:** a restored state may be wrong after a reboot (review I4, SEC-9); the hub is the only source.
- **Gentle start after a child state (`ended` and `unanswered`, then none):** the first answer to review I3 gave it only after `ended` and `unanswered`; the owner dropped it on 2026-12-20 for every child-state ending. The gentle start follows Quiet at its time only.
- **A capability list between the devices for mixed versions:** more protocol than the alpha needs; the result timeout fails toward alerting.

## Blast radius

- `crates/guardedsleep-core`: `link/noise_event.rs`, `link/state.rs`, `link/constants.rs`, `link/soft_window.rs`, `link/talk_flow.rs`, `link/escalation.rs`, the claim module (goes), new child-state module, `protocol` (four new messages, four claim messages gone), vectors and golden traces.
- `crates/guardedsleep-relay`/hub: `hub/claim.rs` becomes `hub/child_state.rs`, `hub/grace.rs`, `hub/log.rs`.
- `crates/guardedsleep-sim`: scenarios, `canary.rs`.
- `crates/guardedsleep-ffi`, `crates/guardedsleep-wasm`, `packages/core-wasm`: `api.txt` and `core.d.ts` snapshots.
- `apps/android`: `ui-contract` (`UiContract.kt`), `platform` (controller, Listen timer, notification actions, tile), `app` (monitor UI, settings).
- `apps/web`: stores, controller, monitor UI, settings.
- `locales/*.json` (20 locales), `openspec/glossary/parent-alerts.md` and `AcceptanceParentAlerts.kt`, `apps/e2e`.
- Docs: `docs/concept/threat-model.md`, `docs/backlog.md`, concept docs that name the pause.

## Open Questions

None open. Settled by the owner on 2026-12-21 (copy round and review of the open points):

- A confirmed 8 h question repeats after 8 h.
- No gentle start after any child-state end.
- The holder ends its own state locally as `unconfirmed` 3 min after the first loud-child ask, because the hub does not tell the holder.
- A gate without a sample for 3 s counts as quiet for the loud-child rule only.
- `alert_mode` and `ask_loud_child` are optional on the wire.
- Copy: every line says "device", never "phone"; the other-parent lines, the end lines and the empty-name fallback "The other parent" are confirmed (strings marked in `example-map.md`).
- Locale time formats follow the device's clock format in every locale.

## Review answers (2026-12-20)

| Id               | Finding                                             | Answer                                                                                                                                                                                                                   |
| ---------------- | --------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| C1 (critical)    | Silence of the other parent has no short bound      | Accepted. D5 lease: 20 s refresh, 60 s link down, 90 s stale, hub ceilings 32 min and 8 h 2 min. Spec: link-supervision                                                                                                  |
| C2 (critical)    | Running noise stays silent at an end                | Accepted. D2 and parent-alerts "A running noise event alerts when a silence ends"                                                                                                                                        |
| C3 (critical)    | "Not reached" can be false                          | Accepted. Hub sends an end after 5 s without `child_state_seen` (D5, link-supervision "The hub reports delivery")                                                                                                        |
| I1               | Holder's own core has no bound                      | Accepted. D7 and parent-alerts "Connection alarm while with the child"                                                                                                                                                   |
| I2               | Name cannot be built from the wire                  | Answered 2026-12-20: the name comes from the hub's proven store, not from the wire of the holder (D5); fallback "The other parent"                                                                                       |
| I3               | Gentle start after `lost` and `stopped`             | Accepted, then tightened by the owner on 2026-12-20. D2: the gentle start follows Quiet at its time only                                                                                                                 |
| I4               | Persistence and clock change                        | Accepted. Child states not persisted (D5); Quiet restart, cap and overflow scenarios carried over                                                                                                                        |
| I5               | Lease cap, authorisation, rate limit                | Accepted. D5 message hygiene, link-supervision "Child state messages"                                                                                                                                                    |
| I6               | Loud-child rule counts the holder's gate only       | Accepted. D6: hub counts the silenced parent's link                                                                                                                                                                      |
| I7               | "Line only" hides a missed alert                    | Accepted. D2 running-event clause; missed-alert requirement counts Quiet, Listen, talk and child state as reaction                                                                                                       |
| I8               | Listen dependencies                                 | Accepted. D3: reaction yes, acknowledge no, core timer sends listen-off, resume uses remaining time                                                                                                                      |
| TA-1             | Suppression moves from hub to core without contract | Accepted. D5 "The other parent's core"; `mute_under_claim` goes                                                                                                                                                          |
| TA-2             | Names not available in code                         | Answered 2026-12-20: the hub already stores `parent_name` and adds it to the relay (D5 identity)                                                                                                                         |
| TA-3             | Hijack and race of a replacing state                | Accepted. First holder wins, `held`                                                                                                                                                                                      |
| TA-4             | Worst case and restart edge of the lost rule        | Accepted. D5 lease, hub restart scenario                                                                                                                                                                                 |
| TA-5             | Other core needs a deadline                         | Accepted. 90 s after the last relayed refresh                                                                                                                                                                            |
| TA-6             | Listen open point and acknowledge                   | Accepted. D3; the "later of" sentence confirmed by the owner on 2026-12-20                                                                                                                                               |
| TA-7             | New core surface for D6 and D7                      | Accepted. D6 and D7 name the status fields and the effect                                                                                                                                                                |
| TA-8             | No blast radius                                     | Accepted. Section "Blast radius"                                                                                                                                                                                         |
| TA-9             | Breakthrough becomes a full alert                   | Accepted. D1, proposal "What Changes"                                                                                                                                                                                    |
| SEC-1 (critical) | No holder-independent ceiling                       | Accepted. Hub ceilings and loud-child rule in the hub; modified client in Risks and threat-model task                                                                                                                    |
| SEC-2            | Names on lock screen                                | Answered 2026-12-20: name only from the hub, in memory, never logged, private lock-screen visibility, pinned link only                                                                                                   |
| SEC-3            | No rate or size bound                               | Accepted. 512 bytes (256 before the name came back), 1 per second                                                                                                                                                        |
| SEC-4            | Direction and `reason` rules                        | Accepted. D5 and the scenario "A parent sends a hub-only reason"                                                                                                                                                         |
| SEC-5            | `id` scope                                          | Accepted. Per link and hub run                                                                                                                                                                                           |
| SEC-6            | Alert outputs                                       | Accepted. One sentence in D5, no delta                                                                                                                                                                                   |
| SEC-7            | Log canary                                          | Accepted. D5 and a task                                                                                                                                                                                                  |
| PO-1 (critical)  | No priority for the new states                      | Accepted. D8b and the banner requirement                                                                                                                                                                                 |
| PO-2 (critical)  | Hold has no alternative                             | Accepted. Arm and confirm within 5 s (D8, parent-alerts); needs owner confirmation                                                                                                                                       |
| PO-3             | Undefined pair combinations                         | Accepted in part. Own Quiet under the other state shows the state; Quiet is ended by an own state; first holder wins                                                                                                     |
| PO-4             | One visible way out of each state                   | Accepted. "Alerts on" on the silenced device for visit and stay                                                                                                                                                          |
| PO-5             | Consequence under button, end announcements         | Settled, owner 2026-12-21 (copy round 2): end lines for the silenced device ("{name} is no longer with the child. Alerts on again.", "did not confirm", "device is not connected. Alerts on again."), "Alerts on" button |
| PO-6             | Vibration-only signals, colour                      | Accepted in part. Safety colours rule (AGENTS 5.3) applies to the new states; no new copy                                                                                                                                |
| PO-7             | Web vibrate, background timers, lock screen         | Accepted. D8a: web follows only; lock-screen actions stay out of scope                                                                                                                                                   |
| PO-8             | Copy length, term mixing, internal terms            | Settled, owner 2026-12-21: "device" never "phone", no "Watching" wording; Listen subtitle "Listen in for 1 min"                                                                                                          |
| PO-9             | Scope: the staying family is large                  | Rejected for this change: owner confirmed every example on 2026-12-19; it stays                                                                                                                                          |

## Implementation notes

- Slice 1 (2026-12-20): the Quiet start carries no length any more (`StartPause` uses `PAUSE_DEFAULT_MS`), so no request can be over-long. The scenario "An over-long Quiet request is capped" was dropped from the delta spec; the cap stays covered by "A restored Quiet end far in the future is capped", "An extreme value does not overflow Quiet" and "Extending Quiet is capped at 30 minutes remaining".
- Slice 3 (2026-12-20), child state in the core:
  - The hub relays the holder's `id`; `child_state_seen` echoes it, and a `seen` with another id is ignored. `child_state_other.mode` is `visit`, `stay`, `refresh`, `none` or `end`; `none` is the explicit "no state" on a link open.
  - `lease_ms` is informative for the other parent's core: the hub clamps it to 90 000 ms when relaying, rejects 0 for a start or refresh and never uses it for its own rules. An end or a none may leave it out.
  - The ceilings (32 min, 8 h 2 min) end with `unconfirmed`. A confirmation is a repeated `visit` or `stay` from the holder, with the same or a new id; from the holder it is never `held`, and a mode change restarts the ceiling. The end sent to a link that did not answer `seen` within 5 s carries `lost`; the holder gets `delivered: false, nobody_else: false`.
  - The 512-byte limit lives in the parser (an oversize frame is counted, not parsed). The 1-per-second limit lives in the baby-side link intake, per link (`child_state_seen` is not limited). Drops go to the hub counter `child_state_dropped`, never to a log with ids.
  - The parent core holds the own state (`StartChildState`, `EndChildState`; refresh every 20 s, resend after a link-up) and the other parent's state (`OtherChildState`, ended as `lost` after 90 s without a word from the hub). The questions (15 and 30 minutes, 8 h) and the loud-child rule belong to slices 4 and 5.
  - **The time of the next question (owner, 2026-12-21).** The other parent's line reads "Anna is with the child until 03:17", so a visit carries the time. `child_state` (mode `visit` and its `refresh`) gets the optional `ask_in_ms`: the holder core's time to its next question (`due - now`, at most 30 min). A stay, an end and a none carry none; the strict parser rejects the field there, above 1 800 000 and for anything but an unsigned integer. The hub relays it unchanged in `child_state_other` (a replay to a joining link sends none). The other parent's core raises `OtherChildState { until_in_ms }` (the time left when the message arrived, so the core stays clockless and the platform adds its wall clock), and raises it again only when the question moved by more than 5 s (a repeat or a 15 min question after an alert), not on each refresh. An absent field means no time is shown; no vector changes.
