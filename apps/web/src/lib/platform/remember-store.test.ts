import { describe, expect, it } from "vitest";
import { probeRememberStore, type ProbeEnv } from "./remember-store";

const fine: ProbeEnv = {
  isSecureContext: true,
  localMode: false,
  hasSubtle: true,
  hasLocks: true,
  openDatabase: () => Promise.resolve(),
};

describe("the Remember this browser probe", () => {
  it("is available where the browser can create, read and lock a store", async () => {
    expect(await probeRememberStore(fine)).toBe("available");
  });

  // spec: web-client/storage-unavailable-failure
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
  // Local PC mode (a release build on loopback) is unavailable; the dev and e2e builds on loopback
  // are not local mode, so they stay available (design D32).
  it("is unavailable in local PC mode and available on a dev or e2e loopback page", async () => {
    expect(await probeRememberStore({ ...fine, localMode: true })).toBe("unavailable");
    expect(await probeRememberStore({ ...fine, localMode: false })).toBe("available");
  });
});
