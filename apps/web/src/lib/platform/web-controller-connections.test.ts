import { get } from "svelte/store";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  SECRET,
  emit,
  flush,
  pairedParent,
  setup,
  startBabyPairing,
  type Setup,
} from "../../test/controller-fixtures";

// The connection row in the browser (`manage-saved-connections` 8c): the one in-memory pairing is
// shown as one connection of the session role, renamed and forgotten like on Android, and its
// name and the name of this device never reach browser storage. spec: web-client/*

/** The id of the one in-memory pairing: the web has no list, so it is a constant. */
const ID = "web";

const connections = (t: Setup) => get(t.controller.app).connections;

describe("WebController: the connection row", () => {
  // spec: web-client/rename-in-the-browser
  it("shows a paired parent's one connection, unnamed, selected and used today", async () => {
    const t = setup();
    await pairedParent(t);
    const app = get(t.controller.app);
    expect(app.connections).toHaveLength(1);
    expect(app.connections[0]).toMatchObject({
      id: ID,
      name: null,
      selected: true,
      lastUsedDay: app.todayEpochDay,
    });
    expect(app.parentConnections).toEqual(app.connections);
    expect(app.babyConnections).toEqual([]);
    expect(app.connectionCaps).toEqual({ parent: 1, baby: 1 });
  });

  it("shows nothing before a pairing and nothing after forgetting it", async () => {
    const t = setup();
    expect(connections(t)).toEqual([]);
    await pairedParent(t);
    t.controller.stopMonitoring();
    t.controller.forgetConnection("parent", ID);
    expect(connections(t)).toEqual([]);
    expect(get(t.controller.app).parentConnections).toEqual([]);
  });

  // spec: web-client/rename-in-the-browser
  it("renames the connection in memory and trims the name", async () => {
    const t = setup();
    await pairedParent(t);
    expect(t.controller.renameConnection("parent", ID, "  Grandma's ")).toBe(true);
    expect(connections(t)[0]?.name).toBe("Grandma's");
    expect(get(t.controller.app).parentConnections[0]?.name).toBe("Grandma's");
    expect(get(t.controller.app).peerName).toBe("Grandma's");
  });

  it("refuses an empty, a too long or an unknown-id name and keeps the old one", async () => {
    const t = setup();
    await pairedParent(t);
    expect(t.controller.renameConnection("parent", ID, "Grandma's")).toBe(true);
    expect(t.controller.renameConnection("parent", ID, "   ")).toBe(false);
    expect(t.controller.renameConnection("parent", ID, "x".repeat(31))).toBe(false);
    expect(t.controller.renameConnection("parent", "other", "Leo")).toBe(false);
    expect(t.controller.renameConnection("baby", ID, "Leo")).toBe(false);
    expect(connections(t)[0]?.name).toBe("Grandma's");
    // 30 code points fit, an emoji counts once.
    expect(t.controller.renameConnection("parent", ID, "😀".repeat(30))).toBe(true);
  });

  // spec: web-client/rename-while-monitoring-in-the-browser
  it("renames while monitoring without touching the link", async () => {
    const t = setup();
    await pairedParent(t);
    const configs = t.core.configs.length;
    const inputs = t.core.inputs.length;
    expect(get(t.controller.app).monitoring).toBe(true);
    expect(t.controller.renameConnection("parent", ID, "Leo's room")).toBe(true);
    await flush();
    expect(get(t.controller.app).monitoring).toBe(true);
    expect(connections(t)[0]?.name).toBe("Leo's room");
    expect(t.core.configs).toHaveLength(configs);
    expect(t.core.inputs).toHaveLength(inputs);
    expect(t.core.freed).toBe(0);
  });

  // spec: web-client/forget-in-the-browser
  it("forgets the pairing when not monitoring and starts nothing afterwards", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.stopMonitoring();
    t.time.advance(600);
    await flush();
    const configs = t.core.configs.length;
    t.controller.forgetConnection("parent", ID);
    const app = get(t.controller.app);
    expect(app.paired).toBe(false);
    expect(app.peerName).toBeNull();
    expect(app.connections).toEqual([]);
    t.controller.startMonitoring();
    await flush();
    expect(t.core.configs).toHaveLength(configs);
  });

  it("refuses to forget the connection of a running session (the guard)", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.forgetConnection("parent", ID);
    const app = get(t.controller.app);
    expect(app.monitoring).toBe(true);
    expect(app.paired).toBe(true);
    expect(app.connections).toHaveLength(1);
  });

  it("ignores a forget for an unknown id", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.stopMonitoring();
    t.controller.forgetConnection("parent", "other");
    expect(get(t.controller.app).paired).toBe(true);
  });

  it("lists a paired baby under the baby role", async () => {
    const t = setup();
    await startBabyPairing(t);
    // The baby counts the pairing as complete when it pinned the parent.
    t.core.script = () => [emit({ type: "parent_pinned", secret: SECRET })];
    t.time.advance(250);
    await flush();
    const app = get(t.controller.app);
    expect(app.connections).toHaveLength(1);
    expect(app.babyConnections).toEqual(app.connections);
    expect(app.parentConnections).toEqual([]);
    expect(t.controller.renameConnection("baby", ID, "Mum")).toBe(true);
    expect(get(t.controller.app).babyConnections[0]?.name).toBe("Mum");
  });
});

