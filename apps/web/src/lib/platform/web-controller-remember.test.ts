import { get } from "svelte/store";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  emit,
  flush,
  nextRunMailboxes,
  pairedParent,
  RELAY_MAILBOX,
  SECRET,
  setup,
  startBabyPairing,
} from "../../test/controller-fixtures";
import { FakeRememberStore, type RememberedRecord } from "../../test/fake-remember-store";

/**
 * The controller side of "Remember this browser" (`remember-this-browser`, web-client). The fake
 * store records every call, so a test sees what the controller asked of the browser's storage.
 */

afterEach(() => vi.restoreAllMocks());

type Started = ReturnType<typeof setup>;

/** A controller on this store, after its restore settled. */
async function started(store: FakeRememberStore): Promise<Started> {
  const t = setup({ rememberStore: store });
  await flush();
  return t;
}

/** The window events the platform layer feeds the controller: `pagehide` and a cache restore. */
function pageEvents(t: Started): { hide: () => void; show: () => void } {
  const win = new EventTarget();
  t.controller.watchRememberLock(win as unknown as Window);
  return {
    hide: () => void win.dispatchEvent(new Event("pagehide")),
    show: () => void win.dispatchEvent(Object.assign(new Event("pageshow"), { persisted: true })),
  };
}

/** The switch shows `state` and nothing was restored. */
function expectNoRow(t: Started, state: string): void {
  expect(get(t.controller.settings).rememberBrowser).toBe(state);
  expect(get(t.controller.app).paired).toBe(false);
}

describe("WebController: Remember this browser", () => {
  // spec: web-client/off-by-default
  // spec: web-client/page-reload
  // spec: web-client/no-pairing-storage-added
  it("with the switch off the store sees only the start-up checks and no storage holds the pairing", async () => {
    const setItem = vi.spyOn(Storage.prototype, "setItem");
    const store = new FakeRememberStore();
    const t = await started(store);
    await pairedParent(t);
    t.controller.renameConnection("parent", "web", "Nursery");
    await flush();

    expect(get(t.controller.settings).rememberBrowser).toBe("off");
    expect(store.calls.filter((c) => c !== "probe" && c !== "exists" && c !== "acquire")).toEqual(
      [],
    );
    const written = JSON.stringify(setItem.mock.calls);
    // The PSK `pairedParent` uses is the bytes 1..32.
    const psk = Buffer.from(Uint8Array.from({ length: 32 }, (_, i) => i + 1)).toString("base64url");
    for (const secret of ["Nursery", psk]) {
      expect(written.includes(secret)).toBe(false);
    }
  });

  // spec: web-client/storage-unavailable-failure
  it("an unavailable store disables the switch and pairing works in memory", async () => {
    const setItem = vi.spyOn(Storage.prototype, "setItem");
    const t = setup({ rememberStore: new FakeRememberStore("unavailable") });
    await flush();
    await pairedParent(t);

    expect(get(t.controller.settings).rememberBrowser).toBe("unavailable");
    expect(get(t.controller.app).paired).toBe(true);
    expect(JSON.stringify(setItem.mock.calls).includes("Nursery")).toBe(false);
  });

  // spec: web-client/parent-reload-with-the-switch-on
  // spec: web-client/no-automatic-start-after-a-reload
  it("a new controller on the same store restores the parent row and starts nothing until a tap", async () => {
    const store = new FakeRememberStore();
    const first = setup({ rememberStore: store });
    await flush();
    first.controller.setRememberBrowser(true);
    await pairedParent(first);
    first.controller.renameConnection("parent", "web", "Nursery");
    await flush();
    const day = store.record?.lastUsedDay;
    expect(store.record).toMatchObject({ role: "parent", name: "Nursery" });

    const second = setup({ rememberStore: store });
    await flush();
    const app = get(second.controller.app);
    expect(app).toMatchObject({ paired: true, peerName: "Nursery", role: null, monitoring: false });
    expect(app.parentConnections).toHaveLength(1);
    expect(app.parentConnections[0]?.lastUsedDay).toBe(day);
    expect(get(second.controller.settings).rememberBrowser).toBe("on");
    // No automatic start (D12): no link, no socket.
    expect(second.core.configs).toHaveLength(0);

    second.controller.startConnection("parent", "web");
    await flush();
    expect(second.core.configs[0]?.psk_b64url).toBe(store.record?.pskB64Url);
    expect((second.core.configs[0]?.mailboxes ?? []).length).toBeGreaterThan(0);
  });

  // spec: web-client/turned-on-while-paired
  it("a pairing made before the restore settled is written once the lock is held", async () => {
    const store = new FakeRememberStore();
    store.created = true;
    let release: () => void = () => undefined;
    store.acquireGate = new Promise<void>((resolve) => (release = resolve));
    const t = setup({ rememberStore: store });
    await flush();
    await pairedParent(t);
    expect(store.saved).toHaveLength(0);

    release();
    await flush();

    expect(get(t.controller.settings).rememberBrowser).toBe("on");
    expect(store.saved).toHaveLength(1);
    expect(store.record).toMatchObject({ role: "parent" });
  });

  // spec: web-client/baby-reload-with-the-switch-on
  it("a remembered baby pairing comes back as the parent row and connects with the stored key", async () => {
    const store = new FakeRememberStore();
    const record: RememberedRecord = {
      role: "baby",
      pskB64Url: Buffer.from(Uint8Array.from({ length: 32 }, (_, i) => i + 1)).toString(
        "base64url",
      ),
      urls: ["wss://relay.test/sig"],
      pairedBefore: true,
      parentSecret: "ab".repeat(32),
      pinUntilS: null,
      name: "Mum",
      lastUsedDay: 20_000,
    };
    store.record = record;
    const t = await started(store);

    const app = get(t.controller.app);
    expect(app).toMatchObject({ paired: true, role: null, monitoring: false });
    expect(app.babyConnections).toHaveLength(1);
    expect(app.parentConnections).toHaveLength(0);

    t.controller.startConnection("baby", "web");
    await flush();
    expect(t.core.configs[0]?.psk_b64url).toBe(record.pskB64Url);
  });

  // spec: web-client/turned-on-while-paired
  // spec: web-client/persistent-storage-requested
  it("turning the switch on while paired writes at once and asks for persistence once", async () => {
    const store = new FakeRememberStore();
    store.persistenceGranted = false;
    const t = await started(store);
    await pairedParent(t);
    t.controller.renameConnection("parent", "web", "Nursery");
    await flush();
    expect(store.saved).toHaveLength(0);

    t.controller.setRememberBrowser(true);
    await flush();
    expect(store.saved).toHaveLength(1);
    expect(store.saved[0]).toMatchObject({ role: "parent", name: "Nursery", pairedBefore: true });
    expect(store.calls.filter((c) => c === "persist")).toHaveLength(1);
    // A refusal is ignored: the switch stays on.
    expect(get(t.controller.settings).rememberBrowser).toBe("on");
  });

  // spec: web-client/second-tab
  it("a page that does not hold the lock restores nothing and writes nothing", async () => {
    const store = new FakeRememberStore("available", "other_tab");
    store.record = {
      role: "parent",
      pskB64Url: "A".repeat(43),
      urls: ["wss://relay.test/sig"],
      pairedBefore: true,
      parentSecret: null,
      pinUntilS: null,
      name: "Nursery",
      lastUsedDay: 20_000,
    };
    const t = await started(store);

    expectNoRow(t, "other_tab");
    expect(store.calls).not.toContain("load");
    await pairedParent(t);
    expect(store.calls).not.toContain("save");
  });
});

