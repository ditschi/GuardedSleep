# Proposal

## Why

`add-talk-back` (built on `main`, not yet archived) starts a talk after a 300 ms hold. A parent's phone in a pocket or a child's grabbing hand can reach 300 ms, and a talk puts a voice into the baby's room at night. A persona panel (event parents, daily parents, a hardware recycler with a grandparent, UX, Critical Reviewer) was unanimous on 2026-12-06: the hold should be longer, visibly filling, and the one accessible alternative to holding should be named, not implied.

## What Changes

- **Hold time 300 ms to 500 ms** for talk (listen stays 150 ms).
- **Hold feedback:** a ring fills around the button from press to activation, and a short haptic tick marks the press. The existing "Speak now" colour flip, filled ring and haptic at microphone attach stay. With reduced motion the ring is a static indicator instead of an animation.
- **Unchanged guards (kept as guard scenarios):** release ends the talk at once, also after the finger slid off; the tap hint and "Talk-back can't be locked" stay; talk only while unlocked, screen on and the app in front.
- **Screen-reader path:** custom accessibility actions "Start talking" and "Stop talking"; while talking a visible Stop button of at least 48 dp; the 30 s cap and the haptics at 5 s left and at the cut apply. This is the one named exception to "release ends the talk". The web client mirrors it.
- No new dependency, no core, relay, protocol or binding change.

Builds on `add-talk-back`: **archive after `add-talk-back`** (design "Archive order"). Modified capabilities: `talk-back`, `web-client`, `ui-appearance`.
