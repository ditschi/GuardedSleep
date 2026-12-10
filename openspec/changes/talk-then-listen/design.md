# Design

## Context

See proposal.md (Why) and `example-map.md` for the confirmed rules. The relevant core today:

- `talk/arbiter.rs` decides a talk request on the baby: `cooldown(hold)` (at least `TALK_COOLDOWN_MIN_MS` = 10 s, or the hold plus 1 s) after each noise pause, then the budget (`TALK_BUDGET_MS` = 90 s in `TALK_BUDGET_WINDOW_MS` = 10 min, shared by all parent links). A denial carries `TalkDenyReason::Cooldown { retry_in_ms }` or the budget reason.
- `link/talk_flow.rs::start_after_listen` (parent): after a talk, a parent that was not listening gets `listen_intent = true` for `TALK_AFTER_LISTEN_MS` = 10 s, the running noise event is marked `acked`, and `listen_until` ends the listen on the tick (`talk_flow.rs:859`).
- `link/noise_event.rs::on_start_pause` leaves the gentle-alert window of `link/soft_window.rs` open. `end_pause` opens it on a quiet end. Android draws the gentle banner from `softWindowUntilWallMs` and the pause banner from the pause state, so both show.

Layer: every rule here is core safety logic (AGENTS.md §5.1). The platforms only render new contract fields and play one vibration.

## Goals / Non-Goals

**Goals:**

- Keep the bound on the alert delay explicit and testable after the cooldown is removed.
- Keep one source of truth for "is this parent covered for this event": the core noise event, not a platform timer.

**Non-Goals:**

- No change to the budget values, the 30 s talk limit, the 2 s tail, the 500 ms hold or the per-link request rate.
- No new wire message. The parent's listen state already reaches the baby (`Listen { enabled }`).

## Decisions

### D1: Remove the cooldown and rely on the budget

- **Pros:** a slipped finger can finish the sentence at once (persona interviews, owner). The budget already caps the total noise pause across all parents, so a deliberate chain can never hide a cry for longer than 90 s plus the 2 s tail.
- **Cons:** the worst-case alert delay under a deliberate chain rises from one talk limit plus the tail plus the cooldown to the budget plus the tail (92 s). One parent can use the whole budget in one burst.
- **Recommendation:** remove it. The parent who talks heard the child and is on the way. The other parent sees "noise detection paused" during every talk (`audio-monitoring` "Noise pause is bounded and shown"). The budget bounds the rest. `TALK_COOLDOWN_MIN_MS`, `cooldown()` and the `Cooldown` deny path go. `TalkDenyReason::Cooldown` stays in the parser for old baby units, and the parent shows it like a budget denial with its `retry_in_ms`.

### D2: After-talk listen stops acknowledging; its end re-evaluates the event

- **Pros:** closes the hole that a 60 s listen opens. Without it, a parent who talks and falls asleep would have the event acknowledged with no alert ever (failure scenario "Parent fell asleep after talking"). It reuses the normal alert chain, so no second alarm path exists.
- **Cons:** a parent who talked and listens attentively for 60 s while the child keeps crying gets the alert chain at 60 s. This is intended: a still-crying child after a minute needs attention.
- **Recommendation:** the talk press keeps setting `acked` while the talk runs, as today. `start_after_listen` stops setting `acked`, and the talk end clears the acknowledgment that came from the talk press. During the after-talk listen the event is held in a new "covered by after-talk listen" state, so the alert stays quiet while the parent hears the audio. When `listen_until` expires, or the parent taps Stop, the core drops that state. If the event still runs, the core emits the normal alert start for that parent, from step 0 and following the parent's alert setting. A deliberate Listen or keep-listening still acknowledges, as `parent-alerts` "Listen acknowledges a noise event" says.

### D3: 60 s, restart on re-press, end vibration as a core event