describe("WebController: Remember this browser, write-through of updates", () => {
  const NEW_MAILBOX = { kind: "relay" as const, url: "wss://moved.test/sig" };

  async function rememberedParent() {
    const store = new FakeRememberStore();
    const t = await started(store);
    t.controller.setRememberBrowser(true);
    await pairedParent(t);
    await flush();
    return { store, t };
  }

  // spec: web-client/updates-are-remembered
  it("a new mailbox set from the baby is written, and the next run after a restore uses it", async () => {
    const { store, t } = await rememberedParent();
    // Written when the baby reports it, not only when the next run starts.
    t.core.script = () => [
      emit({ type: "mailboxes_updated", mailboxes: [RELAY_MAILBOX, NEW_MAILBOX] }),
    ];
    t.time.advance(250);
    await flush();
    expect(store.record?.urls).toContain(NEW_MAILBOX.url);
    await nextRunMailboxes(t, [RELAY_MAILBOX, NEW_MAILBOX]);

    const second = setup({ rememberStore: store });
    await flush();
    second.controller.startConnection("parent", "web");
    await flush();
    expect((second.core.configs[0]?.mailboxes ?? []).map((m) => m.url)).toContain(NEW_MAILBOX.url);
  });

  // spec: web-client/updates-are-remembered
  it("the pinned parent secret and the end of its window are written", async () => {
    const { store, t } = await rememberedParent();
    t.core.script = () => [emit({ type: "parent_pinned", secret: SECRET, window_until_s: 5000 })];
    t.time.advance(250);
    await flush();
    expect(store.record).toMatchObject({ parentSecret: SECRET, pinUntilS: 5000 });

    // After a restore the next run starts with the pinned secret and the end of its window.
    const second = setup({ rememberStore: store });
    await flush();
    second.controller.startConnection("parent", "web");
    await flush();
    expect(second.core.configs[0]).toMatchObject({
      pinned_parent: SECRET,
      pin_window_until_s: 5000,
    });

    t.core.script = () => [emit({ type: "parent_pinned", secret: SECRET })];
    t.time.advance(250);
    await flush();
    expect(store.record?.pinUntilS).toBeNull();
  });

  // spec: web-client/rename-is-remembered
  it("a rename writes the new name at once", async () => {
    const { store, t } = await rememberedParent();
    expect(t.controller.renameConnection("parent", "web", "Nursery")).toBe(true);
    await flush();
    expect(store.record?.name).toBe("Nursery");
  });

  // spec: web-client/updates-are-remembered
  it("using the connection writes the day of use", async () => {
    const { store, t } = await rememberedParent();
    t.controller.stopMonitoring();
    await flush();
    const before = store.saved.length;
    t.controller.startConnection("parent", "web");
    await flush();
    expect(store.saved.length).toBeGreaterThan(before);
    expect(store.record?.lastUsedDay).toBeGreaterThan(0);
  });

  // spec: web-client/never-another-storage-failure-guard
  it("no Storage write holds the key or a name while the switch is on", async () => {
    const setItem = vi.spyOn(Storage.prototype, "setItem");
    const { t } = await rememberedParent();
    t.controller.renameConnection("parent", "web", "Nursery");
    await nextRunMailboxes(t, [RELAY_MAILBOX, NEW_MAILBOX]);
    await flush();
    const psk = Buffer.from(Uint8Array.from({ length: 32 }, (_, i) => i + 1)).toString("base64url");
    const written = JSON.stringify(setItem.mock.calls);
    for (const secret of ["Nursery", psk, SECRET, NEW_MAILBOX.url]) {
      expect(written.includes(secret)).toBe(false);
    }
  });
});

