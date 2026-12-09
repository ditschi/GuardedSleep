import type { InviteMailbox } from "@guardedsleep/core-wasm";
import { get } from "svelte/store";
import { describe, expect, it, vi } from "vitest";
import { FakeWebSocket } from "../../test/fake-websocket";
import { WebController } from "./web-controller";
import {
  RELAY_MAILBOX,
  SECRET,
  emit,
  emitStatus,
  everythingVisible,
  flush,
  nextRunMailboxes,
  pairedParent,
  realCore,
  restartMonitoring,
  setup,
  startBabyPairing,
  submitInvite,
} from "../../test/controller-fixtures";

describe("WebController: the parent pin", () => {
  it("parent: the config carries the (empty) device name; both configs carry the relay mailboxes", async () => {
    const parent = setup();
    await pairedParent(parent);
    expect(parent.core.configs[0]).toMatchObject({
      // The browser sends the user's own name only: empty until the user sets one (8c).
      device_name: "",
      allow_dev_loopback: false,
    });
    expect(parent.core.configs[0]?.mailboxes).toEqual([RELAY_MAILBOX]);
    expect(parent.core.configs[0]?.pinned_parent).toBeUndefined();

    const baby = setup();
    await startBabyPairing(baby);
    expect(baby.core.configs[0]?.mailboxes).toEqual([RELAY_MAILBOX]);
    expect(baby.core.configs[0]?.device_name).toBe("");
  });

  it("the pinned secret is kept in memory and handed back to the next run", async () => {
    const t = setup();
    await pairedParent(t);
    // The event can come after the `connected` status ...
    t.core.script = () => [emit({ type: "parent_pinned", secret: SECRET })];
    t.time.advance(250);
    await restartMonitoring(t);
    expect(t.core.configs[1]?.pinned_parent).toBe(SECRET);
    expect(t.core.configs[1]).toMatchObject({ paired_before: true });
  });

  it("... or before it, while the pairing is still pending", async () => {
    const t = setup();
    t.controller.chooseRole("parent");
    const psk = Uint8Array.from({ length: 32 }, (_, i) => i + 1);
    const invite = realCore.buildInvite(psk, [RELAY_MAILBOX], t.time.wallMs() / 1000 + 300);
    if (!invite.ok) throw new Error("invite");
    t.core.script = (input) =>
      input.type === "tick"
        ? [emit({ type: "parent_pinned", secret: SECRET }), emitStatus({ state: "connected" })]
        : [];
    t.controller.submitPairingCode(invite.text);
    await flush();
    t.time.advance(250);
    expect(get(t.controller.pairing)?.phase).toBe("paired");
    t.core.script = () => [];
    await restartMonitoring(t);
    expect(t.core.configs[1]?.pinned_parent).toBe(SECRET);
  });

  it("the first-pairing window is the invite expiry, then what the core reports", async () => {
    const t = setup();
    await pairedParent(t);
    // The window of the parsed invite goes to the core of the pairing run ...
    expect(t.core.configs[0]?.pin_window_until_s).toBe(Math.floor(t.time.wallMs() / 1000) + 300);
    // ... and the last `window_until_s` of the core to the next run (null: acknowledged).
    t.core.script = () => [emit({ type: "parent_pinned", secret: SECRET, window_until_s: 1_234 })];
    t.time.advance(250);
    await restartMonitoring(t);
    expect(t.core.configs[1]?.pin_window_until_s).toBe(1_234);
    t.core.script = () => [emit({ type: "parent_pinned", secret: SECRET })];
    t.time.advance(250);
    await restartMonitoring(t);
    expect(t.core.configs[2]?.pin_window_until_s).toBeUndefined();
  });

  it("the baby counts the pairing as complete at the pin, not at the connection", async () => {
    const t = setup();
    await startBabyPairing(t);
    expect(t.core.configs[0]?.pin_window_until_s).toBe(Math.floor(t.time.wallMs() / 1000) + 300);
    t.core.script = (input) => (input.type === "tick" ? [emitStatus({ state: "connected" })] : []);
    t.time.advance(250);
    expect(get(t.controller.pairing)?.phase).not.toBe("paired");
    t.core.script = (input) =>
      input.type === "tick" ? [emit({ type: "parent_pinned", secret: SECRET })] : [];
    t.time.advance(250);
    expect(get(t.controller.pairing)?.phase).toBe("paired");
  });

  it("a new pairing starts without the old secret, and forgetting drops it", async () => {
    const t = setup();
    await pairedParent(t);
    t.core.script = () => [emit({ type: "parent_pinned", secret: SECRET })];
    t.time.advance(250);
    t.controller.forgetPairing();
    t.time.advance(600);
    await flush();
    t.controller.chooseRole("parent");
    await pairedParent(t);
    expect(t.core.configs[1]?.pinned_parent).toBeUndefined();
  });

  it("the secret never reaches a store, a socket URL or the storage", async () => {
    const setItem = vi.spyOn(Storage.prototype, "setItem");
    const t = setup();
    await pairedParent(t);
    t.core.script = () => [emit({ type: "parent_pinned", secret: SECRET })];
    t.time.advance(250);
    const everything = everythingVisible(t).join("\n");
    expect(everything).not.toContain(SECRET);
    expect(setItem).not.toHaveBeenCalled();
    setItem.mockRestore();
  });

  it("a mailbox update from the baby replaces the relay list of the next run", async () => {
    const t = setup();
    await pairedParent(t);
    const next = [{ kind: "relay", url: "wss://new-relay.test/sig" } as const];
    expect(await nextRunMailboxes(t, [...next])).toEqual(next);
  });

  it("baby: the parent's name shows while connected; warnings and hints reach the store", async () => {
    const t = setup();
    await startBabyPairing(t);
    t.core.script = () => [
      emit({ type: "parent_connected", name: "Pixel 8" }),
      emit({ type: "hint", key: "clock_skew", active: true }),
      emit({ type: "security_warning", key: "unknown_parent_attempt" }),
      emitStatus({ state: "connected" }),
    ];
    t.time.advance(250);
    expect(get(t.controller.baby)).toMatchObject({
      parentName: "Pixel 8",
      securityWarning: true,
    });
    expect(get(t.controller.baby).link.hints).toEqual(["clock_skew"]);
    t.core.script = () => [
      emit({ type: "hint", key: "clock_skew", active: false }),
      emitStatus({ state: "reconnecting" }),
    ];
    t.time.advance(250);
    expect(get(t.controller.baby).parentName).toBeNull();
    expect(get(t.controller.baby).link.hints).toEqual([]);
  });

  it("parent: calm hints reach the link state, unknown keys are ignored", async () => {
    const t = setup();
    await pairedParent(t);
    t.core.script = () => [
      emit({ type: "hint", key: "recovery_path_unavailable", active: true }),
      emit({ type: "hint", key: "something_new", active: true }),
    ];
    t.time.advance(250);
    expect(get(t.controller.parent).link.hints).toEqual(["recovery_path_unavailable"]);
    expect(get(t.controller.parent).securityWarning).toBe(false);
  });
});

describe("WebController: mailbox set", () => {
  const RELAY_B: InviteMailbox = { kind: "relay", url: "wss://relay-b.example" };

  it("baby: the invite and the config name the configured relay", async () => {
    const t = setup();
    await startBabyPairing(t);
    expect(t.core.configs[0]?.mailboxes).toEqual([RELAY_MAILBOX]);
    const code = get(t.controller.pairing)?.codePayload ?? "";
    const parsed = realCore.parseInvite(code, 1);
    if (!parsed.ok) throw new Error("the baby's own invite parses");
    expect(parsed.invite.mailboxes).toEqual([RELAY_MAILBOX]);
  });

  it("parent: a mailbox update replaces the relay mailboxes of the next run", async () => {
    const t = setup();
    t.core.script = (input) => (input.type === "start" ? [emitStatus({ state: "connected" })] : []);
    await submitInvite(t, { fill: 5, mailboxes: [RELAY_MAILBOX] });
    t.time.advance(250);
    expect(await nextRunMailboxes(t, [RELAY_B])).toEqual([RELAY_B]);
  });
});