describe("WebController: today for the last used line", () => {
  beforeEach(() => {
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(new Date(2026, 11, 9, 23, 58));
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it("moves to the next day when the page stays open past midnight", async () => {
    const t = setup();
    await pairedParent(t);
    const before = get(t.controller.app).todayEpochDay;
    vi.setSystemTime(new Date(2026, 11, 10, 0, 5));
    t.controller.renameConnection("parent", ID, "Leo");
    expect(get(t.controller.app).todayEpochDay).toBe(before + 1);
    // The row was last used before midnight: it reads "yesterday" now.
    expect(connections(t)[0]?.lastUsedDay).toBe(before);
  });
});

describe("WebController: name of this device", () => {
  // spec: web-client/browser-parent-without-a-name
  it("is empty by default and the parent's first verification carries no name", async () => {
    const t = setup();
    expect(get(t.controller.settings).deviceName).toBe("");
    await pairedParent(t);
    expect(t.core.configs[0]?.device_name ?? "").toBe("");
  });

  it("is empty by default and the baby sends no name either", async () => {
    const t = setup();
    await startBabyPairing(t);
    expect(t.core.configs[0]?.device_name ?? "").toBe("");
  });

  it("is sent by both roles once the user set it", async () => {
    const parent = setup();
    parent.controller.updateSettings((s) => ({ ...s, deviceName: "Mum" }));
    await pairedParent(parent);
    expect(parent.core.configs[0]?.device_name).toBe("Mum");

    const baby = setup();
    baby.controller.updateSettings((s) => ({ ...s, deviceName: "Nursery" }));
    await startBabyPairing(baby);
    expect(baby.core.configs[0]?.device_name).toBe("Nursery");
  });
});

describe("WebController: names stay in memory", () => {
  let setItem: ReturnType<typeof vi.spyOn>;
  beforeEach(() => {
    window.localStorage.clear();
    window.sessionStorage.clear();
    setItem = vi.spyOn(Storage.prototype, "setItem");
  });
  afterEach(() => {
    setItem.mockRestore();
  });

  // spec: web-client/rename-in-the-browser
  it("writes neither the connection name nor the device name to any browser storage", async () => {
    const t = setup();
    t.controller.updateSettings((s) => ({ ...s, deviceName: "Zebra-device-name" }));
    await pairedParent(t);
    t.controller.renameConnection("parent", ID, "Zebra-connection-name");
    const stored = [
      ...Object.entries(window.localStorage).flat(),
      ...Object.entries(window.sessionStorage).flat(),
      ...setItem.mock.calls.flat().map(String),
    ].join("\n");
    expect(stored).not.toContain("Zebra-device-name");
    expect(stored).not.toContain("Zebra-connection-name");
    // The settings the page does keep (theme, night mode) never hold the name.
    expect(JSON.stringify(window.localStorage)).not.toContain("Zebra");
  });
});