describe("WebController: Remember this browser, deleting", () => {
  async function remembered() {
    const store = new FakeRememberStore();
    const t = await started(store);
    t.controller.setRememberBrowser(true);
    await pairedParent(t);
    await flush();
    t.controller.stopMonitoring();
    await flush();
    expect(store.record).not.toBeNull();
    return { store, t };
  }

  // spec: web-client/turned-off
  it("turning the switch off deletes the store and keeps the pairing in memory", async () => {
    const { store, t } = await remembered();
    t.controller.setRememberBrowser(false);
    await flush();
    expect(store.calls).toContain("remove");
    expect(store.record).toBeNull();
    expect(get(t.controller.settings).rememberBrowser).toBe("off");
    expect(get(t.controller.app).paired).toBe(true);
  });

  // spec: web-client/forget-deletes-the-remembered-pairing
  it("Forget deletes the whole store, keeps the switch on, and the next pairing writes it again", async () => {
    const { store, t } = await remembered();
    t.controller.forgetConnection("parent", "web");
    await flush();
    expect(store.calls).toContain("remove");
    expect(store.record).toBeNull();
    expect(get(t.controller.settings).rememberBrowser).toBe("on");

    store.calls.length = 0;
    await pairedParent(t);
    await flush();
    expect(store.record).not.toBeNull();
    expect(store.calls.indexOf("remove")).toBe(-1);
  });

  // spec: web-client/forget-deletes-the-remembered-pairing
  it("Forget all deletes the whole store", async () => {
    const { store, t } = await remembered();
    expect(t.controller.forgetAll()).toBe(true);
    await flush();
    expect(store.calls).toContain("remove");
    expect(store.record).toBeNull();
    expect(get(t.controller.settings).rememberBrowser).toBe("on");
  });

  // spec: web-client/forget-deletes-the-remembered-pairing
  it("a rename followed at once by Forget leaves no record", async () => {
    const { store, t } = await remembered();
    t.controller.renameConnection("parent", "web", "Nursery");
    t.controller.forgetConnection("parent", "web");
    await flush();
    expect(store.record).toBeNull();
  });

  // spec: web-client/role-change-deletes-the-remembered-pairing
  it("after a restore, choosing the other role forgets the pairing and deletes the store", async () => {
    const { store, t: first } = await remembered();
    expect(first.controller).toBeDefined();
    const t = await started(store);
    expect(get(t.controller.app)).toMatchObject({ paired: true, role: null });

    t.controller.chooseRole("baby");
    await flush();
    expect(store.calls).toContain("remove");
    expect(store.record).toBeNull();
    expect(get(t.controller.app).paired).toBe(false);

    // The new baby pairing is written under the baby role.
    await startBabyPairing(t);
    t.core.script = () => [emit({ type: "parent_pinned", secret: SECRET })];
    t.time.advance(250);
    await flush();
    expect(store.record).toMatchObject({ role: "baby" });
  });
});

