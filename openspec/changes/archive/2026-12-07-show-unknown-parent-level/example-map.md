# Example map

Source: field test of 2026-12-05; split out of `fix-field-test-audio` on 2026-12-06 unchanged. Every example below was confirmed by the owner on 2026-12-05. No question is open.

## Rule: The parent shows an unknown level, never a calm one — a heartbeat without a level, or no heartbeat for 12 s while no audio streams, draws the no-sound strip instead of flat bars

### Examples

- confirmed (owner 2026-12-05): "Heartbeat without a level" — parent connected, bars drawn from heartbeat rms 0.0312 at 60.0 s; the heartbeat at 70.0 s has no rms: from 70.0 s the strip shows the no-sound look (hatched) and no bar height; the level is not 0.
- confirmed (owner 2026-12-05): "Level comes back" — a heartbeat with rms 0.02 at 100.0 s: the strip draws bars again from the next tick.
- confirmed (owner 2026-12-05): "Heartbeat missing for 12 s" — last heartbeat at 0 s with rms 0.4, no audio streaming: the bar height holds until 11.999 s and from 12.0 s the strip shows the unknown look (today it silently drops to 0).
- confirmed (owner 2026-12-05): "Own talk keeps the strip" (guard) — the parent holds the talk button, the baby's heartbeats carry no rms during the noise pause: the strip is not switched to the unknown look.
- confirmed (owner 2026-12-05): "Unknown level is not 'All quiet'" (failure) — the level is unknown since 70.0 s and no noise event ran: "All quiet since {time}" is not shown from 70.0 s (the calm statement needs a known level).
- confirmed (owner 2026-12-06): "Before the first heartbeat" — the parent is connected and has received no heartbeat and no level yet: the level counts as unknown and the strip shows the hatched no-sound look (built; decision 58).
- confirmed (owner 2026-12-05): "Web shows the same" — the browser parent follows the same four examples above with the same texts.

### Questions

None.

### Seam

platform (`ParentModelTest` with a fake clock for the contract field `levelKnown`), UI (Compose and Vitest for the strip look). Not caught: how it looks on a real phone in a dark room.