- **Pros:** the countdown and its end come from one clock (the core tick), so Android and web agree. The vibration is a platform effect of a core event, not a platform timer.
- **Cons:** a new `LinkEvent` variant (for example `AfterTalkListenEnded`) and a contract field for the remaining time change both API snapshots.
- **Recommendation:** `TALK_AFTER_LISTEN_MS` = 60_000. A new talk clears `listen_until`, and the release sets it again, as the existing "ours" check already allows. Expiry emits `ListenChanged { enabled: false }` plus the new end event. Android plays one short vibration through the existing haptics helper. The browser calls `navigator.vibrate` where it exists, and does nothing otherwise. Stop maps to the existing listen-off command, so no new command is needed.

### D4: A pause closes the gentle window

- **Pros:** one banner at a time, and the parent's pause visibly wins. It also removes the case where a closed pause leaves a stale window that later softens an alert the parent did not expect to be soft.
- **Cons:** after an End inside a former window, the next alert is full, not soft. This is confirmed by the owner (example "End after a pause in the window leaves it closed").
- **Recommendation:** `on_start_pause` closes the window: it clears the stored end, emits the existing soft-window state as closed, and persists that, so a restart restores nothing. `end_pause` keeps opening a new window on a quiet end only.

### D5: Pause on a soft alert as a guard test

- **Recommendation:** the Pause control already exists on the alert screen and in the notification for every noise alert. Two DSL guard tests prove it for the soft variant. A red result is fixed in this change.

## Privacy effect

None. No new data leaves a device. The listen state the baby already receives keeps the same shape. No log line gains a field.

## Risks / Trade-offs

- [Longer worst-case delay under chained talks (D1)] → bounded by the budget, proven by the host simulation scenario "Chained presses while the baby cries" with a hard 92 s assertion. The other parent sees the pause note.
- [The 92 s bound covers the noise-gate pause only] → it is the delay of the first alert to any parent who is not talking. The parent who talks is covered for the talk plus the 60 s listen after the last release, so after a used-up budget that parent's own chain can start up to about 90 s of talk plus 60 s of listen after the cry began. This is intended: that parent hears the child the whole time, and the other parent is alerted within 92 s.
- [Old parent app talks to a new baby: it never sees `cooldown`] → harmless, the old app simply gets grants sooner.
- [New parent app talks to an old baby that still sends `cooldown`] → the parser keeps the variant, and the parent shows a budget-style wait with `retry_in_ms`.
- [Alert chain at the end of the listen could surprise a parent who is already at the cot] → the end vibration warns first, and the parent's claim ("going to the baby") or a Listen tap acknowledges the event as before.
- [Gentle window closed by a pause during an Android process restart race] → the window state is persisted in the same step as the pause start. A restart test covers it.

## Migration Plan

Ship the baby and parent core together, as usual for one app version. No stored data changes shape. The persisted gentle-window end is cleared by a pause, and an old value from before the update is honoured until it expires. Rollback: revert the change. The `cooldown` reason was never removed from the parser, so mixed versions keep working.

## Discarded alternatives

- **Keep the 10 s cooldown:** safest on paper, but the field fault shows it blocks the sentence a parent needs to finish. Rejected by the owner (2026-12-10).
- **Shorten the cooldown to 2 s:** the parent still meets a "wait" right after a slip, and it adds no bound that the budget does not already give.
- **Same-parent continuation grace (re-press within 3 s continues the talk without a new request):** it saves one round trip but needs a second arbitration path in the core, so two rules guard one budget.
- **After-talk listen keeps acknowledging the event (only lengthen to 60 s):** it leaves a parent who fell asleep after talking with no alert. This fails the safety rule.
- **Extend control (+60 s):** declined by the owner, because Listen covers it.
- **End the after-talk listen on screen lock:** declined by the owner. Monitoring runs underneath, so a locked listen is safe.
- **Hide the gentle banner while paused but keep the window open:** it fixes the screen, not the state. The window would still soften an alert after an End, which the owner does not want.
