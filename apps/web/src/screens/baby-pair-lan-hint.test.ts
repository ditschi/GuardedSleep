import { render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it } from "vitest";
import App from "../App.svelte";
import { makePairingState } from "../lib/contract";
import { createFakeController } from "../lib/contract/fake-controller";
import { elapsedAt } from "../lib/time";

const INVITE = JSON.stringify({ v: 4, k: "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA" });

function openBabyPair(options: { localMode: boolean; lanInInvite: boolean }) {
  const controller = createFakeController();
  Object.assign(controller, { localMode: options.localMode });
  window.history.replaceState(null, "", "/baby/pair");
  render(App, { controller });
  controller.pairing.set(
    makePairingState("showing_code", {
      codePayload: INVITE,
      expiresAtElapsedMs: elapsedAt(Date.now() + 272_000),
      lanInInvite: options.lanInInvite,
    }),
  );
}

describe("baby pairing screen: honest offline copy (local PC mode)", () => {
  afterEach(() => window.history.replaceState(null, "", "/"));

  // spec: offline-lan/pairing-with-a-pc-on-the-lan
  it("a code with a LAN address says it also works without internet on the same Wi-Fi", async () => {
    openBabyPair({ localMode: true, lanInInvite: true });
    const hint = await screen.findByTestId("baby_pair_lan_hint");
    expect(hint).toHaveAttribute("data-lan", "in_invite");
    expect(hint).toHaveTextContent(/same Wi-Fi/);
    expect(hint).toHaveTextContent(/without internet/);
  });

  it("a code without one says it works over the internet only", async () => {
    openBabyPair({ localMode: true, lanInInvite: false });
    const hint = await screen.findByTestId("baby_pair_lan_hint");
    expect(hint).toHaveAttribute("data-lan", "none");
    expect(hint).toHaveTextContent(/only over the internet/);
  });

  it("outside local mode there is no such hint", async () => {
    openBabyPair({ localMode: false, lanInInvite: false });
    await screen.findByTestId("baby_pair_qr");
    expect(screen.queryByTestId("baby_pair_lan_hint")).toBeNull();
  });
});
