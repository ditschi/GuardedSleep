import type { LinkStatus } from "@guardedsleep/core-wasm";

/** A core status in `state` with nothing known yet; `over` sets the fields a test cares about. */
export const linkStatus = (
  state: LinkStatus["state"],
  over: Partial<LinkStatus> = {},
): LinkStatus => ({
  state,
  level: 0,
  key: null,
  cause: null,
  acknowledged_until: null,
  last_alive_ms: null,
  down_since_ms: null,
  next_level_at_ms: null,
  alert_mode: "tone",
  ...over,
});
