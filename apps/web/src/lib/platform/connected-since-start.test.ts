import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  RELAY_MAILBOX,
  emitStatus,
  flush,
  restartMonitoring,
  setup,
  submitInvite,
  type Setup,
} from "../../test/controller-fixtures";

/** A parent that pairs and connects; the core reports its first verified connection. */
async function connectedParent(t: Setup): Promise<void> {
  t.core.script = (input) => (input.type === "start" ? [emitStatus({ state: "connecting" })] : []);
  await submitInvite(t, {
    psk: Uint8Array.from({ length: 32 }, (_, i) => i + 1),
    mailboxes: [RELAY_MAILBOX],
    expiresS: t.time.wallMs() / 1000 + 300,
  });
  t.core.script = () => [{ type: "persist_connected" }, emitStatus({ state: "connected" })];
  t.time.advance(250);
  await flush();
}

describe("the connected-since-start flag of a web run", () => {
  let setItem: ReturnType<typeof vi.spyOn>;
  let idbOpen: ReturnType<typeof vi.spyOn> | undefined;
  let cachesOpen: ReturnType<typeof vi.spyOn> | undefined;

  beforeEach(() => {
    window.localStorage.clear();
    window.sessionStorage.clear();
    setItem = vi.spyOn(Storage.prototype, "setItem");
    // jsdom has neither API in every version; spy only where the page could reach one.
    idbOpen = typeof indexedDB === "undefined" ? undefined : vi.spyOn(indexedDB, "open");
    cachesOpen = typeof caches === "undefined" ? undefined : vi.spyOn(caches, "open");
  });
  afterEach(() => {
    setItem.mockRestore();
    idbOpen?.mockRestore();
    cachesOpen?.mockRestore();
  });

  it("is false when the page has just loaded", async () => {
    // spec: link-supervision/web-page-reloaded
    const t = setup();
    await connectedParent(t);
    expect(t.core.configs[0]?.connected_since_start).toBe(false);

    // A reload is a new page: a new controller, nothing of the old run left to resume from.
    const reloaded = setup();
    await connectedParent(reloaded);
    expect(reloaded.core.configs[0]?.connected_since_start).toBe(false);
  });

  it("is false again for a new start after Stop, even after a connection", async () => {
    // spec: link-supervision/new-evening-new-quiet-phase
    const t = setup();
    await connectedParent(t);
    await restartMonitoring(t);
    expect(t.core.configs.length).toBeGreaterThan(1);
    expect(t.core.configs[t.core.configs.length - 1]?.connected_since_start).toBe(false);
  });

  it("is kept in memory only: persisting the connection writes to no browser storage", async () => {
    // spec: link-supervision/web-page-reloaded
    const t = setup();
    await connectedParent(t);
    expect(t.core.configs[0]?.connected_since_start).toBe(false);
    expect(setItem).not.toHaveBeenCalled();
    expect(window.localStorage.length + window.sessionStorage.length).toBe(0);
    if (idbOpen) expect(idbOpen).not.toHaveBeenCalled();
    if (cachesOpen) expect(cachesOpen).not.toHaveBeenCalled();
  });
});
