import { chromium, expect, test } from "@playwright/test";
import { startProdServer, TEST_HOST_RESOLVER_RULES, type ProdServer } from "./utils/prod-server";

/**
 * Bundled typefaces (`ui-appearance` "Bundled typeface"): Bricolage Grotesque and Atkinson
 * Hyperlegible Next are served from the web client's own origin and no request for them, or for
 * anything else, leaves the origin. The production build is served by
 * `guardedsleep-server --serve-web`, as in local PC mode.
 */

let prod: ProdServer;
test.beforeAll(async () => {
  test.setTimeout(300_000);
  prod = await startProdServer();
});
test.afterAll(() => prod?.stop());

// spec: ui-appearance/web-client-offline
test("both typefaces load from the own origin and no request goes elsewhere", async () => {
  // Names other than the local server do not resolve, so a stray request fails loudly in CI too.
  // Chromium flag: https://chromium.googlesource.com/chromium/src/+/HEAD/net/dns/README.md
  const browser = await chromium.launch({
    headless: true,
    args: [`--host-resolver-rules=${TEST_HOST_RESOLVER_RULES}`, "--no-sandbox"],
  });
  try {
    const context = await browser.newContext({ baseURL: prod.baseUrl, ignoreHTTPSErrors: true });
    const page = await context.newPage();
    const origin = new URL(prod.baseUrl).origin;
    const requested: string[] = [];
    page.on("request", (request) => requested.push(request.url()));

    await page.goto("/");
    await expect(page.getByTestId("role_title")).toBeVisible();
    // Fonts load on first use of a face; load both and count the faces (`fonts.check` is also true
    // for a family nobody declared).
    const loaded = await page.evaluate(async () => [
      (await document.fonts.load('700 24px "Bricolage Grotesque"')).length,
      (await document.fonts.load('400 16px "Atkinson Hyperlegible Next"')).length,
    ]);
    expect(loaded).toEqual([1, 1]);
    // spec: ui-appearance/headline-and-running-text
    await expect(page.getByTestId("role_title")).toHaveCSS("font-family", /^"Bricolage Grotesque"/);
    await expect(page.locator("body")).toHaveCSS("font-family", /^"Atkinson Hyperlegible Next"/);

    const fonts = requested.filter((url) => /\.woff2?(\?|$)/.test(url));
    expect(fonts.length).toBeGreaterThanOrEqual(2);
    for (const url of fonts) expect(new URL(url).origin).toBe(origin);
    const foreign = requested
      .filter((url) => url.startsWith("http"))
      .filter((url) => new URL(url).origin !== origin);
    expect(foreign).toEqual([]);
    expect(requested.join("\n")).not.toMatch(/fonts\.(googleapis|gstatic)\.com/);
  } finally {
    await browser.close();
  }
});
