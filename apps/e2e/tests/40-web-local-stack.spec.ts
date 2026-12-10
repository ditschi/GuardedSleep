import { expect, test, type Page } from "@playwright/test";
import { sharedCoturn } from "./utils/coturn";
import { expectBabyConnected, withDual } from "./utils/dual-test";
import { startRelayServer } from "./utils/relay-server";
import { rtcTrackerStub } from "./utils/rtc";
import { copyPairingCode, expectConnected, pasteCode, useE2eSignaling } from "./utils/web";

/**
 * Task 6.3 of alpha-connection-model: the connection model on the local stack, no public server.
 * What the other specs already cover is not repeated here: two contexts pairing through the local
 * server (20-web-pairing.spec.ts with utils/dual-context.ts and dual-test.ts) and "only listed
 * origins connect" (28-web-csp.spec.ts). This file adds a second local relay that drops during
 * setup, and the server's `ice_servers` reaching both devices with a forced-relay run through the
 * E2E coturn.
 */

type Invite = { v: number; k: string; m: string[]; x: number };

// spec: signaling-mailboxes/one-relay-goes-down-during-setup
test("a mailbox drop during setup still verifies with a second local relay", async () => {
  const relay = await startRelayServer();
  try {
    await withDual({ timeoutMs: 150_000 }, async (dual) => {
      // The baby device knows the default dev server and, entered in Advanced settings, the second
      // relay: the invite carries both.
      const defaultUrl = process.env.E2E_SIGNALING_URL ?? "wss://localhost:18788";
      await useE2eSignaling(dual.babyPage, defaultUrl);
      await addRelay(dual.babyPage, relay.wssUrl);
      await dual.babyPage.getByTestId("role_baby").click();
      const code = await copyPairingCode(dual.babyPage);
      const invite = JSON.parse(code) as Invite;
      expect(invite.m.length, "the invite names both relays").toBeGreaterThanOrEqual(2);

      // The default relay drops for the parent: every socket to it is closed at once and keeps
      // failing, so the whole setup runs through the second relay alone.
      const defaultPort = new URL(process.env.E2E_SIGNALING_URL ?? "wss://localhost:18788").port;
      let dropped = 0;
      await dual.parent.routeWebSocket(new RegExp(`^wss://localhost:${defaultPort}/`), (ws) => {
        dropped += 1;
        void ws.close({ code: 1011, reason: "relay down" });
      });

      await pasteCode(dual.parentPage, code);
      await expectConnected(dual);
      expect(dropped, "the parent really tried and lost the default relay").toBeGreaterThan(0);
    });
  } finally {
    relay.stop();
  }
});

/** Baby device: adds one more own relay in the settings (Advanced opens behind its warning). */
async function addRelay(page: Page, url: string): Promise<void> {
  await page.getByTestId("settings_gear").click();
  await page.getByTestId("settings_row_advanced").click();
  await page.getByTestId("advanced_warning_continue").click();
  await page.getByTestId("settings_url_input").fill(url);
  await page.getByTestId("settings_url_add").click();
  await page.getByTestId("settings_back").click();
  await page.getByTestId("settings_back").click();
}

/** Test-only: every peer connection of the page is relay-only and its configuration is recorded. */
const forceRelayStub = (): void => {
  const configs: RTCConfiguration[] = [];
  (window as unknown as { __configs: RTCConfiguration[] }).__configs = configs;
  const Previous = window.RTCPeerConnection;
  class ForcedRelay extends Previous {
    constructor(configuration?: RTCConfiguration) {
      const forced: RTCConfiguration = { ...configuration, iceTransportPolicy: "relay" };
      configs.push(JSON.parse(JSON.stringify(forced)) as RTCConfiguration);
      super(forced);
    }
  }
  window.RTCPeerConnection = ForcedRelay;
};

