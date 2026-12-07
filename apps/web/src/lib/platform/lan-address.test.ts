import type { CoreLink, LinkConfig, LinkInput } from "@guardedsleep/core-wasm";
import { describe, expect, it } from "vitest";
import {
  fetchLanAddress,
  formatLanAddress,
  isPrivateLanHost,
  onLoopbackOrigin,
  type LanAddress,
} from "./lan-address";
import { LinkDriver, type LinkDriverOptions } from "./link-driver";
import { createWebSocketSignaling } from "./signaling";
import { FakeMedia } from "../../test/fake-media";
import { FakeTime } from "../../test/fake-time";
import { FakeWebSocket } from "../../test/fake-websocket";

const answer = (status: number, body: unknown): typeof fetch =>
  (async () => new Response(JSON.stringify(body), { status })) as typeof fetch;

describe("fetchLanAddress", () => {
  it("reads host and port from GET /lan on the page's own origin", async () => {
    const seen: string[] = [];
    const fetchFn = (async (input: RequestInfo | URL) => {
      seen.push(String(input));
      return new Response(JSON.stringify({ host: "192.168.1.20", port: 8787 }));
    }) as typeof fetch;
    expect(await fetchLanAddress(fetchFn)).toEqual({ host: "192.168.1.20", port: 8787 });
    expect(seen).toEqual(["/lan"]);
  });

  it("is null when the server has no private address (404)", async () => {
    expect(await fetchLanAddress(answer(404, "no"))).toBeNull();
  });

  it("is null when the request fails or the answer is not an address", async () => {
    const failing = (async () => {
      throw new TypeError("offline");
    }) as typeof fetch;
    expect(await fetchLanAddress(failing)).toBeNull();
    expect(await fetchLanAddress(answer(200, { host: "10.0.0.1", port: "8787" }))).toBeNull();
    expect(await fetchLanAddress(answer(200, { host: "", port: 8787 }))).toBeNull();
    expect(await fetchLanAddress(answer(200, { host: "10.0.0.1", port: 70000 }))).toBeNull();
    const html = (async () => new Response("<!doctype html>")) as typeof fetch;
    expect(await fetchLanAddress(html)).toBeNull();
  });
});

describe("onLoopbackOrigin", () => {
  it("is true only for http on a loopback name", () => {
    const at = (protocol: string, hostname: string) => onLoopbackOrigin({ protocol, hostname });
    expect(at("http:", "localhost")).toBe(true);
    expect(at("http:", "127.0.0.1")).toBe(true);
    expect(at("http:", "[::1]")).toBe(true);
    expect(at("https:", "localhost")).toBe(false);
    expect(at("http:", "192.168.1.5")).toBe(false);
    expect(at("http:", "gs.mydata.rocks")).toBe(false);
  });
});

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

async function started(role: LinkConfig["role"], lanAddress: LinkDriverOptions["lanAddress"]) {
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
    lanAddress,
  });
  driver.start();
  for (let i = 0; i < 10; i++) await Promise.resolve();
  return { inputs, driver };
}

const own: LanAddress = { host: "192.168.1.20", port: 8787 };

describe("the baby's own LAN address", () => {
  it("is fed to the core as lan_listener once the run has started", async () => {
    const { inputs } = await started("baby", async () => own);
    expect(inputs).toContainEqual({ type: "lan_listener", host: "192.168.1.20", port: 8787 });
  });

  it("feeds nothing when the server has no private address", async () => {
    const { inputs } = await started("baby", async () => null);
    expect(inputs.map((i) => i.type)).not.toContain("lan_listener");
  });

  it("is never asked for on a parent run", async () => {
    let asked = false;
    const { inputs } = await started("parent", async () => {
      asked = true;
      return own;
    });
    expect(asked).toBe(false);
    expect(inputs.map((i) => i.type)).not.toContain("lan_listener");
  });

  it("is dropped when the run ended before the answer came", async () => {
    let resolve: (a: LanAddress) => void = () => undefined;
    const pending = new Promise<LanAddress>((r) => (resolve = r));
    const { inputs, driver } = await started("baby", () => pending);
    driver.abort();
    resolve(own);
    for (let i = 0; i < 10; i++) await Promise.resolve();
    expect(inputs.map((i) => i.type)).not.toContain("lan_listener");
  });
});

describe("formatLanAddress", () => {
  it("joins host and port and brackets an IPv6 literal", () => {
    expect(formatLanAddress({ host: "192.168.1.20", port: 8788 })).toBe("192.168.1.20:8788");
    expect(formatLanAddress({ host: "fd00::1", port: 8788 })).toBe("[fd00::1]:8788");
  });
});

describe("isPrivateLanHost", () => {
  it("accepts RFC 1918 and unique local literals only", () => {
    for (const ok of [
      "10.1.2.3",
      "172.16.0.1",
      "172.31.0.1",
      "192.168.1.5",
      "[fd12:3456::9]",
      "[fc00::1]",
    ]) {
      expect(isPrivateLanHost(ok), ok).toBe(true);
    }
    for (const bad of [
      "127.0.0.1",
      "[::1]",
      "localhost",
      "172.32.0.1",
      "100.64.0.1",
      "169.254.1.1",
      "[fe80::1]",
      "8.8.8.8",
      "[::ffff:c0a8:105]",
      "192.168.1.5.nip.io",
    ]) {
      expect(isPrivateLanHost(bad), bad).toBe(false);
    }
  });
});
