import { chromium, expect, test, type Page } from "@playwright/test";
import { createServer, type Server } from "node:http";
import { cspProbeStub, cspViolations, wakeLockStub } from "./utils/browser-stubs";
import { stopBaby, withDual } from "./utils/dual-test";
import { startProdServer, type ProdServer } from "./utils/prod-server";
import { copyPairingCode, expectConnected, submitPastedCode } from "./utils/web";

/**
 * Content-Security-Policy (task 7.4), against the production build served by `guardedsleep-server
 * --serve-web`: the header is there and matches the <meta> fallback, every screen runs without a
 * single violation (no inline script or style, Trusted Types, same-origin WebSocket), and
 * cross-origin script is blocked however it is injected.
 */

/** A relay origin a deployment lists (GS_CSP_CONNECT_ORIGINS); nothing is ever listed by default. */
const LISTED_HOST = "allowed-relay.example.org";
const LISTED_ORIGIN = `wss://${LISTED_HOST}`;

let prod: ProdServer;
test.beforeAll(async () => {
  test.setTimeout(300_000);
  prod = await startProdServer({ connectOrigins: [LISTED_ORIGIN] });
});
test.afterAll(() => prod?.stop());

async function expectNoViolations(pages: Page[], where: string): Promise<void> {
  for (const page of pages) expect(await cspViolations(page), where).toEqual([]);
}

/** The header, and the <meta> in the page that carries the same policy. */
async function checkHeaderAndMeta(page: Page): Promise<void> {
  const response = await page.goto("/");
  const header = response?.headers()["content-security-policy"] ?? "";
  expect(header).toContain("default-src 'self'");
  expect(header).toContain("require-trusted-types-for 'script'");
  expect(header).toContain("trusted-types guardedsleep svelte-trusted-html");
  expect(header).not.toMatch(/'unsafe-inline'|'unsafe-eval'|\*/);
  const meta = await page
    .locator('meta[http-equiv="Content-Security-Policy"]')
    .getAttribute("content");
  expect(meta).toBeTruthy();
  expect(header.replace("frame-ancestors 'none'; ", "")).toBe(meta);
  await expect(page.getByTestId("role_title")).toBeVisible();
  await expectNoViolations([page], "role screen");
}

/** The page starts a service worker under Trusted Types. */
async function expectServiceWorker(page: Page): Promise<void> {
  await expect
    .poll(() => page.evaluate(async () => (await navigator.serviceWorker.getRegistration())?.scope))
    .toBe(`${prod.baseUrl}/`);
}

/** Dialogs, sheets, the black screen and the settings screen of the paired devices. */
async function walkSheetsAndSettings(baby: Page, parent: Page): Promise<void> {
  await parent.getByTestId("alert_pause_button").click();
  await expect(parent.getByTestId("pause_banner")).toBeVisible();
  await parent.getByTestId("pause_end_button").click();
  await parent.getByTestId("parent_black_open").click();
  await parent.getByTestId("black_screen_tap").click();
  await expect(parent.getByTestId("black_screen_status")).toBeVisible();
  await parent.keyboard.press("Escape");
  await baby.getByTestId("baby_black_open").click();
  await baby.keyboard.press("Escape");
  await parent.getByTestId("tool_settings").click();
  await expect(parent.getByTestId("settings_back")).toBeVisible();
  await expectNoViolations([baby, parent], "sheets, black screen and settings");
  await parent.getByTestId("settings_back").click();
}

test("the header matches the meta fallback, and no screen violates the policy", async () => {
  const setup = { timeoutMs: 240_000, baseUrl: prod.baseUrl, stubs: [cspProbeStub, wakeLockStub] };
  await withDual(setup, async (dual) => {
    const { babyPage: baby, parentPage: parent } = dual;
    await checkHeaderAndMeta(baby);
    await expectServiceWorker(baby);

    // Pair with the default (same-origin) signaling address.
    await baby.getByTestId("role_baby").click();
    const code = await copyPairingCode(baby);
    await expectNoViolations([baby], "baby pairing screen");

    await parent.goto("/");
    await parent.getByTestId("role_parent").click();
    await expectNoViolations([parent], "parent pairing screen");
    await submitPastedCode(parent, code);
    await expectConnected(dual);
    await expectNoViolations([baby, parent], "monitoring screens");

    await walkSheetsAndSettings(baby, parent);

    // The full-screen link alarm.
    await stopBaby(baby);
    await expect(parent.getByTestId("link_alarm_title")).toBeVisible({ timeout: 30_000 });
    await expectNoViolations([baby, parent], "link alarm");
  });
});

