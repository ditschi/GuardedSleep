import { get } from "svelte/store";
import { describe, expect, it } from "vitest";
import { RELAY_MAILBOX, flush, realCore, setup } from "../../test/controller-fixtures";

// Task 6.2 of `alpha-connection-model`: what the web controller hands the screens about the
// project server (`SettingsState.projectServer`) and about a peer that still announces it
// (`AppState.onlyLocalPeerHint`).

const PROJECT = "wss://gs.project.test/signaling";
const INFO = {
  operator: "GuardedSleep project",
  country: "DE",
  privacyPolicy: "https://example.test/privacy",
  imprint: "https://example.test/imprint",
};
const projectServer = { mailboxUrl: PROJECT, host: "gs.project.test", enabled: true, info: INFO };

async function parentReceives(
  t: ReturnType<typeof setup>,
  mailboxes: Array<{ kind: "relay" | "lan"; url: string }>,
): Promise<void> {
  t.controller.chooseRole("parent");
  const invite = realCore.buildInvite(new Uint8Array(32).fill(8), mailboxes, 1e10);
  if (!invite.ok) throw new Error("invite");
  t.controller.submitPairingCode(invite.text);
  await flush();
}

describe("WebController: project server details for the screens", () => {
  it("hands the operator details over when the build uses the project server", () => {
    const t = setup({ projectServer });
    expect((get(t.controller.settings) as Record<string, unknown>).projectServer).toEqual(INFO);
  });

  it("keeps them while 'Only same Wi-Fi or my own server' is on (the screen says it is off)", () => {
    const t = setup({ projectServer });
    t.controller.updateSettings((s) => ({ ...s, onlyLocal: true }));
    expect((get(t.controller.settings) as Record<string, unknown>).projectServer).toEqual(INFO);
  });

  it("is null when the build does not enable it, or has none", () => {
    for (const options of [{ projectServer: { ...projectServer, enabled: false } }, {}]) {
      const t = setup(options);
      expect((get(t.controller.settings) as Record<string, unknown>).projectServer).toBeNull();
    }
  });
});

describe("WebController: a peer that still announces the project server", () => {
  const flag = (t: ReturnType<typeof setup>): unknown =>
    (get(t.controller.app) as Record<string, unknown>).onlyLocalPeerHint;

  it("raises the hint when the switch is on and the invite named the project server", async () => {
    const t = setup({ projectServer });
    t.controller.updateSettings((s) => ({ ...s, onlyLocal: true }));
    await parentReceives(t, [{ kind: "relay", url: PROJECT }, RELAY_MAILBOX]);
    expect(flag(t)).toBe(true);
  });

  it("does not raise it when the invite never named the project server", async () => {
    const t = setup({ projectServer });
    t.controller.updateSettings((s) => ({ ...s, onlyLocal: true }));
    await parentReceives(t, [RELAY_MAILBOX]);
    expect(flag(t)).toBe(false);
  });

  it("does not raise it while the switch is off (the project server is used)", async () => {
    const t = setup({ projectServer });
    await parentReceives(t, [{ kind: "relay", url: PROJECT }, RELAY_MAILBOX]);
    expect(flag(t)).toBe(false);
  });
});
