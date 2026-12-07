import type { CoreLink, LinkConfig, LinkInput } from "@guardedsleep/core-wasm";
import { describe, expect, it } from "vitest";
import { openLanCandidates, parseCandidate, type CandidateStream } from "./lan-candidates";
import { LinkDriver, type LinkDriverOptions } from "./link-driver";
import { createWebSocketSignaling } from "./signaling";
import { FakeMedia } from "../../test/fake-media";
import { FakeTime } from "../../test/fake-time";
import { FakeWebSocket } from "../../test/fake-websocket";

/** Stands in for EventSource: the test pushes events, the module closes it. */
class FakeStream implements CandidateStream {
  static opened: FakeStream[] = [];
  onmessage: ((event: MessageEvent<unknown>) => void) | null = null;
  closed = false;
  constructor(readonly url: string) {
    FakeStream.opened.push(this);
  }
  close(): void {
    this.closed = true;
  }
  push(data: unknown): void {
    this.onmessage?.({ data } as MessageEvent<unknown>);
  }
}

const config = (role: LinkConfig["role"]): LinkConfig => ({
  role,
  psk_b64url: "A".repeat(43),
  seed: "07".repeat(32),
  heartbeat_interval_ms: 10_000,
  alarm_after_ms: 60_000,
  noise_threshold: 0.12,
  noise_hold_ms: 800,
});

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

async function started(role: LinkConfig["role"], local: boolean) {
  FakeStream.opened = [];
  const { inputs, core } = recordingCore();
  const time = new FakeTime();
  const lanCandidates: LinkDriverOptions["lanCandidates"] = local
    ? (on) => openLanCandidates((url) => new FakeStream(url), on)
    : undefined;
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
    lanCandidates,
  });
  driver.start();
  for (let i = 0; i < 10; i++) await Promise.resolve();
  return { inputs, driver };
}

describe("parseCandidate", () => {
  it("reads host and port and ignores everything else", () => {
    expect(parseCandidate('{"host":"192.168.1.9","port":8787}')).toEqual({
      host: "192.168.1.9",
      port: 8787,
    });
    for (const bad of ["", "nope", "[]", '{"host":"10.0.0.1"}', '{"host":"","port":1}', 7, null]) {
      expect(parseCandidate(bad)).toBeNull();
    }
  });
});

describe("the parent's discovery stream", () => {
  it("opens /lan/candidates and feeds each event to the core as lan_candidate", async () => {
    const { inputs } = await started("parent", true);
    expect(FakeStream.opened.map((s) => s.url)).toEqual(["/lan/candidates"]);
    FakeStream.opened[0]?.push('{"host":"192.168.1.9","port":8787}');
    expect(inputs).toContainEqual({ type: "lan_candidate", host: "192.168.1.9", port: 8787 });
  });

  it("ignores malformed events", async () => {
    const { inputs } = await started("parent", true);
    for (const bad of ["x", "{}", '{"host":"a","port":"1"}']) FakeStream.opened[0]?.push(bad);
    expect(inputs.map((i) => i.type)).not.toContain("lan_candidate");
  });

  it("is closed when the run ends", async () => {
    const { driver } = await started("parent", true);
    driver.abort();
    expect(FakeStream.opened[0]?.closed).toBe(true);
  });

  it("is not opened outside local mode or for a baby run", async () => {
    await started("parent", false);
    expect(FakeStream.opened).toEqual([]);
    await started("baby", true);
    expect(FakeStream.opened).toEqual([]);
  });
});