describe("WebController: Remember this browser, unreadable and failing stores", () => {
  const seeded: RememberedRecord = {
    role: "parent",
    pskB64Url: Buffer.from(Uint8Array.from({ length: 32 }, (_, i) => i + 1)).toString("base64url"),
    urls: ["wss://relay.test/sig"],
    pairedBefore: true,
    parentSecret: null,
    pinUntilS: null,
    name: "Nursery",
    lastUsedDay: 20_000,
  };

  function logged(): string {
    const spies = [vi.spyOn(console, "log"), vi.spyOn(console, "warn"), vi.spyOn(console, "error")];
    return JSON.stringify(spies.flatMap((spy) => spy.mock.calls));
  }

  // spec: web-client/unreadable-store-failure
  it("a store the adapter found unreadable and deleted gives off, no row and no dialog", async () => {
    const store = new FakeRememberStore();
    store.record = seeded;
    // The adapter deletes the store itself on a definite failure and answers "no record".
    store.load = () => {
      store.calls.push("load");
      store.record = null;
      return Promise.resolve(null);
    };
    const t = await started(store);
    expectNoRow(t, "off");
    expect(get(t.controller.app).parentConnections).toHaveLength(0);
  });

  // spec: web-client/transient-read-error-keeps-the-data-failure
  it("a transient read error gives unavailable, no row, no delete and nothing in the console", async () => {
    const store = new FakeRememberStore();
    store.record = seeded;
    store.load = () => Promise.reject(new DOMException("disk busy", "UnknownError"));
    const t = await started(store);
    expectNoRow(t, "unavailable");
    expect(store.calls).not.toContain("remove");
    expect(store.record).not.toBeNull();
    const output = logged();
    expect(output.includes(seeded.pskB64Url)).toBe(false);
    expect(output.includes("Nursery")).toBe(false);
  });

  // A start-up step that never settles must not keep the page from mounting (safety relevant).
  it.each(["acquire", "load"] as const)(
    "a restore that hangs in %s is given up after the bound: unavailable, data kept, late result ignored",
    async (step) => {
      const store = new FakeRememberStore();
      store.record = seeded;
      let release: () => void = () => undefined;
      const stuck = new Promise<never>((_, reject) => {
        release = () => reject(new Error("late"));
      });
      store[step] = () => stuck;
      const t = setup({ rememberStore: store });
      let settled = false;
      void t.controller.restored.then(() => {
        settled = true;
      });
      await flush();
      expect(settled).toBe(false);

      t.time.advance(3000);
      await flush();
      expect(settled).toBe(true);
      expectNoRow(t, "unavailable");

      release();
      await flush();
      expectNoRow(t, "unavailable");
      expect(store.calls).not.toContain("remove");
      expect(store.record).not.toBeNull();
    },
  );

  // A reload frees the lock at once, not some time after unload (the next page would see "other tab").
  it("the page hiding releases the lock, and a bfcache return takes it again", async () => {
    const store = new FakeRememberStore();
    store.record = seeded;
    const t = await started(store);
    const page = pageEvents(t);
    expect(get(t.controller.settings).rememberBrowser).toBe("on");

    page.hide();
    expect(store.calls).toContain("release");
    store.calls.length = 0;

    page.show();
    await flush();
    expect(store.calls).toEqual(["acquire"]);
    expect(get(t.controller.settings).rememberBrowser).toBe("on");
  });

  it("a bfcache return that finds the lock taken shows the other-tab hint and writes nothing", async () => {
    const store = new FakeRememberStore();
    store.record = seeded;
    const t = await started(store);
    const page = pageEvents(t);
    page.hide();
    store.lock = "other_tab";
    page.show();
    await flush();
    expect(get(t.controller.settings).rememberBrowser).toBe("other_tab");
    t.controller.renameConnection("parent", "web", "Other");
    await flush();
    expect(store.calls).not.toContain("save");
  });

  it("a switch turned on while the start-up restore is pending stays on and is written", async () => {
    const store = new FakeRememberStore();
    let answer: (exists: boolean) => void = () => {};
    store.existsOnce = new Promise((resolve) => (answer = resolve));
    const t = setup({ rememberStore: store });
    await flush();
    t.controller.setRememberBrowser(true);
    await flush();
    answer(false);
    await flush();
    await pairedParent(t);
    await flush();

    expect(get(t.controller.settings).rememberBrowser).toBe("on");
    expect(store.saved.length).toBeGreaterThan(0);
  });
});
