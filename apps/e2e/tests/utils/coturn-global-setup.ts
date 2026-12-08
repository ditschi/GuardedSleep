import { dockerAvailable, startCoturn } from "./coturn";

/**
 * Playwright globalSetup: starts the E2E coturn before any worker launches a browser (why: see
 * coturn.ts) and removes it after the run. The env vars reach the workers, which read them with
 * `sharedCoturn()`. https://playwright.dev/docs/test-global-setup-teardown
 */
export default async function globalSetup(): Promise<(() => void) | undefined> {
  if (!dockerAvailable()) return undefined;
  try {
    const coturn = await startCoturn();
    process.env.E2E_COTURN_PORT = String(coturn.port);
    process.env.E2E_COTURN_SECRET = coturn.secret;
    process.env.E2E_COTURN_NAME = coturn.name;
    return () => coturn.stop();
  } catch (error) {
    // The TURN test then skips, or fails under GS_STRICT=1 (CI) via requireCoturn.
    if (process.env.GS_STRICT === "1") throw error;
    console.warn("the E2E coturn did not start; the TURN test will skip", error);
    return undefined;
  }
}
