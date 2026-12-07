import { defineConfig, devices } from "@playwright/test";

/** Dedicated port so `pnpm run e2e` does not collide with a developer `just dev` on 8787. */
const e2eSignalPort = process.env.GUARDEDSLEEP_E2E_SIGNAL_PORT ?? "18787";
const e2eSignalWs = `ws://127.0.0.1:${e2eSignalPort}`;
process.env.E2E_SIGNALING_URL = process.env.E2E_SIGNALING_URL ?? e2eSignalWs;

/** The `site` project tests the built website (apps/site) through `astro preview` on its own port. */
const sitePort = process.env.GUARDEDSLEEP_E2E_SITE_PORT ?? "14321";
const siteOrigin = `http://127.0.0.1:${sitePort}`;
process.env.E2E_SITE_ORIGIN = siteOrigin;

// Playwright starts every webServer entry, so leave out the one a `--project` selection does not
// need: `--project site` skips `just dev`, `--project chromium` skips the preview.
// https://playwright.dev/docs/test-webserver#multiple-web-servers
const selected = [...process.argv.join(" ").matchAll(/--project[= ]([\w-]+)/g)].map((m) => m[1]);
const wants = (name: string) => selected.length === 0 || selected.includes(name);

export default defineConfig({
  testDir: "./tests",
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
    ...(wants("chromium")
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
    ...(wants("site")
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
    {
      name: "chromium",
      testIgnore: /site-.*\.spec\.ts/,
      use: { ...devices["Desktop Chrome"] },
    },
    {
      name: "site",
      testMatch: /site-.*\.spec\.ts/,
      use: { ...devices["Desktop Chrome"], baseURL: siteOrigin },
    },
  ],
});
