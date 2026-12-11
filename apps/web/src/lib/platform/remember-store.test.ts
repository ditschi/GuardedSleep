import { describe, expect, it } from "vitest";
import { probeRememberStore, type ProbeEnv } from "./remember-store";

const fine: ProbeEnv = {
  isSecureContext: true,
  hostname: "gs.example.org",
  hasSubtle: true,
  hasLocks: true,
  openDatabase: () => Promise.resolve(),
};

describe("the Remember this browser probe", () => {
  it("is available where the browser can create, read and lock a store", async () => {
    expect(await probeRememberStore(fine)).toBe("available");
  });

  // spec: web-client/storage-unavailable
  it.each([
    ["no secure context", { isSecureContext: false }],
    ["no WebCrypto subtle", { hasSubtle: false }],
    ["no Web Locks", { hasLocks: false }],
    ["an IndexedDB that refuses to open", { openDatabase: () => Promise.reject(new Error("x")) }],
    [
      "an IndexedDB that throws at once",
      {
        openDatabase: () => {
          throw new DOMException("blocked", "SecurityError");
        },
      },
    ],
  ] satisfies Array<[string, Partial<ProbeEnv>]>)("is unavailable with %s", async (_n, over) => {
    expect(await probeRememberStore({ ...fine, ...over })).toBe("unavailable");
  });

  // spec: web-client/loopback-origin
  it.each(["localhost", "127.0.0.1", "[::1]"])(
    "is unavailable on the loopback host %s",
    async (h) => {
      expect(await probeRememberStore({ ...fine, hostname: h })).toBe("unavailable");
    },
  );
});
