import { chromium } from "@playwright/test";
import { dockerAvailable, startCoturn } from "./coturn";

const APP_URL = "http://127.0.0.1:5173";
const PROBE_ATTEMPTS = 5;

/**
 * Environment readiness check, not a test retry: right after the coturn container appeared the
 * host network can still settle, and Chromium aborts module loads with ERR_NETWORK_CHANGED, which
 * made the first test of a shard hang for 180 s. Load the app once in a throwaway page until no
 * request fails. The site-only project runs no app server, so an unreachable app skips the probe.
 */
async function waitForCleanPageLoad(): Promise<void> {
  try {
    await fetch(APP_URL, { signal: AbortSignal.timeout(5_000) });
  } catch {
    return;
  }
  const browser = await chromium.launch();
  try {
    let failures: string[] = [];
    for (let attempt = 1; attempt <= PROBE_ATTEMPTS; attempt++) {
      const page = await browser.newPage();
      failures = [];
      page.on("requestfailed", (r) => failures.push(`${r.url()} ${r.failure()?.errorText}`));
      await page.goto(APP_URL, { waitUntil: "networkidle", timeout: 30_000 }).catch((e) => {
        failures.push(String(e));
      });
      await page.close();
      if (failures.length === 0) return;
      await new Promise((r) => setTimeout(r, 1_000));
    }
    throw new Error(
      `the app still had failing requests after ${PROBE_ATTEMPTS} readiness loads:\n${failures.join("\n")}`,
    );
  } finally {
    await browser.close();
  }
}

/**
 * Playwright globalSetup: starts the E2E coturn before any worker launches a browser (why: see
 * coturn.ts) and removes it after the run. The env var reaches the workers, which read them with
 * `sharedCoturn()`. https://playwright.dev/docs/test-global-setup-teardown
 */
export default async function globalSetup(): Promise<(() => void) | undefined> {
  if (!dockerAvailable()) return undefined;
  try {
    const coturn = await startCoturn();
    await waitForCleanPageLoad();
    const { port, secret, name } = coturn;
    process.env.E2E_COTURN = JSON.stringify({ port, secret, name });
    return () => coturn.stop();
  } catch (error) {
    // The TURN test then skips, or fails under GS_STRICT=1 (CI) via requireCoturn.
    if (process.env.GS_STRICT === "1") throw error;
    console.warn("the E2E coturn did not start; the TURN test will skip", error);
    return undefined;
  }
}
