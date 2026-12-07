# Design

## Context

`add-talk-back` design section 9 ("Deliberate hold") fixed a 300 ms hold and kept TalkBack's double-tap-and-hold as the accessible path. The owner decided on 2026-12-06 (persona panel, unanimous) to lengthen and show the hold and to name a screen-reader path. Layering is unchanged: the hold and its ring live in `app` (`TalkTile.kt`) and `apps/web` (`TalkButton.svelte`, `talk-constants`); the core and the platform keep deciding grant, limits and cap.

## Goals / Non-Goals

**Goals:** fewer accidental talks, visible progress, an accessible way to talk that does not rely on a hold gesture. **Non-Goals:** any core, protocol, limit or cooldown change; locking a talk; full duplex.

## Decisions

### 1. Hold time and feedback

`HOLD_MS` (Android) and `TALK_HOLD_MS` (web) become 500; listen stays 150. A ring fills over the hold; a short haptic tick at the press (`HapticFeedbackType.TextHandleMove` today marks 5 s left, so the implementer picks a distinct tick and a test records it). Reduced motion: Android reads the system animation scale, web `prefers-reduced-motion`; the indicator is then a static ring.

### 2. Screen-reader path

- Android: `CustomAccessibilityAction("Start talking")` and `("Stop talking")` on the talk tile semantics; while `talking` a Stop button of at least 48 dp. The mic-open rule (no announcements) stays: the Stop button is focusable but the state change is announced only after the talk ends.
- Web: a click without a preceding hold (what screen readers send) starts the talk; the Stop button and `Escape` end it; keyboard users keep hold on Space or Enter. To verify at implementation: that the current Space and Enter hold does not also fire `click`.
- The parent unit runs the same 30 s cap and haptics. The only exception to "release ends the talk" is this path.

### 3. Copy (new keys, `locales/en.json`, all locales `machineTranslated`)

`native.ui.talk.startAction` "Start talking", `native.ui.talk.stopAction` "Stop talking", `native.ui.talk.stopButton` "Stop"; the same three under `webScreens.talk`. No other copy changes; the ring and tick have none.

### 4. Archive order

`add-talk-back` is built but not archived, so `talk-back/spec.md` does not exist in `openspec/specs` yet. The MODIFIED block "Push-to-talk" copies the add-talk-back text with the exception and two scenarios added; it applies after `add-talk-back` is archived. **Archive this change after `add-talk-back`** and rebase the block on its text then. The other requirements are ADDED. `ui-appearance` is MODIFIED against the main spec (full text copied).

### 5. Tests

Screenshot baselines of the talk tile change; they are re-recorded in one batched step in the pinned build image, never by hand (tasks 4.1).

## Discarded alternatives

- **Slide-and-hold.** Pros: a second deliberate motion. Cons: a gesture without a one-handed or switch alternative, conflicts with "can't be locked" slide feedback.
- **Two-step arm-then-hold.** Pros: hardest to trigger by accident. Cons: slow when a child cries; two taps at night.
- **Longer 800 ms hold.** Pros: fewer accidental starts. Cons: feels broken to a hurried parent; 500 ms with a visible ring was enough for the panel.
- **Proximity-sensor pocket guard.** Pros: stops pocket talks. Cons: a new sensor path and permission-free but device-dependent behaviour; unlocked-and-in-front already excludes most pockets.
- **Keep 300 ms with ring only.** Pros: no timing change. Cons: the ring would fill almost instantly and guard nothing.

## Risks / Trade-offs

- 500 ms is a slightly slower talk; the ring explains the wait. A screen-reader talk can run 30 s with no finger on the button: accepted because the Stop button, the cap and the haptics bound it and it needs an explicit action.

## Migration Plan

No data or protocol change; rollback is the previous app version.
