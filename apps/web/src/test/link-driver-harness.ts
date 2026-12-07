/*
 * A started `LinkDriver` over a core that only records its inputs, for the platform tests that
 * look at what the driver feeds the core. Test-only.
 */
import type { CoreLink, LinkConfig, LinkInput } from "@guardedsleep/core-wasm";
import { LinkDriver, type LinkDriverOptions } from "../lib/platform/link-driver";
import { createWebSocketSignaling } from "../lib/platform/signaling";
import { FakeMedia } from "./fake-media";
import { FakeTime } from "./fake-time";
import { FakeWebSocket } from "./fake-websocket";

const config = (role: LinkConfig["role"]): LinkConfig => ({
  role,
  psk_b64url: "A".repeat(43),
  seed: "07".repeat(32),
  heartbeat_interval_ms: 10_000,
  alarm_after_ms: 60_000,
  noise_threshold: 0.12,
  noise_hold_ms: 800,
});

/** A core that only records the inputs it gets. */
function recordingCore() {
  const inputs: LinkInput[] = [];
  const link = {
    handle: (_at: number, input: LinkInput) => {
      inputs.push(input);
      return [];
    },
    roomId: () => "room",
    free: () => undefined,
  } as unknown as CoreLink;
  return { inputs, core: { createLink: () => link } };
}

/** Starts a driver of `role`; `extra` adds the option under test (a LAN seam). */
export async function startedDriver(role: LinkConfig["role"], extra: Partial<LinkDriverOptions>) {
  const { inputs, core } = recordingCore();
  const time = new FakeTime();
  const driver = new LinkDriver({
    config: config(role),
    core,
    signaling: createWebSocketSignaling(FakeWebSocket),
    media: new FakeMedia(),
    clock: time,
    timers: time,
    listener: {
      onStatus: () => undefined,
      onEvent: () => undefined,
      onTick: () => undefined,
      onMicLevel: () => undefined,
      onRemoteLevel: () => undefined,
      onTalkMicLevel: () => undefined,
      onInboundStats: () => undefined,
      onTornDown: () => undefined,
    },
    entropy: 7,
    ...extra,
  });
  driver.start();
  for (let i = 0; i < 10; i++) await Promise.resolve();
  return { inputs, driver };
}
