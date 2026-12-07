import { beforeEach, describe, expect, it } from "vitest";
import { cspAllows } from "./mailbox-policy";
import { connectedUrl, lanBridgeTarget, lanBridgeUrl, withLanBridge } from "./lan-bridge";
import { createWebSocketSignaling, type SignalingListener, type WebSocketCtor } from "./signaling";
import { FakeWebSocket } from "../../test/fake-websocket";

const LOCAL = { protocol: "http:", hostname: "localhost", host: "localhost:8080" };
const HOSTED = { protocol: "https:", hostname: "app.example", host: "app.example" };
const plain = createWebSocketSignaling(FakeWebSocket as unknown as WebSocketCtor);

function listener() {
  const log: string[] = [];
  const l: SignalingListener = {
    onOpen: () => log.push("open"),
    onMessage: (t) => log.push(`msg:${t}`),
    onClose: () => log.push("close"),
  };
  return { log, l };
}

describe("which mailbox addresses go through the bridge", () => {
  it("takes ws URLs of RFC 1918 and unique local literals", () => {
    expect(lanBridgeTarget("ws://192.168.1.5:8787")).toEqual({ host: "192.168.1.5", port: 8787 });
    expect(lanBridgeTarget("ws://10.0.0.7:8787/")).toEqual({ host: "10.0.0.7", port: 8787 });
    expect(lanBridgeTarget("ws://172.16.0.1:8787")).toEqual({ host: "172.16.0.1", port: 8787 });
    expect(lanBridgeTarget("ws://[fd12:3456::9]:8787")).toEqual({
      host: "fd12:3456::9",
      port: 8787,
    });
  });

  it("leaves everything else alone", () => {
    for (const url of [
      "wss://gs.mydata.rocks/signaling",
      "ws://localhost:8787",
      "ws://127.0.0.1:8787",
      "ws://8.8.8.8:8787",
      "ws://172.32.0.1:8787",
      "ws://169.254.1.1:8787",
      "ws://[fe80::1]:8787",
      "ws://[::ffff:192.168.1.5]:8787",
      "ws://nas.local:8787",
      "wss://192.168.1.5:8787",
      "not a url",
    ]) {
      expect(lanBridgeTarget(url), url).toBeNull();
    }
  });

  it("names the bridge on the page's own host, which the CSP lets through as 'self'", () => {
    const url = lanBridgeUrl(LOCAL);
    expect(url).toBe("ws://localhost:8080/lan-bridge");
    expect(cspAllows(["'self'"], { ...LOCAL, port: "8080" }, url)).toBe(true);
  });
});

describe("the address the CSP policy is asked about", () => {
  it("is the bridge for a LAN mailbox in local mode and the address itself otherwise", () => {
    expect(connectedUrl("ws://192.168.1.5:8787", LOCAL)).toBe("ws://localhost:8080/lan-bridge");
    expect(connectedUrl("wss://gs.mydata.rocks/signaling", LOCAL)).toBe(
      "wss://gs.mydata.rocks/signaling",
    );
    expect(connectedUrl("ws://192.168.1.5:8787", HOSTED)).toBe("ws://192.168.1.5:8787");
  });
});

describe("the bridged mailbox socket", () => {
  beforeEach(() => {
    FakeWebSocket.instances = [];
  });

  it("opens the bridge, names the target first, and relays frames untouched", () => {
    const { log, l } = listener();
    const socket = withLanBridge(plain, LOCAL)("ws://192.168.1.5:8787", l);
    const ws = FakeWebSocket.instances[0];
    expect(ws?.url).toBe("ws://localhost:8080/lan-bridge");
    ws?.open();
    expect(ws?.sent).toEqual([JSON.stringify({ type: "target", host: "192.168.1.5", port: 8787 })]);
    expect(log).toEqual(["open"]);
    ws?.receive('{"type":"challenge","nonce":"AAAAAAAAAAAAAAAAAAAAAA"}');
    socket.send('{"type":"admit"}');
    expect(ws?.sent.at(-1)).toBe('{"type":"admit"}');
    expect(log.at(-1)).toBe('msg:{"type":"challenge","nonce":"AAAAAAAAAAAAAAAAAAAAAA"}');
    ws?.drop();
    expect(log.at(-1)).toBe("close");
  });

  it("opens every other address as named", () => {
    withLanBridge(plain, LOCAL)("wss://gs.mydata.rocks/signaling", listener().l);
    withLanBridge(plain, LOCAL)("ws://localhost:8787", listener().l);
    expect(FakeWebSocket.instances.map((w) => w.url)).toEqual([
      "wss://gs.mydata.rocks/signaling",
      "ws://localhost:8787",
    ]);
  });

  it("changes nothing outside local mode", () => {
    expect(withLanBridge(plain, HOSTED)).toBe(plain);
    withLanBridge(plain, HOSTED)("ws://192.168.1.5:8787", listener().l);
    expect(FakeWebSocket.instances[0]?.url).toBe("ws://192.168.1.5:8787");
  });
});
