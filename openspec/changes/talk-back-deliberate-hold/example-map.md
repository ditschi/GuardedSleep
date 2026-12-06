# Example map

Session: owner decision of 2026-12-06 after a persona panel (unanimous). All examples are confirmed by the owner on 2026-12-06; `confirmed (failure)` marks a failure-path example.

## Rule: Talk starts only after a deliberate 500 ms hold

### Examples

- confirmed: the button is held 400 ms and released → no talk request is sent, the hint "Hold the button to talk" shows.
- confirmed: the button is held 500 ms → a talk is requested ("One moment…").
- confirmed: the listen bar is held 150 ms → listening toggles as before (listen keeps its 150 ms).
- confirmed (failure): a press that starts on the listen bar and slides onto talk → no talk request.

### Questions

- [x] 500 ms or 800 ms? 500 ms (owner 2026-12-06; 800 ms discarded as too slow for a crying child).

### Seam

Kotlin acceptance DSL over TestPhones for the request; Compose test for the hint. Web: Vitest on `TalkButton`.

## Rule: The hold shows its progress and the press is felt

### Examples

- confirmed: press → a short haptic tick at once and a ring that fills over 500 ms around the button.
- confirmed: release at 300 ms → the ring disappears, no talk.
- confirmed: reduced motion on → a static indicator while holding, no animation.
- confirmed: grant arrives → the existing "Speak now" colour flip, filled ring and distinct haptic.

### Questions

- [x] Ring only, keeping 300 ms? Discarded; the ring accompanies the longer hold (owner 2026-12-06).

### Seam

Compose test of the ring state and haptic recorder (Robolectric); web: Vitest on the ring attribute and `prefers-reduced-motion`.

## Rule: Release ends the talk at once

### Examples

- confirmed: release at 10 s of a talk → the microphone closes and the baby unit stops playing.
- confirmed: the finger slides off the button and lifts → the talk ends.
- confirmed: sliding up → "Talk-back can't be locked", the talk is not locked.

### Seam

Kotlin acceptance DSL (existing talk scenarios); Compose test for the slide.

## Rule: Talk only while unlocked, screen on and the app in front

### Examples

- confirmed (failure): touches on the lock screen → no talk request (guard for built behaviour).
- confirmed (failure): the app leaves the foreground mid-hold → the talk ends.

### Seam

Existing `talk-back` scenarios; guard tests, no red step.

## Rule: A screen-reader user starts and stops a talk with named actions

### Examples

- confirmed: TalkBack "Start talking" action → the talk is requested without any hold and runs until Stop or 30 s.
- confirmed: the Stop button (at least 48 dp) or the "Stop talking" action → the talk ends at once.
- confirmed: 5 s before the 30 s cap and at the cut → haptics as for a held talk.
- confirmed: web, a screen reader activates the button (a click without a hold) → talk starts; the Stop button ends it; keyboard users keep hold on Space or Enter.
- confirmed (failure): the screen reader path on a locked device → no talk request.

### Seam

Compose semantics test (custom actions, Stop size) plus the acceptance DSL for the talk; web: Vitest and Playwright.
