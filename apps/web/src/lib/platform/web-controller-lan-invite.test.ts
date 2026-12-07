import { get } from "svelte/store";
import { describe, expect, it } from "vitest";
import { flush, realCore, setup, startBabyPairing } from "../../test/controller-fixtures";

/** The invite a baby device shows, parsed again by the real core. */
function shownInvite(t: ReturnType<typeof setup>) {
  const payload = get(t.controller.pairing)?.codePayload;
  if (!payload) throw new Error("no code is shown");
  const parsed = realCore.parseInvite(payload, t.time.wallMs() / 1000);
  if (!parsed.ok) throw new Error("the shown invite does not parse");
  return parsed.invite;
}

describe("WebController: the LAN address in the invite (offline-lan, local PC mode)", () => {
  // spec: offline-lan/pairing-with-a-pc-on-the-lan
  it("local mode: the invite carries the address the local binary reports, next to the internet mailbox", async () => {
    const t = setup({
      localMode: true,
      lanAddress: () => Promise.resolve({ host: "192.168.1.20", port: 8787 }),
    });
    await startBabyPairing(t);
    expect(get(t.controller.pairing)?.phase).toBe("showing_code");
    expect(shownInvite(t).mailboxes).toEqual(
      expect.arrayContaining([{ kind: "lan", url: "ws://192.168.1.20:8787" }]),
    );
    expect(shownInvite(t).mailboxes.some((m) => m.kind === "relay")).toBe(true);
    expect(get(t.controller.pairing)?.lanInInvite).toBe(true);
  });

  it("local mode without a private address: the invite has no LAN entry and says so", async () => {
    const t = setup({ localMode: true, lanAddress: () => Promise.resolve(null) });
    await startBabyPairing(t);
    expect(shownInvite(t).mailboxes.some((m) => m.kind === "lan")).toBe(false);
    expect(get(t.controller.pairing)?.lanInInvite).toBe(false);
  });

  it("local mode asks the binary again for every new invite: the address may have changed", async () => {
    let address = { host: "192.168.1.20", port: 8787 };
    const t = setup({ localMode: true, lanAddress: () => Promise.resolve(address) });
    await startBabyPairing(t);
    address = { host: "192.168.1.31", port: 8787 };
    t.controller.refreshPairingCode();
    await flush();
    const lan = shownInvite(t).mailboxes.filter((m) => m.kind === "lan");
    expect(lan).toEqual([{ kind: "lan", url: "ws://192.168.1.31:8787" }]);
  });

  it("outside local mode the page never asks for an address and the invite has no LAN entry", async () => {
    let asked = 0;
    const t = setup({
      lanAddress: () => {
        asked++;
        return Promise.resolve({ host: "192.168.1.20", port: 8787 });
      },
    });
    await startBabyPairing(t);
    expect(asked).toBe(0);
    expect(shownInvite(t).mailboxes.some((m) => m.kind === "lan")).toBe(false);
    expect(get(t.controller.pairing)?.lanInInvite).toBe(false);
  });
});
