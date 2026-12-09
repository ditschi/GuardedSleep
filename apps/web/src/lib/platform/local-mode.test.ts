import { describe, expect, it } from "vitest";
import { isLocalMode, localModeOrigin } from "./local-mode";

const loopback = { protocol: "http:", hostname: "127.0.0.1" };

describe("isLocalMode", () => {
  // spec: offline-lan/laptop-as-parent-unit
  it("is the release build served from loopback", () => {
    expect(isLocalMode(loopback, false)).toBe(true);
  });

  it("is off elsewhere", () => {
    expect(isLocalMode({ protocol: "https:", hostname: "gs.example" }, false)).toBe(false);
    expect(isLocalMode({ protocol: "http:", hostname: "192.168.1.5" }, false)).toBe(false);
  });

  it("is off in the dev server and the E2E build, which also serve from loopback", () => {
    expect(isLocalMode(loopback, true)).toBe(false);
  });
});

describe("localModeOrigin", () => {
  // spec: web-client/local-mode-microphone-origin
  it("names the loopback origin with its port in local mode", () => {
    const here = { protocol: "http:", hostname: "localhost", host: "localhost:8787" };
    expect(localModeOrigin(here, false)).toBe("http://localhost:8787");
  });

  it("is null outside local mode", () => {
    const web = { protocol: "https:", hostname: "gs.example", host: "gs.example" };
    expect(localModeOrigin(web, false)).toBeNull();
    const dev = { protocol: "http:", hostname: "localhost", host: "localhost:5173" };
    expect(localModeOrigin(dev, true)).toBeNull();
  });
});