test("connect-src allows the listed origins and blocks an unlisted one", async () => {
  test.setTimeout(120_000);
  const listed = [LISTED_HOST];
  const unlisted = "other-relay.example.org";
  expect(listed).not.toContain(unlisted);

  // Every name except the local server fails to resolve: the sockets below never reach a public
  // relay (CI makes no request to a third party), but the CSP still decides before any lookup.
  // Chromium flag: https://chromium.googlesource.com/chromium/src/+/HEAD/net/dns/README.md
  const browser = await chromium.launch({
    headless: true,
    args: ["--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1", "--no-sandbox"],
  });
  try {
    const context = await browser.newContext({ baseURL: prod.baseUrl });
    await context.addInitScript(cspProbeStub);
    const page = await context.newPage();
    // The header carries each listed origin and no blanket wss:.
    const response = await page.goto("/");
    await expect(page.getByTestId("role_title")).toBeVisible();
    const header = response?.headers()["content-security-policy"] ?? "";
    for (const host of listed) expect(header).toContain(` wss://${host}`);
    expect(header).not.toContain(unlisted);
    expect(header).not.toMatch(/ wss:[ ;]/);

    const open = (hosts: string[]) =>
      page.evaluate(
        async (urls) => {
          for (const url of urls) {
            try {
              new WebSocket(url).close();
            } catch {
              // a malformed URL, not a policy decision
            }
          }
          // The violation events fire asynchronously, right after the attempts.
          await new Promise((resolve) => setTimeout(resolve, 500));
        },
        hosts.map((h) => `wss://${h}`),
      );
    await open([listed[0] ?? "", unlisted]);
    const blocked = (await cspViolations(page))
      .filter((v) => v.directive === "connect-src")
      .map((v) => v.blocked);
    expect(blocked.some((b) => b.includes(unlisted))).toBe(true);
    expect(blocked.some((b) => b.includes(listed[0] ?? "-"))).toBe(false);
  } finally {
    await browser.close();
  }
});

/**
 * Runs in the page: tries every way to load or run foreign code and reports how each ended.
 * It is serialised into the page, so it must not use anything from this module.
 */
async function injectionAttempts(
  origin: string,
): Promise<{ outcome: Record<string, string>; pwned: boolean }> {
  const outcome: Record<string, string> = {};
  const attempt = async (name: string, run: () => unknown): Promise<void> => {
    try {
      await run();
      outcome[name] = "allowed";
    } catch (error) {
      outcome[name] = error instanceof Error ? error.name : "blocked";
    }
  };
  // 1. a script element with a cross-origin src (a Trusted Types sink).
  await attempt("script-src", () => {
    const el = document.createElement("script");
    (el as { src: string }).src = `${origin}/a.js`;
    document.head.append(el);
  });
  // 2. inline code through a script element (a Trusted Types sink).
  await attempt("script-text", () => {
    const el = document.createElement("script");
    el.textContent = "window.__pwned = true";
    document.head.append(el);
  });
  // 3. markup with a script or handler (a Trusted Types sink).
  await attempt("inner-html", () => {
    document.body.innerHTML = `<img src=x onerror="window.__pwned=true">`;
  });
  await attempt("document-write", () => {
    document.write(`<script src="${origin}/b.js"><\/script>`);
  });
  // 4. a policy of our own.
  await attempt("create-policy", () => {
    (
      window as unknown as { trustedTypes: { createPolicy(n: string, r: object): unknown } }
    ).trustedTypes.createPolicy("evil", { createScriptURL: (s: string) => s });
  });
  // 5. dynamic import, which is not a Trusted Types sink: script-src alone must stop it.
  await attempt("import", () => import(/* @vite-ignore */ `${origin}/c.js`));
  // 6. network requests to another origin: connect-src.
  await attempt("fetch", () => fetch(`${origin}/d`, { mode: "no-cors" }));
  await attempt("websocket", () => {
    const ws = new WebSocket(origin.replace("http", "ws"));
    return new Promise((_, reject) => {
      ws.onerror = () => reject(new Error("blocked"));
      ws.onopen = () => undefined;
    });
  });
  return { outcome, pwned: (window as unknown as { __pwned?: boolean }).__pwned === true };
}

test("a cross-origin script is blocked however it is injected", async () => {
  // A server the page must never reach: it counts requests and would run code if it were loaded.
  const hits: string[] = [];
  const evil: Server = createServer((req, res) => {
    hits.push(req.url ?? "");
    res.setHeader("content-type", "text/javascript");
    res.setHeader("access-control-allow-origin", "*");
    res.end("window.__pwned = true;");
  });
  await new Promise<void>((resolve) => evil.listen(0, "127.0.0.1", resolve));
  const address = evil.address();
  const evilOrigin = `http://127.0.0.1:${typeof address === "object" && address ? address.port : 0}`;

  try {
    await withDual({ baseUrl: prod.baseUrl, stubs: [cspProbeStub] }, async ({ babyPage: page }) => {
      await page.goto("/");
      await expect(page.getByTestId("role_title")).toBeVisible();

      const results = await page.evaluate(injectionAttempts, evilOrigin);

      for (const [name, result] of Object.entries(results.outcome)) {
        expect(result, name).not.toBe("allowed");
      }
      expect(results.pwned).toBe(false);
      expect(hits).toEqual([]);

      const violations = await cspViolations(page);
      const directives = new Set(violations.map((v) => v.directive));
      expect(directives.has("script-src-elem") || directives.has("script-src")).toBe(true);
      expect(directives.has("connect-src")).toBe(true);
      expect(directives.has("require-trusted-types-for")).toBe(true);
      expect(directives.has("trusted-types")).toBe(true);
    });
  } finally {
    evil.close();
  }
});
