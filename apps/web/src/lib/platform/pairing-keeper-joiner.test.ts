import { writable, get } from "svelte/store";
import { describe, expect, it, vi } from "vitest";
import type { PairingState } from "../contract";
import { PairingKeeper } from "./pairing-keeper";
import { newPendingPairing, type Run } from "./run-state";

function setup() {
  const pairingStore = writable<PairingState | null>(null);
  const endPendingRun = vi.fn();
  const keeper = new PairingKeeper({ pairingStore, setApp: vi.fn(), endPendingRun });
  const run: Run = {
    id: 1,
    role: "parent",
    monitoring: false,
    driver: null,
    pending: newPendingPairing({
      pskB64Url: "k",
      urls: [],
      startedAt: 0,
      expiresAtElapsedMs: null,
      parentSecret: null,
      pinUntilS: null,
    }),
  };
  return { keeper, run, pairingStore, endPendingRun };
}

describe("joining device pairing keeper", () => {
  it("publishes the check code while connecting", () => {
    // spec: parent-invite/check-code-at-scan-time
    // spec: parent-invite/friend-joins-in-the-browser
    const t = setup();
    t.keeper.showCheckCode(t.run, "4821");
    expect(get(t.pairingStore)).toMatchObject({ phase: "connecting", checkCode: "4821" });
  });

  it("fails with 'not accepted', ends the run and keeps nothing", () => {
    // spec: parent-invite/not-this-device
    // spec: parent-invite/friend-joins-in-the-browser
    const t = setup();
    t.keeper.showCheckCode(t.run, "4821");
    t.keeper.inviteDeclined(t.run);
    expect(get(t.pairingStore)).toMatchObject({
      phase: "failed",
      error: "not_accepted",
      checkCode: null,
    });
    expect(t.endPendingRun).toHaveBeenCalledWith(t.run);
    expect(t.keeper.stored).toBeNull();
  });
});
