import { defineConfig, devices } from "@playwright/test";

/** Dedicated port so `pnpm run e2e` does not collide with a developer `just dev` on 8787. */
const e2eSignalPort = process.env.GUARDEDSLEEP_E2E_SIGNAL_PORT ?? "18787";
// The signaling server is reached over TLS like release (an own relay is an `r:` wss mailbox, which
// also needs a host name, not an IP): scripts/dev.sh serves a TLS front on port + 1.
const e2eSignalWs = `wss://localhost:${Number(e2eSignalPort) + 1}`;
process.env.E2E_SIGNALING_URL = process.env.E2E_SIGNALING_URL ?? e2eSignalWs;

/** The `site` project tests the built website (apps/site) through `astro preview` on its own port. */
const sitePort = process.env.GUARDEDSLEEP_E2E_SITE_PORT ?? "14321";
const siteOrigin = `http://127.0.0.1:${sitePort}`;
process.env.E2E_SITE_ORIGIN = siteOrigin;

// Playwright starts every webServer entry, so leave out the one a `--project` selection does not
// need: `--project site` skips `just dev`, any browser project skips the preview.
// https://playwright.dev/docs/test-webserver#multiple-web-servers
const selected = [...process.argv.join(" ").matchAll(/--project[= ]([\w-]+)/g)].map((m) => m[1]);
const wantsSite = selected.length === 0 || selected.includes("site");
const wantsStack = selected.length === 0 || selected.some((name) => name !== "site");

// CI runs one project per job instead of `--shard`: Playwright shards by test count in file order, which
// put the two slow files (about 5.6 and 5.2 min, a few tests each) into one shard. The heavy files get a
// project each; `chromium` takes every other spec, so a new spec lands there without being listed.
// https://playwright.dev/docs/test-projects
const heavyA11y = /31-web-screens-a11y\.spec\.ts/;
const heavyLink = /(23-web-alerts|30-web-link)\.spec\.ts/;
// Only these browser projects talk to the wss test server, whose TLS front uses a throwaway
// certificate of the test CA (target/dev-tls/) that Chromium does not know; the `site`
// project keeps full certificate checks.
// https://playwright.dev/docs/api/class-testoptions#test-options-ignore-https-errors
const stackUse = { ...devices["Desktop Chrome"], ignoreHTTPSErrors: true };

export default defineConfig({
  testDir: "./tests",
  // Starts the E2E coturn before the browsers do; see tests/utils/coturn.ts.
  // https://playwright.dev/docs/test-global-setup-teardown
  globalSetup: "./tests/utils/coturn-global-setup.ts",
  timeout: 90_000,
  expect: { timeout: 20_000 },
  fullyParallel: false,
  workers: 1,
  reporter: [["list"], ["html", { open: "never" }]],
  use: {
    baseURL: "http://127.0.0.1:5173",
    trace: "retain-on-failure",
    screenshot: "only-on-failure",
    video: "off",
  },
  // Playwright stops these servers itself, so there is no trap to maintain.
  webServer: [
    ...(wantsStack
      ? [
          {
            command: "just dev",
            cwd: "../..",
            url: "http://127.0.0.1:5173",
            reuseExistingServer: process.env.PW_REUSE_EXISTING_SERVER === "1",
            timeout: 120_000,
            stdout: "pipe" as const,
            stderr: "pipe" as const,
            env: {
              PORT: e2eSignalPort,
              // Many pairings per minute from one IP, and the server caps parents at 1 per room.
              SIGNALING_HELLO_RATE_PER_MIN: "0",
              SIGNALING_NEW_ROOM_RATE_PER_MIN: "0",
            },
          },
        ]
      : []),
    ...(wantsSite
      ? [
          {
            // Serves apps/site/dist (built by `just build-site`) under /GuardedSleep/. `--ignore-lock` keeps
            // astro in the foreground even when an AI agent runs it (otherwise it daemonizes and Playwright
            // sees the process exit): https://docs.astro.build/en/reference/cli-reference/#astro-preview
            command: `pnpm --filter @guardedsleep/site exec astro preview --host 127.0.0.1 --port ${sitePort} --ignore-lock`,
            cwd: "../..",
            url: `${siteOrigin}/GuardedSleep/`,
            reuseExistingServer: process.env.PW_REUSE_EXISTING_SERVER === "1",
            timeout: 60_000,
            stdout: "pipe" as const,
            stderr: "pipe" as const,
          },
        ]
      : []),
  ],
  projects: [
    { name: "chromium", testIgnore: [/site-.*\.spec\.ts/, heavyA11y, heavyLink], use: stackUse },
    { name: "chromium-a11y", testMatch: heavyA11y, use: stackUse },
    { name: "chromium-link", testMatch: heavyLink, use: stackUse },
    {
      name: "site",
      testMatch: /site-.*\.spec\.ts/,
      use: { ...devices["Desktop Chrome"], baseURL: siteOrigin },
    },
  ],
});
