import { chromium, expect, test } from "@playwright/test";
import { startLocalServer, type LocalServer } from "./utils/local-server";
import { CLIPBOARD_PERMISSIONS, copyPairingCode } from "./utils/web";

/**
 * Task 3.2 of `add-offline-lan`: the web client of the local binary adds the address the binary
 * reports (`GET /lan`, behind the per-run page token cookie) as a `lan` mailbox to its invite and
 * says honestly what that means. The sandbox that runs this may have no private default-route
 * address (the binary then answers 404): the spec checks that the page and the binary agree,
 * whichever case it is. Selection by test id only.
 */

let local: LocalServer;
test.beforeAll(async () => {
  test.setTimeout(300_000);
  local = await startLocalServer();
});
test.afterAll(() => local?.stop());

// spec: offline-lan/laptop-as-baby-unit
test("the invite of a PC baby carries the LAN address the local binary reports", async () => {
  const browser = await chromium.launch({
    headless: true,
    args: ["--use-fake-device-for-media-stream", "--use-fake-ui-for-media-stream", "--no-sandbox"],
  });
  try {
    const context = await browser.newContext({
      baseURL: local.baseUrl,
      permissions: CLIPBOARD_PERMISSIONS,
    });
    const page = await context.newPage();
    await page.goto("/");
    await page.getByTestId("role_baby").click();
    const code = await copyPairingCode(page);

    // The page's own cookie (claimed by the first navigation) is the context's; ask the binary
    // what it reports to this page.
    const reported = await context.request.get(`${local.baseUrl}/lan`);
    const hint = page.getByTestId("baby_pair_lan_hint");
    await expect(hint).toBeVisible();
    if (reported.ok()) {
      const { host, port } = (await reported.json()) as { host: string; port: number };
      expect(code).toContain(`l:${host}:${port}`);
      await expect(hint).toHaveAttribute("data-lan", "in_invite");
      // The page also handed the pairing's admission key to the binary (`PUT /admission`), which
      // opens its LAN port lazily on the first key: a joiner is greeted with a challenge.
      // spec: offline-lan/laptop-as-baby-unit
      await expect
        .poll(() => firstFrameType(`ws://${host}:${port}`), { timeout: 15_000 })
        .toBe("challenge");
    } else {
      expect(reported.status()).toBe(404);
      expect(code).not.toContain('"l:');
      await expect(hint).toHaveAttribute("data-lan", "none");
    }
  } finally {
    await browser.close();
  }
});

/** The `type` of the first frame the LAN port sends, or null while nothing listens. */
function firstFrameType(url: string): Promise<string | null> {
  return new Promise((resolve) => {
    const socket = new WebSocket(url);
    const done = (type: string | null): void => {
      socket.close();
      resolve(type);
    };
    socket.onmessage = (event) => {
      try {
        done((JSON.parse(String(event.data)) as { type?: string }).type ?? null);
      } catch {
        done(null);
      }
    };
    socket.onerror = () => done(null);
    setTimeout(() => done(null), 3_000);
  });
}
