import { get } from "svelte/store";
import { afterEach, describe, expect, it, vi } from "vitest";
import { flush, pairedParent, setup } from "../../test/controller-fixtures";

/**
 * The controller side of "Remember this browser" (`remember-this-browser`, web-client). The fake
 * store records every call, so a test sees what the controller asked of the browser's storage.
 */
class FakeRememberStore {
  readonly calls: string[] = [];
  constructor(private readonly availability: "available" | "unavailable" = "available") {}
  probe(): Promise<"available" | "unavailable"> {
    this.calls.push("probe");
    return Promise.resolve(this.availability);
  }
  exists(): Promise<boolean> {
    this.calls.push("exists");
    return Promise.resolve(false);
  }
}

afterEach(() => vi.restoreAllMocks());

describe("WebController: Remember this browser", () => {
  // spec: web-client/off-by-default
  // spec: web-client/page-reload
  // spec: web-client/no-pairing-storage-added
  it("with the switch off the store sees only the start-up checks and no storage holds the pairing", async () => {
    const setItem = vi.spyOn(Storage.prototype, "setItem");
    const store = new FakeRememberStore();
    const t = setup({ rememberStore: store });
    await flush();
    await pairedParent(t);
    t.controller.renameConnection("parent", "web", "Nursery");
    await flush();

    expect(get(t.controller.settings).rememberBrowser).toBe("off");
    expect(store.calls.filter((c) => c !== "probe" && c !== "exists")).toEqual([]);
    const written = JSON.stringify(setItem.mock.calls);
    // The PSK `pairedParent` uses is the bytes 1..32.
    const psk = Buffer.from(Uint8Array.from({ length: 32 }, (_, i) => i + 1)).toString("base64url");
    for (const secret of ["Nursery", psk]) {
      expect(written.includes(secret)).toBe(false);
    }
  });

  // spec: web-client/storage-unavailable
  it("an unavailable store disables the switch and pairing works in memory", async () => {
    const setItem = vi.spyOn(Storage.prototype, "setItem");
    const t = setup({ rememberStore: new FakeRememberStore("unavailable") });
    await flush();
    await pairedParent(t);

    expect(get(t.controller.settings).rememberBrowser).toBe("unavailable");
    expect(get(t.controller.app).paired).toBe(true);
    expect(JSON.stringify(setItem.mock.calls).includes("Nursery")).toBe(false);
  });
});