/** The TURN entries the page handed to its peer connections. */
async function turnEntries(page: Page): Promise<RTCIceServer[]> {
  return page.evaluate(() => {
    const configs = (window as unknown as { __configs: RTCConfiguration[] }).__configs;
    return configs.flatMap((c) =>
      (c.iceServers ?? []).filter((s) =>
        [s.urls].flat().some((u) => u.startsWith("turn:") || u.startsWith("turns:")),
      ),
    );
  });
}

/** The type of the local candidate of the live connection's selected pair ("relay", "host", ...). */
async function selectedLocalCandidateType(page: Page): Promise<string | undefined> {
  return page.evaluate(async () => {
    const { pcs } = (window as unknown as { __rtc: { pcs: RTCPeerConnection[] } }).__rtc;
    const live = pcs.filter((pc) => pc.connectionState === "connected").at(-1);
    if (!live) return undefined;
    const stats = await live.getStats();
    const transport = [...stats.values()].find(
      (r) => r.type === "transport" && r.selectedCandidatePairId,
    );
    const pair = transport ? stats.get(transport.selectedCandidatePairId) : undefined;
    return pair ? stats.get(pair.localCandidateId)?.candidateType : undefined;
  });
}

/** The global setup starts the E2E coturn: skip without it, but fail under `GS_STRICT=1` (CI). */
function requireCoturn(): NonNullable<ReturnType<typeof sharedCoturn>> {
  const coturn = sharedCoturn();
  if (coturn) return coturn;
  if (process.env.GS_STRICT === "1") {
    throw new Error("GS_STRICT=1: the E2E coturn did not start (docker missing?)");
  }
  test.skip(true, "SKIPPED: the E2E coturn needs docker (a SKIPPED is not a pass)");
  throw new Error("unreachable: test.skip ends the test");
}

/** The page got the server's TURN entry with REST credentials and its live pair runs over it. */
async function expectRelayedThrough(page: Page, turnUrl: string): Promise<void> {
  const entries = await turnEntries(page);
  expect(entries.length, "a turn: entry reached the peer connection").toBeGreaterThan(0);
  for (const entry of entries) {
    expect([entry.urls].flat()).toContain(turnUrl);
    expect(entry.username, "a REST username from the server").toMatch(/^\d+/);
    expect(entry.credential, "a credential from the server").toBeTruthy();
  }
  await expect.poll(() => selectedLocalCandidateType(page), { timeout: 30_000 }).toBe("relay");
}

test("the server's ice_servers reach both contexts and a forced-relay run connects through the E2E coturn", async () => {
  const coturn = requireCoturn();
  let relay: Awaited<ReturnType<typeof startRelayServer>> | undefined;
  try {
    // `PUBLIC_HOST` must equal the TURN host: clients drop a set whose host is not the relay's.
    relay = await startRelayServer({
      PUBLIC_HOST: "localhost",
      TURN_URLS: `turn:localhost:${coturn.port}`,
      TURN_SECRET: coturn.secret,
      TURN_TTL_S: "600",
    });
    const relayPort = new URL(relay.wssUrl).port;
    await withDual(
      { timeoutMs: 180_000, stubs: [rtcTrackerStub, forceRelayStub] },
      async (dual) => {
        await useE2eSignaling(dual.babyPage, relay!.wssUrl);
        await dual.babyPage.getByTestId("role_baby").click();
        const invite = JSON.parse(await copyPairingCode(dual.babyPage)) as Invite;
        // The parent takes only this relay from the code; the baby is on it too.
        const onlyThisRelay = invite.m.filter((m) => m.includes(`:${relayPort}`));
        expect(onlyThisRelay.length, "the invite names the TURN relay").toBe(1);
        await pasteCode(dual.parentPage, JSON.stringify({ ...invite, m: onlyThisRelay }));
        await expectConnected(dual);
        await expectBabyConnected(dual.babyPage);

        for (const page of [dual.babyPage, dual.parentPage]) {
          await expectRelayedThrough(page, `turn:localhost:${coturn.port}`);
        }
      },
    );
  } catch (error) {
    console.log(coturn.logs().slice(-3000));
    throw error;
  } finally {
    relay?.stop();
  }
});
